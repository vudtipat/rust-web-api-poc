use axum::{Json, extract::State, http::StatusCode};

use crate::{app_state::AppState, features::postgres::DataRecord};
use super::repository::GetAllDataRepository;

#[utoipa::path(
    get,
    path = "/postgres",
    tag = "postgres",
    operation_id = "pg_get_all_data",
    responses(
        (status = 200, description = "List of records", body = Vec<DataRecord>),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
) -> Result<Json<Vec<DataRecord>>, (StatusCode, String)> {
    let records = state
        .get_all_data()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(records))
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use sqlx::PgPool;
    use tower::ServiceExt;

    use crate::{
        app_state::AppState,
        features::postgres::{create_schema, get_all_data},
    };

    async fn setup_pool() -> Option<PgPool> {
        let url = std::env::var("POSTGRES_URL").ok()?;
        let pool = PgPool::connect(&url).await.ok()?;
        create_schema(&pool).await.ok()?;
        Some(pool)
    }

    #[tokio::test]
    async fn get_all_data_returns_empty_list() {
        let Some(pool) = setup_pool().await else { return };
        let app = get_all_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(Request::builder().uri("/postgres").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body, serde_json::json!([]));
    }

    #[tokio::test]
    async fn get_all_data_returns_inserted_records() {
        let Some(pool) = setup_pool().await else { return };
        sqlx::query("INSERT INTO data (name) VALUES ($1), ($2)")
            .bind("alice")
            .bind("bob")
            .execute(&pool)
            .await
            .unwrap();

        let app = get_all_data::routes().with_state(AppState {
            http_client: reqwest::Client::new(),
            sqlite_pool: None,
            postgres_pool: Some(pool),
        });

        let response = app
            .oneshot(Request::builder().uri("/postgres").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body.as_array().unwrap().len(), 2);
        assert_eq!(body[0]["name"], "alice");
        assert_eq!(body[1]["name"], "bob");
    }
}
