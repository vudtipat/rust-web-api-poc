use axum::{Json, extract::State, http::StatusCode};

use crate::{
    app_state::AppState,
    features::postgres::{DataBody, DataRecord},
};
use super::repository::AddDataRepository;

#[utoipa::path(
    post,
    path = "/postgres",
    tag = "postgres",
    operation_id = "pg_add_data",
    request_body = DataBody,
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
    use sqlx::PgPool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::postgres::{add_data, create_schema},
    };

    async fn setup_pool() -> Option<PgPool> {
        let url = std::env::var("POSTGRES_URL").ok()?;
        let pool = PgPool::connect(&url).await.ok()?;
        create_schema(&pool).await.ok()?;
        Some(pool)
    }

    #[tokio::test]
    async fn add_data_returns_201_with_record() {
        let Some(pool) = setup_pool().await else { return };
        let app = add_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/postgres")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"alice"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 201);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["name"], "alice");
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
                    .uri("/postgres")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"alice"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 500);
    }
}
