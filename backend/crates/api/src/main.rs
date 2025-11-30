use anyhow::Result;

use api::app::create_router;
use shared::bootstrap::{setup_tracing, shutdown_signal};

#[tokio::main]
async fn main() -> Result<()> {
    setup_tracing();

    let app = create_router();

    let service_host = "0.0.0.0";
    let service_port = "8000";
    let addr = format!("{}:{}", service_host, service_port);

    tracing::info!("Service running at {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}
