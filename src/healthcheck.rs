use axum::{http::StatusCode, response::IntoResponse};

pub fn routes() -> axum::Router {
    axum::Router::new()
        .route("/liveness", axum::routing::get(liveness))
}

async fn liveness() -> Result<impl IntoResponse, StatusCode> {
    Ok((StatusCode::OK, "API was running successfully"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn liveness_returns_200() {
        let app = routes();
        let response = app
            .oneshot(Request::builder().uri("/liveness").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}