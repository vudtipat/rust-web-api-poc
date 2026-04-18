#[derive(Debug, Clone)]
pub struct AppState {
    pub http_client: reqwest::Client,
    pub sqlite_pool: Option<sqlx::SqlitePool>,
    pub postgres_pool: Option<sqlx::PgPool>,
}