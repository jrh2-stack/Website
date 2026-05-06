use axum::{
    extract::{Path, State},
    response::Html,
    Extension,
};
use uuid::Uuid;

use crate::auth::middleware::UserId;
use crate::error::AppError;
use crate::privacy::crypto::decrypt_message;
use crate::state::AppState;
use db::models::message::ChatMessage;
use db::queries::{messages as mq, users as uq};

pub async fn list_conversations(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Extension(username): Extension<String>,
) -> Result<Html<String>, AppError> {
    let peer_ids = mq::list_conversations(&state.pool, user_id).await?;

    let mut peers = Vec::new();
    for id in peer_ids {
        if let Ok(Some(u)) = uq::find_by_id(&state.pool, id).await {
            peers.push((id, u.username));
        }
    }

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("active_page", "chats");
    ctx.insert("peers", &peers);
    let html = state.tera.render("chats/list.html.tera", &ctx)?;
    Ok(Html(html))
}

pub async fn conversation_page(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Extension(username): Extension<String>,
    Path(peer_id): Path<Uuid>,
) -> Result<Html<String>, AppError> {
    let peer = uq::find_by_id(&state.pool, peer_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let raw_messages = mq::get_conversation(&state.pool, user_id, peer_id, 50).await?;
    mq::mark_read(&state.pool, user_id, peer_id).await?;

    let master_key = &state.config.master_key;
    let mut messages: Vec<ChatMessage> = raw_messages
        .into_iter()
        .filter_map(|m| {
            let body = decrypt_message(master_key, m.sender_id, m.recipient_id, &m.body_enc)?;
            let sender_username = if m.sender_id == user_id {
                username.clone()
            } else {
                peer.username.clone()
            };
            Some(ChatMessage {
                sender_username,
                body,
                sent_at: m.sent_at,
            })
        })
        .collect();
    messages.reverse();

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("active_page", "chats");
    ctx.insert("peer_id", &peer_id);
    ctx.insert("peer_username", &peer.username);
    ctx.insert("messages", &messages);
    let html = state.tera.render("chats/thread.html.tera", &ctx)?;
    Ok(Html(html))
}
