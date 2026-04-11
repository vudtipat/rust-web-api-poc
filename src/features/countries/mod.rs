use axum::Router;

use crate::app_state::AppState;

pub mod list_of_continents;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(list_of_continents::routes())
}