use axum::{Json, extract::State};
use reqwest::StatusCode;

use crate::{app_state::AppState, features::pokemons::list_pokemons::repository::{PokemonsResponse, Repository}};

#[utoipa::path(
    get,
    path = "/pokemons",
    tag = "pokemons",
    operation_id = "getPokemons",
    responses(
        (status = 200, description = "List of pokemons", body = PokemonsResponse),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
) -> Result<Json<PokemonsResponse>, (StatusCode, String)> {
    let pokemons = state
        .get_list_of_pokemons()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(pokemons))
}
