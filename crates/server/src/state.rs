use dashmap::DashMap;
use db::models::message::ChatMessage;
use db::PgPool;
use std::sync::Arc;
use tera::Tera;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::config::Config;

pub type BroadcastMap = Arc<DashMap<(Uuid, Uuid), broadcast::Sender<ChatMessage>>>;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub tera: Arc<Tera>,
    pub config: Arc<Config>,
    /// Per-DM-pair broadcast channels for real-time chat
    pub dm_channels: BroadcastMap,
    /// Outbound HTTP client (routes through Tor SOCKS5); used by handlers that make external requests
    #[allow(dead_code)]
    pub http: reqwest::Client,
}

impl AppState {
    pub fn new(pool: PgPool, tera: Tera, config: Config, http: reqwest::Client) -> Self {
        Self {
            pool,
            tera: Arc::new(tera),
            config: Arc::new(config),
            dm_channels: Arc::new(DashMap::new()),
            http,
        }
    }
}
