use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::{app_state::AppState, features::sqlites::DataRecord};
use super::repository::GetDataByIdRepository;

#[utoipa::path(
    get,
    path = "/sqlites/{id}",
    tag = "sqlites",
    params(("id" = i64, Path, description = "Record ID")),
    operation_id = "get_data_by_id",
    responses(
        (status = 200, description = "Record found", body = DataRecord),
        (status = 404, description = "Record not found"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<DataRecord>, (StatusCode, String)> {
    let record = state
        .get_data_by_id(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("record {id} not found")))?;
    Ok(Json(record))
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::sqlites::{create_schema, get_data_by_id},
    };

    async fn setup_pool() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        create_schema(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn get_by_id_returns_record() {
        let pool = setup_pool().await;
        sqlx::query("INSERT INTO data (name) VALUES (?)").bind("alice").execute(&pool).await.unwrap();

        let app = get_data_by_id::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(Request::builder().uri("/sqlites/1").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["id"], 1);
        assert_eq!(body["name"], "alice");
    }

    #[tokio::test]
    async fn get_by_id_returns_404_when_not_found() {
        let pool = setup_pool().await;
        let app = get_data_by_id::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(Request::builder().uri("/sqlites/999").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 404);
    }
}
