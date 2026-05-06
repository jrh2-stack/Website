use crate::models::message::DirectMessage;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn store_message(
    pool: &PgPool,
    sender_id: Uuid,
    recipient_id: Uuid,
    body_enc: &str,
) -> Result<DirectMessage, sqlx::Error> {
    sqlx::query_as!(
        DirectMessage,
        r#"
        INSERT INTO direct_messages (sender_id, recipient_id, body_enc)
        VALUES ($1, $2, $3)
        RETURNING id, sender_id, recipient_id, body_enc, sent_at, read_at
        "#,
        sender_id,
        recipient_id,
        body_enc,
    )
    .fetch_one(pool)
    .await
}

pub async fn get_conversation(
    pool: &PgPool,
    user_a: Uuid,
    user_b: Uuid,
    limit: i64,
) -> Result<Vec<DirectMessage>, sqlx::Error> {
    sqlx::query_as!(
        DirectMessage,
        r#"
        SELECT id, sender_id, recipient_id, body_enc, sent_at, read_at
        FROM direct_messages
        WHERE (sender_id = $1 AND recipient_id = $2)
           OR (sender_id = $2 AND recipient_id = $1)
        ORDER BY sent_at DESC
        LIMIT $3
        "#,
        user_a,
        user_b,
        limit,
    )
    .fetch_all(pool)
    .await
}

pub async fn list_conversations(pool: &PgPool, user_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT DISTINCT
            CASE WHEN sender_id = $1 THEN recipient_id ELSE sender_id END AS "other_id!"
        FROM direct_messages
        WHERE sender_id = $1 OR recipient_id = $1
        "#,
        user_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| r.other_id).collect())
}

pub async fn mark_read(pool: &PgPool, user_id: Uuid, sender_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE direct_messages
        SET read_at = NOW()
        WHERE recipient_id = $1 AND sender_id = $2 AND read_at IS NULL
        "#,
        user_id,
        sender_id,
    )
    .execute(pool)
    .await?;
    Ok(())
}
