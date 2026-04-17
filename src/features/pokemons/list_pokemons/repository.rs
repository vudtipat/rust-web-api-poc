use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::app_state::AppState;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Pokemon {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PokemonsResponse {
    pub count: u32,
    pub results: Vec<Pokemon>,
}

#[async_trait]
pub trait Repository {
    async fn get_list_of_pokemons(&self) -> Result<PokemonsResponse, anyhow::Error>;
}

#[async_trait]
impl Repository for AppState {
    async fn get_list_of_pokemons(&self) -> Result<PokemonsResponse, anyhow::Error> {
        let response = reqwest::get(std::env::var("REST_ENDPOINT").unwrap_or_else(|_| "https://pokeapi.co/api/v2/pokemon?limit=100".into()))
            .await?
            .json::<PokemonsResponse>()
            .await?;
        Ok(response)
    }
}

