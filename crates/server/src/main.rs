mod auth;
mod chats;
mod communities;
mod config;
mod error;
mod home;
mod posts;
mod privacy;
mod router;
mod shop;
mod state;
mod tasks;
mod users;

use anyhow::Context;
use tera::Tera;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = config::Config::from_env().context("loading config")?;

    let pool = db::connect(&config.database_url)
        .await
        .context("connecting to database")?;

    sqlx::migrate!("../../migrations")
        .run(&pool)
        .await
        .context("running migrations")?;

    let tera = Tera::new("templates/**/*.tera").context("loading templates")?;

    let http = privacy::outbound::tor_client(&config.tor_socks5)
        .context("building outbound HTTP client")?;

    let state = state::AppState::new(pool.clone(), tera, config.clone(), http);

    tasks::password_expiry::spawn(pool.clone(), config.password_expiry_days);
    tasks::session_cleanup::spawn(pool.clone());

    let app = router::build(state);
    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .context("binding TCP listener")?;

    tracing::info!("Listening on {}", config.bind_addr);
    axum::serve(listener, app).await.context("server error")?;

    Ok(())
}
