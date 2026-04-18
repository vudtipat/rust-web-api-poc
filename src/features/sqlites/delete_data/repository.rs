use async_trait::async_trait;

use crate::app_state::AppState;

#[async_trait]
pub trait DeleteDataRepository {
    async fn delete_data(&self, id: i64) -> sqlx::Result<bool>;
}

#[async_trait]
impl DeleteDataRepository for AppState {
    async fn delete_data(&self, id: i64) -> sqlx::Result<bool> {
        let pool = self.sqlite_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("sqlite pool not configured".into())
        })?;
        let result = sqlx::query("DELETE FROM data WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
