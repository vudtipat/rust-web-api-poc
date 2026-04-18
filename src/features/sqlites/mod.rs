use axum::Router;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::app_state::AppState;

pub mod add_data;
pub mod delete_data;
pub mod get_all_data;
pub mod get_data_by_id;
pub mod update_data;

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct DataRecord {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DataBody {
    pub name: String,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(add_data::routes())
        .merge(get_all_data::routes())
        .merge(get_data_by_id::routes())
        .merge(update_data::routes())
        .merge(delete_data::routes())
}

pub async fn create_schema(pool: &sqlx::SqlitePool) -> sqlx::Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS data (
            id   INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT    NOT NULL
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}
