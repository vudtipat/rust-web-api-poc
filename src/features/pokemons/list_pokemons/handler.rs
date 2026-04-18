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

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use serde_json::json;
    use serial_test::serial;
    use tower::ServiceExt;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    use crate::{app_state::AppState, features::pokemons::list_pokemons};

    #[tokio::test]
    #[serial]
    async fn get_pokemons_returns_list() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "count": 2,
                "results": [
                    {"name": "bulbasaur", "url": "https://pokeapi.co/api/v2/pokemon/1/"},
                    {"name": "charmander", "url": "https://pokeapi.co/api/v2/pokemon/4/"}
                ]
            })))
            .mount(&mock_server)
            .await;

        unsafe { std::env::set_var("REST_ENDPOINT", mock_server.uri()) };

        let app = list_pokemons::routes()
            .with_state(AppState { http_client: reqwest::Client::new(), sqlite_pool: None, postgres_pool: None });

        let response = app
            .oneshot(Request::builder().uri("/pokemons").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["count"], 2);
        assert_eq!(body["results"][0]["name"], "bulbasaur");
    }

    #[tokio::test]
    #[serial]
    async fn get_pokemons_returns_500_on_upstream_error() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        unsafe { std::env::set_var("REST_ENDPOINT", mock_server.uri()) };

        let app = list_pokemons::routes()
            .with_state(AppState { http_client: reqwest::Client::new(), sqlite_pool: None, postgres_pool: None });

        let response = app
            .oneshot(Request::builder().uri("/pokemons").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 500);
    }
}
