use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use serde::{Deserialize, Serialize, Serializer};
use sqlx::PgConnection;

use crate::ApiResult;

/// A point in time as the API writes it: UTC with exactly three decimals, `2026-11-11T08:30:00.000Z`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, sqlx::Type, utoipa::ToSchema)]
#[sqlx(transparent)]
#[schema(value_type = String, format = DateTime)]
pub struct Instant(pub DateTime<Utc>);

impl Serialize for Instant {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_rfc3339_opts(SecondsFormat::Millis, true))
    }
}

/// A calendar date without a time, `2026-11-11`, in a field ending `On`. A `date` in Postgres.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    sqlx::Type,
    utoipa::ToSchema,
)]
#[sqlx(transparent)]
#[schema(value_type = String, format = Date)]
pub struct Day(pub NaiveDate);

impl Day {
    /// Today in UTC by the database's clock, to compare a calendar date with.
    pub async fn today(db: &mut PgConnection) -> ApiResult<Self> {
        let today = sqlx::query_scalar("SELECT (now() AT TIME ZONE 'utc')::date")
            .fetch_one(db)
            .await?;
        Ok(today)
    }
}
