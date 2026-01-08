use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::models::{Category, Item, WsMessage};

pub struct AppState {
    pub pool: SqlitePool,
    pub tx: broadcast::Sender<String>,
}

impl AppState {
    pub fn new(pool: SqlitePool) -> Self {
        let (tx, _) = broadcast::channel(100);
        Self { pool, tx }
    }

    pub async fn broadcast(&self, msg: WsMessage) {
        if let Ok(json) = serde_json::to_string(&msg) {
            let _ = self.tx.send(json);
        }
    }
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    // Send initial full sync
    if let Ok((items, categories)) = get_full_state(&state.pool).await {
        let msg = WsMessage::FullSync { items, categories };
        if let Ok(json) = serde_json::to_string(&msg) {
            let _ = sender.send(Message::Text(json.into())).await;
        }
    }

    // Subscribe to broadcast channel
    let mut rx = state.tx.subscribe();

    // Spawn task to forward broadcast messages to this client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    // Handle incoming messages (for future use, e.g., client-initiated actions)
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Close(_) => break,
                Message::Ping(data) => {
                    // Pong is handled automatically by axum
                    tracing::debug!("Received ping: {:?}", data);
                }
                Message::Text(text) => {
                    // Could handle client-initiated messages here if needed
                    tracing::debug!("Received text: {}", text);
                }
                _ => {}
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    tracing::debug!("WebSocket connection closed");
}

async fn get_full_state(pool: &SqlitePool) -> Result<(Vec<Item>, Vec<Category>), sqlx::Error> {
    let items = sqlx::query_as::<_, Item>(
        r#"
        SELECT id, name, category_id, quantity, checked != 0 as checked, created_at
        FROM items
        ORDER BY checked,
                 COALESCE((SELECT sort_order FROM categories WHERE id = category_id), 999),
                 created_at
        "#,
    )
    .fetch_all(pool)
    .await?;

    let categories = sqlx::query_as::<_, Category>(
        "SELECT id, name, sort_order FROM categories ORDER BY sort_order",
    )
    .fetch_all(pool)
    .await?;

    Ok((items, categories))
}
