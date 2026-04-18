use axum::Router;
use dotenvy::dotenv;
use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub mod healthcheck;
pub mod app_state;
pub mod features;
pub mod infrastructures;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::countries::list_of_continents::handler::handle,
        crate::features::pokemons::list_pokemons::handler::handle,
        crate::features::sqlites::add_data::handler::handle,
        crate::features::sqlites::get_all_data::handler::handle,
        crate::features::sqlites::get_data_by_id::handler::handle,
        crate::features::sqlites::update_data::handler::handle,
        crate::features::sqlites::delete_data::handler::handle,
        crate::features::postgres::add_data::handler::handle,
        crate::features::postgres::get_all_data::handler::handle,
        crate::features::postgres::get_data_by_id::handler::handle,
        crate::features::postgres::update_data::handler::handle,
        crate::features::postgres::delete_data::handler::handle,
    ),
    components(
        schemas(
            crate::features::countries::list_of_continents::repository::Continent,
            crate::features::pokemons::list_pokemons::repository::Pokemon,
            crate::features::pokemons::list_pokemons::repository::PokemonsResponse,
            crate::features::sqlites::DataRecord,
            crate::features::sqlites::DataBody,
            crate::features::postgres::DataRecord,
            crate::features::postgres::DataBody,
        )
    ),
    tags(
        (name = "countries", description = "this is call soap api to get list of continents"),
        (name = "pokemons", description = "this is call rest api to get list of pokemons"),
        (name = "sqlites", description = "CRUD operations on local SQLite database"),
        (name = "postgres", description = "CRUD operations on PostgreSQL database")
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
        sqlite_pool: infrastructures::database::create_database_sqlite().await.ok(),
        postgres_pool: infrastructures::database::create_database_postgresql().await.ok(),
    };


    let swagger = Router::new()
        .merge(SwaggerUi::new("/swagger").url("/api-docs.json", ApiDoc::openapi()));

    let app = axum::Router::new()
        .merge(features::countries::routes())
        .merge(features::pokemons::routes())
        .merge(features::sqlites::routes())
        .merge(features::postgres::routes())
        .with_state(state)
        .merge(healthcheck::routes())
        .merge(swagger);

    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("Listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}