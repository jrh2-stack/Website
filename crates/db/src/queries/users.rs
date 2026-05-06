use crate::models::user::{NewUser, User};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_user(pool: &PgPool, new_user: &NewUser) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (username, secret_code_hash, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, username, secret_code_hash, password_hash,
                  password_created_at, must_change_password, created_at
        "#,
        new_user.username,
        new_user.secret_code_hash,
        new_user.password_hash,
    )
    .fetch_one(pool)
    .await
}

pub async fn find_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, username, secret_code_hash, password_hash,
               password_created_at, must_change_password, created_at
        FROM users WHERE username = $1
        "#,
        username
    )
    .fetch_optional(pool)
    .await
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, username, secret_code_hash, password_hash,
               password_created_at, must_change_password, created_at
        FROM users WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await
}

pub async fn update_password(
    pool: &PgPool,
    user_id: Uuid,
    new_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE users
        SET password_hash = $1,
            password_created_at = NOW(),
            must_change_password = false
        WHERE id = $2
        "#,
        new_hash,
        user_id
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_user(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM users WHERE id = $1", user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn flag_expired_passwords(pool: &PgPool, days: i32) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        r#"
        UPDATE users
        SET must_change_password = true
        WHERE password_created_at < NOW() - ($1 || ' days')::INTERVAL
          AND must_change_password = false
        "#,
        days.to_string()
    )
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}
