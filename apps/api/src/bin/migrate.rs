use sqlx::{Connection, PgConnection};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let url = std::env::var("MIGRATION_DATABASE_URL")
        .map_err(|_| "MIGRATION_DATABASE_URL must be set")?;
    let mut connection = PgConnection::connect(&url).await?;
    saas_api::module_migrations::run(&mut connection, saas_api::module_registry::REGISTERED)
        .await?;
    connection.close().await?;
    Ok(())
}
