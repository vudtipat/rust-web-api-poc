use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::{app_state::AppState, features::postgres::DataBody};
use super::repository::UpdateDataRepository;

#[utoipa::path(
    put,
    path = "/postgres/{id}",
    tag = "postgres",
    operation_id = "pg_update_data",
    params(("id" = i64, Path, description = "Record ID")),
    request_body = DataBody,
    responses(
        (status = 200, description = "Record updated"),
        (status = 404, description = "Record not found"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<DataBody>,
) -> Result<StatusCode, (StatusCode, String)> {
    let found = state
        .update_data(id, &body.name)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if found { Ok(StatusCode::OK) } else { Err((StatusCode::NOT_FOUND, format!("record {id} not found"))) }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use sqlx::PgPool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::postgres::{create_schema, update_data},
    };

    async fn setup_pool() -> Option<PgPool> {
        let url = std::env::var("POSTGRES_URL").ok()?;
        let pool = PgPool::connect(&url).await.ok()?;
        create_schema(&pool).await.ok()?;
        Some(pool)
    }

    #[tokio::test]
    async fn update_data_returns_200() {
        let Some(pool) = setup_pool().await else { return };
        let id: i64 = sqlx::query_scalar("INSERT INTO data (name) VALUES ($1) RETURNING id")
            .bind("old")
            .fetch_one(&pool)
            .await
            .unwrap();

        let app = update_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!("/postgres/{id}"))
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"new"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
    }

    #[tokio::test]
    async fn update_data_returns_404_when_not_found() {
        let Some(pool) = setup_pool().await else { return };
        let app = update_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/postgres/999999")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"new"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 404);
    }
}
