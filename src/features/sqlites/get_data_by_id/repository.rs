use async_trait::async_trait;

use crate::{app_state::AppState, features::sqlites::DataRecord};

#[async_trait]
pub trait GetDataByIdRepository {
    async fn get_data_by_id(&self, id: i64) -> sqlx::Result<Option<DataRecord>>;
}

#[async_trait]
impl GetDataByIdRepository for AppState {
    async fn get_data_by_id(&self, id: i64) -> sqlx::Result<Option<DataRecord>> {
        let pool = self.sqlite_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("sqlite pool not configured".into())
        })?;
        let record =
            sqlx::query_as::<_, DataRecord>("SELECT id, name FROM data WHERE id = ?")
                .bind(id)
                .fetch_optional(pool)
                .await?;
        Ok(record)
    }
}
