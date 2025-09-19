use axum::{
    extract::{ws::WebSocketUpgrade, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use std::{net::SocketAddr, sync::Arc};
use tower_http::{cors::CorsLayer, services::ServeDir};
use tracing::{info, Level};
use tracing_subscriber;

mod room;
mod user;
mod message;
mod websocket;

use room::RoomManager;

type AppState = Arc<RoomManager>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let room_manager = Arc::new(RoomManager::new());

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/health", get(health_check))
        .nest_service("/", ServeDir::new("../frontend/dist"))
        .layer(CorsLayer::permissive())
        .with_state(room_manager);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(room_manager): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| websocket::handle_socket(socket, room_manager))
}

async fn health_check() -> impl IntoResponse {
    StatusCode::OK
}