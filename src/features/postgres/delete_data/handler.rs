use axum::{extract::{Path, State}, http::StatusCode};

use crate::app_state::AppState;
use super::repository::DeleteDataRepository;

#[utoipa::path(
    delete,
    path = "/postgres/{id}",
    tag = "postgres",
    operation_id = "pg_delete_data",
    params(("id" = i64, Path, description = "Record ID")),
    responses(
        (status = 204, description = "Record deleted"),
        (status = 404, description = "Record not found"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let found = state
        .delete_data(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if found { Ok(StatusCode::NO_CONTENT) } else { Err((StatusCode::NOT_FOUND, format!("record {id} not found"))) }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use sqlx::PgPool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::postgres::{create_schema, delete_data},
    };

    async fn setup_pool() -> Option<PgPool> {
        let url = std::env::var("POSTGRES_URL").ok()?;
        let pool = PgPool::connect(&url).await.ok()?;
        create_schema(&pool).await.ok()?;
        Some(pool)
    }

    #[tokio::test]
    async fn delete_data_returns_204() {
        let Some(pool) = setup_pool().await else { return };
        let id: i64 = sqlx::query_scalar("INSERT INTO data (name) VALUES ($1) RETURNING id")
            .bind("alice")
            .fetch_one(&pool)
            .await
            .unwrap();

        let app = delete_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(Request::builder().method("DELETE").uri(format!("/postgres/{id}")).body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 204);
    }

    #[tokio::test]
    async fn delete_data_returns_404_when_not_found() {
        let Some(pool) = setup_pool().await else { return };
        let app = delete_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(Request::builder().method("DELETE").uri("/postgres/999999").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 404);
    }
}
