use std::{
    env,
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Only the local development scaffold exists; deployed environments must
    // not accidentally start before host verification and security are ready.
    match env::var("APP_ENV").as_deref() {
        Ok("development") => {}
        Ok("staging" | "production") => {
            return Err("deployed environments are not implemented".into());
        }
        _ => return Err("APP_ENV must be set to development".into()),
    }
    // Validate the statically registered components before accepting requests.
    saas_api::module_registry::validate(saas_api::module_registry::REGISTERED)?;
    // Loopback only until an edge with verified host routing exists.
    let port = env::var("API_PORT")
        .unwrap_or_else(|_| "3000".to_owned())
        .parse::<u16>()?;
    let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let listener = tokio::net::TcpListener::bind(address).await?;
    let database = match env::var("DATABASE_URL") {
        Ok(url) => Some(
            sqlx::postgres::PgPoolOptions::new()
                .max_connections(5)
                .connect_lazy(&url)
                .map_err(|_| "Invalid DATABASE_URL")?,
        ),
        Err(env::VarError::NotPresent) => None,
        Err(_) => return Err("Invalid DATABASE_URL".into()),
    };
    let config = saas_api::config::AppConfig::from_env()?;
    eprintln!("API liveness listening on {}", listener.local_addr()?);
    let app = saas_api::router_with_config(database, config)?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
