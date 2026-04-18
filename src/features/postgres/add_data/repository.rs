use async_trait::async_trait;

use crate::app_state::AppState;

#[async_trait]
pub trait AddDataRepository {
    async fn add_data(&self, name: &str) -> sqlx::Result<i64>;
}

#[async_trait]
impl AddDataRepository for AppState {
    async fn add_data(&self, name: &str) -> sqlx::Result<i64> {
        let pool = self.postgres_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("postgres pool not configured".into())
        })?;
        let row: (i64,) = sqlx::query_as("INSERT INTO data (name) VALUES ($1) RETURNING id")
            .bind(name)
            .fetch_one(pool)
            .await?;
        Ok(row.0)
    }
}
