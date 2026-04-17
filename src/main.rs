use axum::Router;
use dotenvy::dotenv;
use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub mod healthcheck;
pub mod app_state;
pub mod features;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::countries::list_of_continents::handler::handle,
        crate::features::pokemons::list_pokemons::handler::handle
    ),
    components(
        schemas(
            crate::features::countries::list_of_continents::repository::Continent,
            crate::features::pokemons::list_pokemons::repository::Pokemon,
            crate::features::pokemons::list_pokemons::repository::PokemonsResponse,
        )
    ),
    tags(
        (name = "countries", description = "this is call soap api to get list of continents"),
        (name = "pokemons", description = "this is call rest api to get list of pokemons")
    )
)]
pub struct ApiDoc;

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt::init();

    dotenv().expect(".env file not found");

    let state = app_state::AppState {
        http_client: reqwest::Client::new(),
    };


    let swagger = Router::new()
        .merge(SwaggerUi::new("/swagger").url("/api-docs.json", ApiDoc::openapi()));

    let app = axum::Router::new()
        .merge(features::countries::routes())
        .merge(features::pokemons::routes())
        .with_state(state)
        .merge(healthcheck::routes())
        .merge(swagger);

    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("Listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}