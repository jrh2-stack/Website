use crate::models::comment::Comment;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_comment(
    pool: &PgPool,
    post_id: Uuid,
    author_id: Uuid,
    parent_id: Option<Uuid>,
    body: &str,
) -> Result<Comment, sqlx::Error> {
    sqlx::query_as!(
        Comment,
        r#"
        INSERT INTO comments (post_id, author_id, parent_id, body)
        VALUES ($1, $2, $3, $4)
        RETURNING
            id, post_id, author_id,
            (SELECT username FROM users WHERE id = author_id) AS "author_username!",
            parent_id, body, created_at, is_deleted,
            0::bigint AS "score!: i64"
        "#,
        post_id,
        author_id,
        parent_id,
        body,
    )
    .fetch_one(pool)
    .await
}

pub async fn get_comments_for_post(
    pool: &PgPool,
    post_id: Uuid,
) -> Result<Vec<Comment>, sqlx::Error> {
    sqlx::query_as!(
        Comment,
        r#"
        SELECT
            c.id,
            c.post_id,
            c.author_id,
            u.username AS author_username,
            c.parent_id,
            c.body,
            c.created_at,
            c.is_deleted,
            COALESCE(SUM(v.value), 0) AS "score!: i64"
        FROM comments c
        JOIN users u ON u.id = c.author_id
        LEFT JOIN votes v ON v.target_id = c.id AND v.target_type = 'comment'
        WHERE c.post_id = $1
        GROUP BY c.id, u.username
        ORDER BY c.created_at ASC
        "#,
        post_id
    )
    .fetch_all(pool)
    .await
}
