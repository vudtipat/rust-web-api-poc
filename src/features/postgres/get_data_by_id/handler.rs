use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::{app_state::AppState, features::postgres::DataRecord};
use super::repository::GetDataByIdRepository;

#[utoipa::path(
    get,
    path = "/postgres/{id}",
    tag = "postgres",
    operation_id = "pg_get_data_by_id",
    params(("id" = i64, Path, description = "Record ID")),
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
    use sqlx::PgPool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::postgres::{create_schema, get_data_by_id},
    };

    async fn setup_pool() -> Option<PgPool> {
        let url = std::env::var("POSTGRES_URL").ok()?;
        let pool = PgPool::connect(&url).await.ok()?;
        create_schema(&pool).await.ok()?;
        Some(pool)
    }

    #[tokio::test]
    async fn get_by_id_returns_record() {
        let Some(pool) = setup_pool().await else { return };
        let id: i64 = sqlx::query_scalar("INSERT INTO data (name) VALUES ($1) RETURNING id")
            .bind("alice")
            .fetch_one(&pool)
            .await
            .unwrap();

        let app = get_data_by_id::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(Request::builder().uri(format!("/postgres/{id}")).body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["name"], "alice");
    }

    #[tokio::test]
    async fn get_by_id_returns_404_when_not_found() {
        let Some(pool) = setup_pool().await else { return };
        let app = get_data_by_id::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(Request::builder().uri("/postgres/999999").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 404);
    }
}
