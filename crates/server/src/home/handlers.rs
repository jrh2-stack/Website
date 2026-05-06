use axum::{
    extract::{Query, State},
    response::Html,
    Extension,
};
use serde::Deserialize;

use crate::auth::middleware::UserId;
use crate::error::AppError;
use crate::state::AppState;
use db::queries::posts as pq;

#[derive(Deserialize)]
pub struct FeedQuery {
    pub page: Option<i64>,
}

pub async fn feed(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Extension(username): Extension<String>,
    Query(q): Query<FeedQuery>,
) -> Result<Html<String>, AppError> {
    let page = q.page.unwrap_or(0).max(0);
    let limit = 25i64;
    let offset = page * limit;

    let posts = pq::get_feed(&state.pool, user_id, limit, offset).await?;

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("active_page", "home");
    ctx.insert("posts", &posts);
    ctx.insert("page", &page);
    ctx.insert("next_page", &(page + 1));

    let html = state.tera.render("home/feed.html.tera", &ctx)?;
    Ok(Html(html))
}
