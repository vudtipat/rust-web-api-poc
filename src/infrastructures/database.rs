use sqlx::{postgres::PgPoolOptions, sqlite::SqlitePoolOptions};

pub async fn create_database_sqlite() -> sqlx::Result<sqlx::SqlitePool> {
    let url = std::env::var("SQLITE_URL").unwrap_or_else(|_| "sqlite:app.db".into());

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;

    create_schema_sqlite(&pool).await?;
    Ok(pool)
}

pub async fn create_database_postgresql() -> sqlx::Result<sqlx::PgPool> {
    let url = std::env::var("POSTGRES_URL").expect("POSTGRES_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&url)
        .await?;

    Ok(pool)
}

pub async fn create_schema_sqlite(pool: &sqlx::SqlitePool) -> sqlx::Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS data (
            id   INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT    NOT NULL
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}
