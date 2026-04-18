use async_trait::async_trait;

use crate::{app_state::AppState, features::postgres::DataRecord};

#[async_trait]
pub trait GetDataByIdRepository {
    async fn get_data_by_id(&self, id: i64) -> sqlx::Result<Option<DataRecord>>;
}

#[async_trait]
impl GetDataByIdRepository for AppState {
    async fn get_data_by_id(&self, id: i64) -> sqlx::Result<Option<DataRecord>> {
        let pool = self.postgres_pool.as_ref().ok_or_else(|| {
            sqlx::Error::Configuration("postgres pool not configured".into())
        })?;
        let record =
            sqlx::query_as::<_, DataRecord>("SELECT id, name FROM data WHERE id = $1")
                .bind(id)
                .fetch_optional(pool)
                .await?;
        Ok(record)
    }
}
