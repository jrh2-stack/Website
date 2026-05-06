use reqwest::Client;

/// Build an HTTP client that routes all connections through Tor's SOCKS5 port.
/// DNS resolution also happens through Tor (socks5h://), preventing DNS leaks.
pub fn tor_client(tor_socks5: &str) -> reqwest::Result<Client> {
    let proxy = reqwest::Proxy::all(tor_socks5)?;
    Client::builder()
        .proxy(proxy)
        .user_agent("Mozilla/5.0") // blend in with browser traffic
        .build()
}
