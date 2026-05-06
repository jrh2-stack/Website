use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use serde::Deserialize;
use time::{Duration, OffsetDateTime};

use crate::state::AppState;
use crate::auth::{password, session as sess, middleware::{UserId, SessionId}};
use crate::error::AppError;
use db::queries::{sessions as sq, users as uq};
use db::models::user::NewUser;

pub async fn get_login(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let html = state.tera.render("auth/login.html.tera", &tera::Context::new())?;
    Ok(Html(html))
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub secret_code: String,
    pub password: String,
}

pub async fn post_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    let user = uq::find_by_username(&state.pool, &form.username)
        .await?
        .ok_or(AppError::InvalidCredentials)?;

    if !password::verify_credential(&form.secret_code, &user.secret_code_hash) {
        return Err(AppError::InvalidCredentials);
    }
    if !password::verify_credential(&form.password, &user.password_hash) {
        return Err(AppError::InvalidCredentials);
    }

    let password_age = OffsetDateTime::now_utc() - user.password_created_at;
    let expiry_days = state.config.password_expiry_days as i64;
    let needs_change = user.must_change_password || password_age > Duration::days(expiry_days);

    let token = sess::generate_token();
    let token_hash = sess::hash_token(&token);

    if needs_change {
        // Issue a restricted session valid for 15 minutes
        let expires_at = OffsetDateTime::now_utc() + Duration::minutes(15);
        sq::create_session(&state.pool, user.id, &token_hash, expires_at, true).await?;
        let cookie = build_session_cookie(token, state.config.secure_cookies);
        return Ok((jar.add(cookie), Redirect::to("/auth/change-password")).into_response());
    }

    let expires_at =
        OffsetDateTime::now_utc() + Duration::days(state.config.session_ttl_days as i64);
    sq::create_session(&state.pool, user.id, &token_hash, expires_at, false).await?;
    let cookie = build_session_cookie(token, state.config.secure_cookies);
    Ok((jar.add(cookie), Redirect::to("/")).into_response())
}

#[derive(Deserialize)]
pub struct RegisterForm {
    pub username: String,
}

pub async fn get_register(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let html = state.tera.render("auth/register.html.tera", &tera::Context::new())?;
    Ok(Html(html))
}

pub async fn post_register(
    State(state): State<AppState>,
    Form(form): Form<RegisterForm>,
) -> Result<Html<String>, AppError> {
    let raw_password = password::generate_password();
    let raw_code = password::generate_secret_code();

    let password_hash = password::hash_credential(&raw_password)
        .map_err(|_| AppError::Internal("password hashing failed".into()))?;
    let secret_code_hash = password::hash_credential(&raw_code)
        .map_err(|_| AppError::Internal("code hashing failed".into()))?;

    uq::create_user(
        &state.pool,
        &NewUser {
            username: form.username.clone(),
            secret_code_hash,
            password_hash,
        },
    )
    .await?;

    let mut ctx = tera::Context::new();
    ctx.insert("username", &form.username);
    ctx.insert("secret_code", &raw_code);
    ctx.insert("password", &raw_password);
    let html = state.tera.render("auth/register_success.html.tera", &ctx)?;
    Ok(Html(html))
}

pub async fn post_logout(
    State(state): State<AppState>,
    jar: CookieJar,
    axum::Extension(SessionId(session_id)): axum::Extension<SessionId>,
) -> impl IntoResponse {
    let _ = sq::delete_session(&state.pool, session_id).await;
    let removal = Cookie::build(("session", ""))
        .path("/")
        .max_age(time::Duration::seconds(-1))
        .build();
    (jar.add(removal), Redirect::to("/login"))
}

#[derive(Deserialize)]
pub struct ChangePasswordForm {
    pub new_password: String,
    pub confirm_password: String,
}

pub async fn get_change_password(
    State(state): State<AppState>,
) -> Result<Html<String>, AppError> {
    let html = state
        .tera
        .render("auth/change_password.html.tera", &tera::Context::new())?;
    Ok(Html(html))
}

pub async fn post_change_password(
    State(state): State<AppState>,
    axum::Extension(UserId(user_id)): axum::Extension<UserId>,
    axum::Extension(SessionId(session_id)): axum::Extension<SessionId>,
    Form(form): Form<ChangePasswordForm>,
) -> Result<Response, AppError> {
    if form.new_password != form.confirm_password {
        return Err(AppError::Validation("Passwords do not match.".into()));
    }
    password::validate_new_password(&form.new_password)
        .map_err(|e| AppError::Validation(e.into()))?;

    let new_hash = password::hash_credential(&form.new_password)
        .map_err(|_| AppError::Internal("hashing failed".into()))?;

    uq::update_password(&state.pool, user_id, &new_hash).await?;
    sq::delete_session(&state.pool, session_id).await?;

    Ok((StatusCode::SEE_OTHER, [("Location", "/login")]).into_response())
}

pub async fn delete_account(
    State(state): State<AppState>,
    axum::Extension(UserId(user_id)): axum::Extension<UserId>,
) -> Result<Response, AppError> {
    uq::delete_user(&state.pool, user_id).await?;
    Ok(Redirect::to("/login").into_response())
}

fn build_session_cookie(token: String, secure: bool) -> Cookie<'static> {
    Cookie::build(("session", token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict)
        .secure(secure)
        .build()
}
