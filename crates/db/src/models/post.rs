use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Post {
    pub id: Uuid,
    pub community_id: Uuid,
    pub author_id: Uuid,
    pub title: String,
    pub body: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: Option<OffsetDateTime>,
    pub is_deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PostWithMeta {
    pub id: Uuid,
    pub community_id: Uuid,
    pub community_name: String,
    pub author_id: Uuid,
    pub author_username: String,
    pub title: String,
    pub body: Option<String>,
    pub created_at: OffsetDateTime,
    pub score: i64,
    pub comment_count: i64,
    pub user_vote: Option<i16>,
}
