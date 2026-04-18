use axum::{Json, extract::State, http::StatusCode};

use crate::{
    app_state::AppState,
    features::sqlites::{DataBody, DataRecord},
};
use super::repository::AddDataRepository;

#[utoipa::path(
    post,
    path = "/sqlites",
    tag = "sqlites",
    request_body = DataBody,
    operation_id = "add_data",
    responses(
        (status = 201, description = "Record created", body = DataRecord),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
    Json(body): Json<DataBody>,
) -> Result<(StatusCode, Json<DataRecord>), (StatusCode, String)> {
    let id = state
        .add_data(&body.name)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(DataRecord { id, name: body.name })))
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::sqlites::{add_data, create_schema},
    };

    async fn setup_pool() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        create_schema(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn add_data_returns_201_with_record() {
        let pool = setup_pool().await;
        let app = add_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: Some(pool),
            postgres_pool: None,
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/sqlites")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"test"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 201);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["name"], "test");
        assert!(body["id"].as_i64().unwrap() > 0);
    }

    #[tokio::test]
    async fn add_data_returns_500_when_no_pool() {
        let app = add_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: None,
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/sqlites")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"test"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 500);
    }
}
