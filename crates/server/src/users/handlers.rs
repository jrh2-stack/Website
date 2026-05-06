use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse, Redirect, Response},
    Extension, Form,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::middleware::UserId;
use crate::error::AppError;
use crate::state::AppState;
use db::queries::{friendships as fq, users as uq};

pub async fn profile(
    State(state): State<AppState>,
    Extension(username): Extension<String>,
    Path(user_id): Path<Uuid>,
) -> Result<Html<String>, AppError> {
    let user = uq::find_by_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("profile_user", &user.username);
    ctx.insert("profile_id", &user_id);
    let html = state.tera.render("users/profile.html.tera", &ctx)?;
    Ok(Html(html))
}

#[derive(Deserialize)]
pub struct FriendForm {}

pub async fn send_friend_request(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Path(addressee_id): Path<Uuid>,
    Form(_): Form<FriendForm>,
) -> Result<Response, AppError> {
    if user_id == addressee_id {
        return Err(AppError::Validation("Cannot friend yourself.".into()));
    }
    fq::send_request(&state.pool, user_id, addressee_id).await?;
    Ok(Redirect::to(&format!("/users/{}", addressee_id)).into_response())
}

pub async fn accept_friend_request(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Path(requester_id): Path<Uuid>,
    Form(_): Form<FriendForm>,
) -> Result<Response, AppError> {
    fq::accept_request(&state.pool, requester_id, user_id).await?;
    Ok(Redirect::to(&format!("/users/{}", requester_id)).into_response())
}
