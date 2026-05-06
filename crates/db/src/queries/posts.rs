use crate::models::post::{Post, PostWithMeta};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_post(
    pool: &PgPool,
    community_id: Uuid,
    author_id: Uuid,
    title: &str,
    body: Option<&str>,
) -> Result<Post, sqlx::Error> {
    sqlx::query_as!(
        Post,
        r#"
        INSERT INTO posts (community_id, author_id, title, body)
        VALUES ($1, $2, $3, $4)
        RETURNING id, community_id, author_id, title, body, created_at, updated_at, is_deleted
        "#,
        community_id,
        author_id,
        title,
        body,
    )
    .fetch_one(pool)
    .await
}

pub async fn get_feed(
    pool: &PgPool,
    viewer_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<PostWithMeta>, sqlx::Error> {
    sqlx::query_as!(
        PostWithMeta,
        r#"
        SELECT
            p.id,
            p.community_id,
            c.name AS community_name,
            p.author_id,
            u.username AS author_username,
            p.title,
            p.body,
            p.created_at,
            COALESCE(SUM(v.value), 0) AS "score!: i64",
            COUNT(DISTINCT cm.id) AS "comment_count!: i64",
            MAX(CASE WHEN v2.user_id = $1 THEN v2.value END) AS "user_vote?: i16"
        FROM posts p
        JOIN communities c ON c.id = p.community_id
        JOIN users u ON u.id = p.author_id
        LEFT JOIN votes v ON v.target_id = p.id AND v.target_type = 'post'
        LEFT JOIN comments cm ON cm.post_id = p.id AND cm.is_deleted = false
        LEFT JOIN votes v2 ON v2.target_id = p.id AND v2.target_type = 'post' AND v2.user_id = $1
        WHERE p.is_deleted = false
          AND (
            p.author_id = $1
            OR p.author_id IN (
                SELECT CASE WHEN f.requester_id = $1 THEN f.addressee_id ELSE f.requester_id END
                FROM friendships f
                WHERE (f.requester_id = $1 OR f.addressee_id = $1) AND f.status = 'accepted'
            )
            OR true
          )
        GROUP BY p.id, c.name, u.username
        ORDER BY p.created_at DESC
        LIMIT $2 OFFSET $3
        "#,
        viewer_id,
        limit,
        offset,
    )
    .fetch_all(pool)
    .await
}

pub async fn get_post(
    pool: &PgPool,
    post_id: Uuid,
    viewer_id: Uuid,
) -> Result<Option<PostWithMeta>, sqlx::Error> {
    sqlx::query_as!(
        PostWithMeta,
        r#"
        SELECT
            p.id,
            p.community_id,
            c.name AS community_name,
            p.author_id,
            u.username AS author_username,
            p.title,
            p.body,
            p.created_at,
            COALESCE(SUM(v.value), 0) AS "score!: i64",
            COUNT(DISTINCT cm.id) AS "comment_count!: i64",
            MAX(CASE WHEN v2.user_id = $2 THEN v2.value END) AS "user_vote?: i16"
        FROM posts p
        JOIN communities c ON c.id = p.community_id
        JOIN users u ON u.id = p.author_id
        LEFT JOIN votes v ON v.target_id = p.id AND v.target_type = 'post'
        LEFT JOIN comments cm ON cm.post_id = p.id AND cm.is_deleted = false
        LEFT JOIN votes v2 ON v2.target_id = p.id AND v2.target_type = 'post' AND v2.user_id = $2
        WHERE p.id = $1 AND p.is_deleted = false
        GROUP BY p.id, c.name, u.username
        "#,
        post_id,
        viewer_id,
    )
    .fetch_optional(pool)
    .await
}

pub async fn delete_post(
    pool: &PgPool,
    post_id: Uuid,
    author_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE posts SET is_deleted = true WHERE id = $1 AND author_id = $2",
        post_id,
        author_id,
    )
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
