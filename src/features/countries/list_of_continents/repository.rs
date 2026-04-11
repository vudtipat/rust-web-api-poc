use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::app_state::AppState;

#[derive(Debug, Serialize, ToSchema)]
pub struct Continent {
    pub code: String,
    pub name: String,
}

#[async_trait]
pub trait Repository {
    async fn get_list_of_continents(&self) -> Result<Vec<Continent>, anyhow::Error>;
}

// --- SOAP response XML structs ---

#[derive(Debug, Deserialize)]
#[serde(rename = "Envelope")]
struct SoapEnvelope {
    #[serde(rename = "Body")]
    body: SoapBody,
}

#[derive(Debug, Deserialize)]
struct SoapBody {
    #[serde(rename = "ListOfContinentsByNameResponse")]
    response: ListOfContinentsByNameResponse,
}

#[derive(Debug, Deserialize)]
struct ListOfContinentsByNameResponse {
    #[serde(rename = "ListOfContinentsByNameResult")]
    result: ListOfContinentsByNameResult,
}

#[derive(Debug, Deserialize)]
struct ListOfContinentsByNameResult {
    #[serde(rename = "tContinent")]
    continents: Vec<TContinent>,
}

#[derive(Debug, Deserialize)]
struct TContinent {
    #[serde(rename = "sCode")]
    code: String,
    #[serde(rename = "sName")]
    name: String,
}

// --- SOAP request body ---

const SOAP_REQUEST: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/">
  <soap:Body>
    <ListOfContinentsByName xmlns="http://www.oorsprong.org/websamples.countryinfo">
    </ListOfContinentsByName>
  </soap:Body>
</soap:Envelope>"#;

#[async_trait]
impl Repository for AppState {
    async fn get_list_of_continents(&self) -> Result<Vec<Continent>, anyhow::Error> {
        let url = std::env::var("SOAP_ENDPOINT").expect("SOAP_ENDPOINT not set");

        let response_text = self
            .http_client
            .post(&url)
            .header("Content-Type", "text/xml; charset=utf-8")
            .header("SOAPAction", "")
            .body(SOAP_REQUEST)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        let envelope: SoapEnvelope = quick_xml::de::from_str(&response_text)?;

        let continents = envelope
            .body
            .response
            .result
            .continents
            .into_iter()
            .map(|c| Continent { code: c.code, name: c.name })
            .collect();

        Ok(continents)
    }
}
