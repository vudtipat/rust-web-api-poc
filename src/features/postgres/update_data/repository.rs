use async_trait::async_trait;

use crate::app_state::AppState;

#[async_trait]
pub trait UpdateDataRepository {
    async fn update_data(&self, id: i64, name: &str) -> sqlx::Result<bool>;
}

#[async_trait]
impl UpdateDataRepository for AppState {
    async fn update_data(&self, id: i64, name: &str) -> sqlx::Result<bool> {
        let pool = self.postgres_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("postgres pool not configured".into())
        })?;
        let result = sqlx::query("UPDATE data SET name = $1 WHERE id = $2")
            .bind(name)
            .bind(id)
            .execute(pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
