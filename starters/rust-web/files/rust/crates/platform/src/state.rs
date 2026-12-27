use sqlx::PgPool;

/// What every handler can reach. A feature adds nothing here: its data is in the database.
#[derive(Debug, Clone)]
pub struct AppState {
    pub db: PgPool,
}
