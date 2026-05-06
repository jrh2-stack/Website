use crate::models::friendship::Friendship;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn send_request(
    pool: &PgPool,
    requester_id: Uuid,
    addressee_id: Uuid,
) -> Result<Friendship, sqlx::Error> {
    sqlx::query_as!(
        Friendship,
        r#"
        INSERT INTO friendships (requester_id, addressee_id, status)
        VALUES ($1, $2, 'pending')
        ON CONFLICT (requester_id, addressee_id) DO NOTHING
        RETURNING id, requester_id, addressee_id, status, created_at
        "#,
        requester_id,
        addressee_id,
    )
    .fetch_one(pool)
    .await
}

pub async fn accept_request(
    pool: &PgPool,
    requester_id: Uuid,
    addressee_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        r#"
        UPDATE friendships SET status = 'accepted'
        WHERE requester_id = $1 AND addressee_id = $2 AND status = 'pending'
        "#,
        requester_id,
        addressee_id,
    )
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_friends(pool: &PgPool, user_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT CASE WHEN requester_id = $1 THEN addressee_id ELSE requester_id END AS "friend_id!"
        FROM friendships
        WHERE (requester_id = $1 OR addressee_id = $1) AND status = 'accepted'
        "#,
        user_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| r.friend_id).collect())
}
