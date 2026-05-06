use sqlx::PgPool;
use uuid::Uuid;

pub async fn upsert_vote(
    pool: &PgPool,
    user_id: Uuid,
    target_type: &str,
    target_id: Uuid,
    value: i16,
) -> Result<i64, sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO votes (user_id, target_type, target_id, value)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (user_id, target_type, target_id)
        DO UPDATE SET value = EXCLUDED.value
        "#,
        user_id,
        target_type,
        target_id,
        value,
    )
    .execute(pool)
    .await?;

    let row = sqlx::query!(
        r#"
        SELECT COALESCE(SUM(value), 0) AS "score!: i64"
        FROM votes WHERE target_type = $1 AND target_id = $2
        "#,
        target_type,
        target_id,
    )
    .fetch_one(pool)
    .await?;

    Ok(row.score)
}
