mod dns;
mod error;
mod routes;

use axum::{routing::get, Router, http::Request, body::Body};
use std::net::SocketAddr;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install CTRL+C handler");
}

#[tokio::main]
async fn main() {
    // Initialise structured logging. Respect the RUST_LOG env variable;
    // default to "info" when it is not set.
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);

    let app = Router::new()
        .route("/resolve/:domain", get(routes::resolve_handler))
        .fallback(|req: Request<Body>| async move {
            info!(method = %req.method(), uri = %req.uri(), "fallback: no route matched");
            axum::http::StatusCode::NOT_FOUND
        });

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("dns-avc-resolver listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await.expect("server error");
}
