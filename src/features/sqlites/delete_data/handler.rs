use axum::{extract::{Path, State}, http::StatusCode};

use crate::app_state::AppState;
use super::repository::DeleteDataRepository;

#[utoipa::path(
    delete,
    path = "/sqlites/{id}",
    tag = "sqlites",
    params(("id" = i64, Path, description = "Record ID")),
    operation_id = "delete_data",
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
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::sqlites::{create_schema, delete_data},
    };

    async fn setup_pool() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        create_schema(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn delete_data_returns_204() {
        let pool = setup_pool().await;
        sqlx::query("INSERT INTO data (name) VALUES (?)").bind("alice").execute(&pool).await.unwrap();

        let app = delete_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(Request::builder().method("DELETE").uri("/sqlites/1").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 204);
    }

    #[tokio::test]
    async fn delete_data_returns_404_when_not_found() {
        let pool = setup_pool().await;
        let app = delete_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(Request::builder().method("DELETE").uri("/sqlites/999").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 404);
    }
}
