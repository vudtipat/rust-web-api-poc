use axum::{Json, extract::State, http::StatusCode};

use crate::app_state::AppState;
use super::repository::{Continent, Repository};

#[utoipa::path(
    get,
    path = "/countries/continents",
    tag = "countries",
    operation_id = "getContinents",
    responses(
        (status = 200, description = "List of continents", body = Vec<Continent>),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn handle(
    State(state): State<AppState>,
) -> Result<Json<Vec<Continent>>, (StatusCode, String)> {
    let continents = state
        .get_list_of_continents()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(continents))
}
