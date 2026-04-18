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

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use serial_test::serial;
    use tower::ServiceExt;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    use crate::{app_state::AppState, features::countries::list_of_continents};

    const SOAP_RESPONSE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Envelope>
  <Body>
    <ListOfContinentsByNameResponse>
      <ListOfContinentsByNameResult>
        <tContinent><sCode>AF</sCode><sName>Africa</sName></tContinent>
        <tContinent><sCode>EU</sCode><sName>Europe</sName></tContinent>
      </ListOfContinentsByNameResult>
    </ListOfContinentsByNameResponse>
  </Body>
</Envelope>"#;

    #[tokio::test]
    #[serial]
    async fn get_continents_returns_list() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string(SOAP_RESPONSE)
                    .append_header("Content-Type", "text/xml"),
            )
            .mount(&mock_server)
            .await;

        unsafe { std::env::set_var("SOAP_ENDPOINT", mock_server.uri()) };

        let app = list_of_continents::routes()
            .with_state(AppState { http_client: reqwest::Client::new(), sqlite_pool: None, postgres_pool: None });

        let response = app
            .oneshot(Request::builder().uri("/countries/continents").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body.as_array().unwrap().len(), 2);
        assert_eq!(body[0]["code"], "AF");
        assert_eq!(body[0]["name"], "Africa");
    }

    #[tokio::test]
    #[serial]
    async fn get_continents_returns_500_on_upstream_error() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        unsafe { std::env::set_var("SOAP_ENDPOINT", mock_server.uri()) };

        let app = list_of_continents::routes()
            .with_state(AppState { http_client: reqwest::Client::new(), sqlite_pool: None, postgres_pool: None });

        let response = app
            .oneshot(Request::builder().uri("/countries/continents").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 500);
    }
}
