use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse, Redirect, Response},
    Extension, Form,
};
use serde::Deserialize;
use uuid::Uuid;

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
    Extension(user_id): Extension<Uuid>,
    Form(form): Form<CreateCommunityForm>,
) -> Result<Response, AppError> {
    let community = cq::create_community(
        &state.pool,
        &form.name,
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
