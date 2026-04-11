use axum::{http::StatusCode, response::IntoResponse};

pub fn routes() -> axum::Router {
    axum::Router::new()
        .route("/liveness", axum::routing::get(liveness))
}

async fn liveness() -> Result<impl IntoResponse, StatusCode> {
    Ok((StatusCode::OK, "API was running successfully"))
}