mod db;
mod handlers;
mod models;
mod ws;

use axum::{
    routing::{delete, get, patch, post},
    Router,
};
use std::{net::SocketAddr, sync::Arc};
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::ws::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "shopme_backend=debug,info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize database
    let pool = db::init_db().await?;

    // Create app state for WebSocket broadcasting
    let state = Arc::new(AppState::new(pool));

    // Build router
    let api_routes = Router::new()
        // Items
        .route("/items", get(handlers::list_items))
        .route("/items", post(handlers::create_item))
        .route("/items/:id", patch(handlers::update_item))
        .route("/items/:id", delete(handlers::delete_item))
        .route("/items/checked", delete(handlers::delete_checked_items))
        // Categories
        .route("/categories", get(handlers::list_categories))
        .route("/categories", post(handlers::create_category))
        // Recurring items
        .route("/recurring", get(handlers::list_recurring))
        .route("/recurring", post(handlers::create_recurring))
        .route("/recurring/:id/add", post(handlers::add_recurring_to_list))
        .route("/recurring/:id", delete(handlers::delete_recurring))
        // WebSocket
        .route("/ws", get(ws::ws_handler))
        .with_state(state);

    let app = Router::new()
        .nest("/api", api_routes)
        // Serve static frontend files from ./static
        .fallback_service(ServeDir::new("static").append_index_html_on_directories(true))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
