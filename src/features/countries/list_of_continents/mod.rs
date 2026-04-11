use axum::{Router, routing::get};

use crate::app_state::AppState;

pub mod handler;
pub mod repository;

pub fn routes() -> Router<AppState> {
    Router::new().route("/countries/continents", get(handler::handle))
}