use db::PgPool;
use std::time::Duration;

pub fn spawn(pool: PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600));
        loop {
            interval.tick().await;
            match db::queries::sessions::delete_expired_sessions(&pool).await {
                Ok(n) if n > 0 => tracing::debug!("Deleted {} expired sessions", n),
                Err(e) => tracing::error!("Session cleanup error: {}", e),
                _ => {}
            }
        }
    });
}
