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
use db::queries::{comments as cq, posts as pq};

#[derive(Deserialize)]
pub struct CreatePostForm {
    pub community_id: Uuid,
    pub title: String,
    pub body: Option<String>,
}

pub async fn create_post(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Form(form): Form<CreatePostForm>,
) -> Result<Response, AppError> {
    let post = pq::create_post(
        &state.pool,
        form.community_id,
        user_id,
        &form.title,
        form.body.as_deref(),
    )
    .await?;
    Ok(Redirect::to(&format!("/posts/{}", post.id)).into_response())
}

pub async fn get_post(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Extension(username): Extension<String>,
    Path(post_id): Path<Uuid>,
) -> Result<Html<String>, AppError> {
    let post = pq::get_post(&state.pool, post_id, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let comments = cq::get_comments_for_post(&state.pool, post_id).await?;

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("post", &post);
    ctx.insert("comments", &comments);

    let html = state.tera.render("posts/detail.html.tera", &ctx)?;
    Ok(Html(html))
}

pub async fn delete_post(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Path(post_id): Path<Uuid>,
) -> Result<Response, AppError> {
    let deleted = pq::delete_post(&state.pool, post_id, user_id).await?;
    if !deleted {
        return Err(AppError::NotFound);
    }
    Ok(Redirect::to("/").into_response())
}

#[derive(Deserialize)]
pub struct CreateCommentForm {
    pub body: String,
    pub parent_id: Option<Uuid>,
}

pub async fn create_comment(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Path(post_id): Path<Uuid>,
    Form(form): Form<CreateCommentForm>,
) -> Result<Response, AppError> {
    cq::create_comment(&state.pool, post_id, user_id, form.parent_id, &form.body).await?;
    Ok(Redirect::to(&format!("/posts/{}", post_id)).into_response())
}
