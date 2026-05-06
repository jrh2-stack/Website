use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Extension, Form,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::middleware::UserId;
use crate::error::AppError;
use crate::state::AppState;
use db::queries::votes as vq;

#[derive(Deserialize)]
pub struct VoteForm {
    pub target_type: String,
    pub value: i16,
}

pub async fn vote_handler(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Path(target_id): Path<Uuid>,
    Form(form): Form<VoteForm>,
) -> Result<impl IntoResponse, AppError> {
    if form.value != 1 && form.value != -1 {
        return Err(AppError::Validation("Vote value must be 1 or -1.".into()));
    }
    let target_type = match form.target_type.as_str() {
        "post" | "comment" => form.target_type.as_str(),
        _ => return Err(AppError::Validation("Invalid target type.".into())),
    };

    let new_score = vq::upsert_vote(&state.pool, user_id, target_type, target_id, form.value).await?;

    // Return just the score as text for HTMX to swap inline
    Ok(new_score.to_string())
}
