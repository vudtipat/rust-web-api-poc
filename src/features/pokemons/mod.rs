use axum::Router;

use crate::app_state::AppState;

pub mod list_pokemons;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(list_pokemons::routes())
}