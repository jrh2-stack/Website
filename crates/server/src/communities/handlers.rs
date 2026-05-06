use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse, Redirect, Response},
    Extension, Form,
};
use serde::Deserialize;

use crate::auth::middleware::UserId;
use crate::error::AppError;
use crate::state::AppState;
use db::queries::communities as cq;

#[derive(Deserialize)]
pub struct CreateCommunityForm {
    pub name: String,
    pub description: Option<String>,
}

pub async fn create_community(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Form(form): Form<CreateCommunityForm>,
) -> Result<Response, AppError> {
    let trimmed = form.name.trim();
    if trimmed.is_empty() || trimmed.len() > 50 {
        return Err(AppError::Validation(
            "Community name must be 1\u{2013}50 characters.".into(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(AppError::Validation(
            "Community name can only contain letters, numbers, underscore, and hyphen.".into(),
        ));
    }

    if cq::find_by_name(&state.pool, trimmed).await?.is_some() {
        return Err(AppError::Validation(format!(
            "Community '{}' already exists.",
            trimmed
        )));
    }

    let community = cq::create_community(
        &state.pool,
        trimmed,
        form.description.as_deref(),
        user_id,
    )
    .await?;
    Ok(Redirect::to(&format!("/c/{}", community.name)).into_response())
}

pub async fn community_page(
    State(state): State<AppState>,
    Extension(username): Extension<String>,
    Path(name): Path<String>,
) -> Result<Html<String>, AppError> {
    let community = cq::find_by_name(&state.pool, &name)
        .await?
        .ok_or(AppError::NotFound)?;

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("community", &community);
    let html = state.tera.render("communities/page.html.tera", &ctx)?;
    Ok(Html(html))
}
