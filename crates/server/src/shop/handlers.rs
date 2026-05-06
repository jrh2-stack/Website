use axum::{
    extract::{Query, State},
    response::{Html, IntoResponse, Response},
    Extension, Form,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::middleware::UserId;
use crate::error::AppError;
use crate::state::AppState;
use db::queries::shop as sq;

#[derive(Deserialize)]
pub struct ShopQuery {
    pub tab: Option<String>,
}

pub async fn shop_page(
    State(state): State<AppState>,
    Extension(username): Extension<String>,
    Query(q): Query<ShopQuery>,
) -> Result<Html<String>, AppError> {
    let tab = q.tab.as_deref().unwrap_or("digital");
    let item_type = match tab {
        "physical" => "physical",
        _ => "digital",
    };

    let items = sq::list_items(&state.pool, item_type).await?;

    let mut ctx = tera::Context::new();
    ctx.insert("username", &username);
    ctx.insert("active_page", "shop");
    ctx.insert("items", &items);
    ctx.insert("active_tab", tab);
    let html = state.tera.render("shop/index.html.tera", &ctx)?;
    Ok(Html(html))
}

#[derive(Deserialize)]
pub struct OrderForm {
    pub item_id: Uuid,
    pub quantity: i32,
    pub shipping_name: Option<String>,
    pub shipping_address: Option<String>,
    pub shipping_city: Option<String>,
    pub shipping_country: Option<String>,
}

pub async fn create_order(
    State(state): State<AppState>,
    Extension(UserId(user_id)): Extension<UserId>,
    Form(form): Form<OrderForm>,
) -> Result<Response, AppError> {
    let item = sq::get_item(&state.pool, form.item_id)
        .await?
        .ok_or(AppError::NotFound)?;

    if !item.is_available {
        return Err(AppError::Validation("Item is not available.".into()));
    }
    if form.quantity < 1 {
        return Err(AppError::Validation("Quantity must be at least 1.".into()));
    }

    let total_cents = item.price_cents * form.quantity as i64;

    let shipping_addr = if item.item_type == "physical" {
        let name = form.shipping_name.ok_or(AppError::Validation(
            "Shipping name required for physical items.".into(),
        ))?;
        let addr = form.shipping_address.ok_or(AppError::Validation(
            "Shipping address required for physical items.".into(),
        ))?;
        Some(serde_json::json!({
            "name": name,
            "address": addr,
            "city": form.shipping_city,
            "country": form.shipping_country,
        }))
    } else {
        None
    };

    let order = sq::create_order(
        &state.pool,
        user_id,
        form.item_id,
        form.quantity,
        total_cents,
        shipping_addr,
    )
    .await?;

    Ok((
        axum::http::StatusCode::SEE_OTHER,
        [(
            "Location",
            format!("/shop?tab={}&order={}", item.item_type, order.id),
        )],
    )
        .into_response())
}
