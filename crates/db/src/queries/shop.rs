use crate::models::shop::{Order, ShopItem};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn list_items(
    pool: &PgPool,
    item_type: &str,
) -> Result<Vec<ShopItem>, sqlx::Error> {
    sqlx::query_as!(
        ShopItem,
        r#"
        SELECT id, name, description, price_cents, item_type, stock, image_url, is_available, created_at
        FROM shop_items
        WHERE item_type = $1 AND is_available = true
        ORDER BY created_at DESC
        "#,
        item_type
    )
    .fetch_all(pool)
    .await
}

pub async fn get_item(pool: &PgPool, item_id: Uuid) -> Result<Option<ShopItem>, sqlx::Error> {
    sqlx::query_as!(
        ShopItem,
        r#"
        SELECT id, name, description, price_cents, item_type, stock, image_url, is_available, created_at
        FROM shop_items WHERE id = $1
        "#,
        item_id
    )
    .fetch_optional(pool)
    .await
}

pub async fn create_order(
    pool: &PgPool,
    user_id: Uuid,
    item_id: Uuid,
    quantity: i32,
    total_cents: i64,
    shipping_addr: Option<serde_json::Value>,
) -> Result<Order, sqlx::Error> {
    sqlx::query_as!(
        Order,
        r#"
        INSERT INTO orders (user_id, item_id, quantity, total_cents, status, shipping_addr)
        VALUES ($1, $2, $3, $4, 'pending', $5)
        RETURNING id, user_id, item_id, quantity, total_cents, status, shipping_addr, created_at
        "#,
        user_id,
        item_id,
        quantity,
        total_cents,
        shipping_addr,
    )
    .fetch_one(pool)
    .await
}
