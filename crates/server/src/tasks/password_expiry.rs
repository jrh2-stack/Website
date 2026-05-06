use db::PgPool;
use std::time::Duration;

pub fn spawn(pool: PgPool, expiry_days: u32) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600));
        loop {
            interval.tick().await;
            match db::queries::users::flag_expired_passwords(&pool, expiry_days as i32).await {
                Ok(n) if n > 0 => tracing::info!("Flagged {} accounts for password rotation", n),
                Err(e) => tracing::error!("Password expiry task error: {}", e),
                _ => {}
            }
        }
    });
}
