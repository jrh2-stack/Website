use axum::{
    middleware,
    routing::{delete, get, post},
    Router,
};
use tower_http::services::ServeDir;

use crate::auth::{handlers as auth, middleware::require_auth};
use crate::home::handlers as home;
use crate::posts::handlers as posts;
use crate::posts::vote::vote_handler;
use crate::communities::handlers as communities;
use crate::chats::{handlers as chats, ws::ws_handler};
use crate::shop::handlers as shop;
use crate::users::handlers as users;
use crate::privacy::headers::privacy_headers;
use crate::state::AppState;

pub fn build(state: AppState) -> Router {
    let protected = Router::new()
        .route("/", get(home::feed))
        .route("/posts", post(posts::create_post))
        .route("/posts/:id", get(posts::get_post))
        .route("/posts/:id", delete(posts::delete_post))
        .route("/posts/:id/vote", post(vote_handler))
        .route("/posts/:id/comments", post(posts::create_comment))
        .route("/c/:name", get(communities::community_page))
        .route("/c", post(communities::create_community))
        .route("/chats", get(chats::list_conversations))
        .route("/chats/:user_id", get(chats::conversation_page))
        .route("/chats/:user_id/ws", get(ws_handler))
        .route("/shop", get(shop::shop_page))
        .route("/shop/order", post(shop::create_order))
        .route("/users/:id", get(users::profile))
        .route("/users/:id/friend", post(users::send_friend_request))
        .route("/users/:id/friend/accept", post(users::accept_friend_request))
        .route("/users/me", delete(auth::delete_account))
        .route("/logout", post(auth::post_logout))
        .route(
            "/auth/change-password",
            get(auth::get_change_password).post(auth::post_change_password),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_auth,
        ));

    let public = Router::new()
        .route("/login", get(auth::get_login).post(auth::post_login))
        .route("/register", get(auth::get_register).post(auth::post_register));

    Router::new()
        .merge(protected)
        .merge(public)
        .nest_service("/static", ServeDir::new("static"))
        .layer(middleware::from_fn(privacy_headers))
        .with_state(state)
}
