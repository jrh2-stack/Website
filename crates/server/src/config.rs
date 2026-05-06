use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub password_expiry_days: u32,
    pub session_ttl_days: u32,
    pub secure_cookies: bool,
    pub master_key: Vec<u8>,
    pub tor_socks5: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".into()),
            password_expiry_days: env::var("PASSWORD_EXPIRY_DAYS")
                .unwrap_or_else(|_| "14".into())
                .parse()?,
            session_ttl_days: env::var("SESSION_TTL_DAYS")
                .unwrap_or_else(|_| "7".into())
                .parse()?,
            secure_cookies: env::var("SECURE_COOKIES")
                .unwrap_or_else(|_| "false".into())
                .parse()?,
            master_key: hex::decode(required("MASTER_KEY")?)?,
            tor_socks5: env::var("TOR_SOCKS5")
                .unwrap_or_else(|_| "socks5h://127.0.0.1:9050".into()),
        })
    }
}

fn required(key: &str) -> anyhow::Result<String> {
    env::var(key).map_err(|_| anyhow::anyhow!("Missing required env var: {}", key))
}
