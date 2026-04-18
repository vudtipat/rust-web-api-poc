use async_trait::async_trait;

use crate::app_state::AppState;

#[async_trait]
pub trait AddDataRepository {
    async fn add_data(&self, name: &str) -> sqlx::Result<i64>;
}

#[async_trait]
impl AddDataRepository for AppState {
    async fn add_data(&self, name: &str) -> sqlx::Result<i64> {
        let pool = self.sqlite_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("sqlite pool not configured".into())
        })?;
        let result = sqlx::query("INSERT INTO data (name) VALUES (?)")
            .bind(name)
            .execute(pool)
            .await?;
        Ok(result.last_insert_rowid())
    }
}
