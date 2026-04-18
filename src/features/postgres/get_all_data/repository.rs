use async_trait::async_trait;

use crate::{app_state::AppState, features::postgres::DataRecord};

#[async_trait]
pub trait GetAllDataRepository {
    async fn get_all_data(&self) -> sqlx::Result<Vec<DataRecord>>;
}

#[async_trait]
impl GetAllDataRepository for AppState {
    async fn get_all_data(&self) -> sqlx::Result<Vec<DataRecord>> {
        let pool = self.postgres_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("postgres pool not configured".into())
        })?;
        let records =
            sqlx::query_as::<_, DataRecord>("SELECT id, name FROM data ORDER BY id")
                .fetch_all(pool)
                .await?;
        Ok(records)
    }
}
