use crate::models::community::Community;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_community(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
    created_by: Uuid,
) -> Result<Community, sqlx::Error> {
    sqlx::query_as!(
        Community,
        r#"
        INSERT INTO communities (name, description, created_by)
        VALUES ($1, $2, $3)
        RETURNING id, name, description, created_by, created_at
        "#,
        name,
        description,
        created_by,
    )
    .fetch_one(pool)
    .await
}

pub async fn find_by_name(pool: &PgPool, name: &str) -> Result<Option<Community>, sqlx::Error> {
    sqlx::query_as!(
        Community,
        "SELECT id, name, description, created_by, created_at FROM communities WHERE name = $1",
        name
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_communities(pool: &PgPool) -> Result<Vec<Community>, sqlx::Error> {
    sqlx::query_as!(
        Community,
        "SELECT id, name, description, created_by, created_at FROM communities ORDER BY name"
    )
    .fetch_all(pool)
    .await
}
