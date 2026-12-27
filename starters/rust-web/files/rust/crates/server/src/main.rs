//! The service.
//!
//! ```text
//! server                                      apply the migrations and serve
//! server openapi                              print the API description
//! server token <tenant name> <email>          make a tenant with an admin, print an access token
//! ```

mod app;
mod config;

use std::error::Error;
use std::io::Write as _;

use platform::AppState;
use sqlx::PgPool;
use sqlx::migrate::MigrateDatabase as _;
use uuid::Uuid;

use crate::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => serve(Config::from_env()?).await,
        ["openapi"] => print(&app::description().to_pretty_json()?),
        ["token", tenant, email] => print(&new_tenant(Config::from_env()?, tenant, email).await?),
        _ => Err("usage: server [openapi | token <tenant name> <email>]".into()),
    }
}

async fn serve(config: Config) -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("LOG_LEVEL")
                .unwrap_or_else(|_| "info".into()),
        )
        .init();
    let state = AppState {
        db: database(&config).await?,
    };
    let listener = tokio::net::TcpListener::bind(config.listen).await?;
    tracing::info!(listen = %listener.local_addr()?, "serving");
    axum::serve(listener, app::router(state))
        .with_graceful_shutdown(stop_signal())
        .await?;
    Ok(())
}

/// The database of `DATABASE_URL`, made if it is not there yet, with every migration applied.
async fn database(config: &Config) -> Result<PgPool, sqlx::Error> {
    if !sqlx::Postgres::database_exists(&config.database_url).await? {
        sqlx::Postgres::create_database(&config.database_url).await?;
    }
    let db = PgPool::connect(&config.database_url).await?;
    sqlx::migrate!("../../migrations").run(&db).await?;
    Ok(db)
}

async fn new_tenant(config: Config, tenant: &str, email: &str) -> Result<String, Box<dyn Error>> {
    let mut tx = database(&config).await?.begin().await?;
    let (tenant_id, user_id) = (Uuid::now_v7(), Uuid::now_v7());
    sqlx::query("INSERT INTO tenants (id, name) VALUES ($1, $2)")
        .bind(tenant_id)
        .bind(tenant)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO users (id, tenant_id, email, role) VALUES ($1, $2, $3, 'admin')")
        .bind(user_id)
        .bind(tenant_id)
        .bind(email)
        .execute(&mut *tx)
        .await?;
    let token = platform::issue_token(&mut tx, user_id, 30)
        .await
        .map_err(|error| format!("no token: {:?}", error.code()))?;
    tx.commit().await?;
    Ok(token)
}

fn print(text: &str) -> Result<(), Box<dyn Error>> {
    writeln!(std::io::stdout(), "{text}")?;
    Ok(())
}

async fn stop_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::warn!(%error, "cannot listen for the stop signal");
        std::future::pending::<()>().await;
    }
}
