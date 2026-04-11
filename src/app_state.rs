#[derive(Debug, Clone)]
pub struct AppState {
    pub http_client: reqwest::Client,
}