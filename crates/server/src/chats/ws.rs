use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    response::IntoResponse,
    Extension,
};
use db::models::message::ChatMessage;
use db::queries::messages as mq;
use futures_util::{SinkExt, StreamExt};
use time::OffsetDateTime;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::auth::middleware::UserId;
use crate::privacy::crypto::encrypt_message;
use crate::state::AppState;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Extension(username): Extension<String>,
    Path(peer_id): Path<Uuid>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state, user_id, username, peer_id))
}

async fn handle_socket(
    socket: WebSocket,
    state: AppState,
    user_id: Uuid,
    username: String,
    peer_id: Uuid,
) {
    let channel_key = canonical_key(user_id, peer_id);
    let sender = state
        .dm_channels
        .entry(channel_key)
        .or_insert_with(|| broadcast::channel::<ChatMessage>(64).0)
        .clone();

    let mut receiver = sender.subscribe();
    let (mut ws_tx, mut ws_rx) = socket.split();

    // Task: forward broadcast messages to this WebSocket client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = receiver.recv().await {
            let json = serde_json::to_string(&msg).unwrap_or_default();
            if ws_tx.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    // Task: receive from WebSocket, persist, and broadcast
    let pool = state.pool.clone();
    let master_key = state.config.master_key.clone();
    let username_clone = username.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = ws_rx.next().await {
            let body = text.trim().to_string();
            if body.is_empty() {
                continue;
            }

            let body_enc = encrypt_message(&master_key, user_id, peer_id, &body);
            let _ = mq::store_message(&pool, user_id, peer_id, &body_enc).await;

            let msg = ChatMessage {
                sender_username: username_clone.clone(),
                body,
                sent_at: OffsetDateTime::now_utc(),
            };
            let _ = sender.send(msg);
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}

/// Canonical channel key: lower UUID first so both users share the same channel.
fn canonical_key(a: Uuid, b: Uuid) -> (Uuid, Uuid) {
    if a < b { (a, b) } else { (b, a) }
}
