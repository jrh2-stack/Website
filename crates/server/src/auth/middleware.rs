use axum::{
    body::Body,
    extract::State,
    http::Request,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::CookieJar;
use uuid::Uuid;

use crate::auth::session::hash_token;
use crate::state::AppState;
use db::queries::{sessions as sq, users as uq};

/// Newtype wrappers so `Extension<UserId>` and `Extension<SessionId>` can
/// coexist in the same request — `Extension<Uuid>` would conflict.
#[derive(Debug, Clone, Copy)]
pub struct UserId(pub Uuid);

#[derive(Debug, Clone, Copy)]
pub struct SessionId(pub Uuid);

pub async fn require_auth(
    State(state): State<AppState>,
    jar: CookieJar,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let token = match jar.get("session").map(|c| c.value().to_owned()) {
        Some(t) => t,
        None => return Redirect::to("/login").into_response(),
    };

    let token_hash = hash_token(&token);
    let session = match sq::find_by_token_hash(&state.pool, &token_hash).await {
        Ok(Some(s)) => s,
        _ => return Redirect::to("/login").into_response(),
    };

    let user = match uq::find_by_id(&state.pool, session.user_id).await {
        Ok(Some(u)) => u,
        _ => return Redirect::to("/login").into_response(),
    };

    // Restricted session: only allow change-password path
    if session.restricted {
        let path = req.uri().path();
        if path != "/auth/change-password" {
            return Redirect::to("/auth/change-password").into_response();
        }
    }

    // Full session but password needs rotation
    if !session.restricted && user.must_change_password {
        return Redirect::to("/auth/change-password").into_response();
    }

    req.extensions_mut().insert(UserId(user.id));
    req.extensions_mut().insert(SessionId(session.id));
    req.extensions_mut().insert(user.username.clone());
    next.run(req).await
}
