use std::env::current_dir;

use anyhow::Result;

use api::app::create_router;
use shared::{
    bootstrap::{setup_tracing, shutdown_signal},
    config::Config,
};

#[tokio::main]
async fn main() -> Result<()> {
    setup_tracing();

    let config = Config::init(current_dir()?.join("config.toml"))?;
    let app = create_router();

    let addr = format!("{}:{}", config.service.host, config.service.port);

    tracing::info!("Service running at {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}
