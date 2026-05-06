use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub secret_code_hash: String,
    pub password_hash: String,
    pub password_created_at: OffsetDateTime,
    pub must_change_password: bool,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize)]
pub struct NewUser {
    pub username: String,
    pub secret_code_hash: String,
    pub password_hash: String,
}
