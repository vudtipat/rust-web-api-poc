pub mod handler;
pub mod repository;

use axum::{Router, routing::delete};

use crate::app_state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/postgres/{id}", delete(handler::handle))
}
