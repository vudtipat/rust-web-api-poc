pub mod handler;
pub mod repository;

use axum::{Router, routing::post};

use crate::app_state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/postgres", post(handler::handle))
}
