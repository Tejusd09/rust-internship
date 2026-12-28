use std::env;

use sqlx::{PgPool, postgres::PgPoolOptions};

fn database_url() -> Result<String, String> {
    dotenvy::dotenv().ok();
    env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL is not set. Copy .env.example to .env first.".to_string())
}

async fn create_pool() -> Result<PgPool, String> {
    let url = database_url()?;
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .map_err(|error| format!("Could not connect to PostgreSQL: {error}"))
}

async fn apply_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("schema.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

async fn check_connection() -> Result<(), String> {
    let pool = create_pool().await?;
    let (result,): (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool)
        .await
        .map_err(|error| error.to_string())?;
    apply_schema(&pool)
        .await
        .map_err(|error| error.to_string())?;

    println!("Connected to PostgreSQL. Test query returned {result}.");
    println!("Practice tables are ready.");
    pool.close().await;
    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(message) = check_connection().await {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
