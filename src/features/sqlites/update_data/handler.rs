use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::{app_state::AppState, features::sqlites::DataBody};
use super::repository::UpdateDataRepository;

#[utoipa::path(
    put,
    path = "/sqlites/{id}",
    tag = "sqlites",
    params(("id" = i64, Path, description = "Record ID")),
    request_body = DataBody,
    operation_id = "update_data",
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
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::sqlites::{create_schema, update_data},
    };

    async fn setup_pool() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        create_schema(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn update_data_returns_200() {
        let pool = setup_pool().await;
        sqlx::query("INSERT INTO data (name) VALUES (?)").bind("old").execute(&pool).await.unwrap();

        let app = update_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/sqlites/1")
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
        let pool = setup_pool().await;
        let app = update_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/sqlites/999")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"new"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 404);
    }
}
