use axum::{body::Body, http::Request, middleware::Next, response::Response};

pub async fn privacy_headers(req: Request<Body>, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert("Referrer-Policy", "no-referrer".parse().unwrap());
    headers.insert(
        "Content-Security-Policy",
        "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'"
            .parse()
            .unwrap(),
    );
    headers.insert("X-Frame-Options", "DENY".parse().unwrap());
    headers.insert("X-Content-Type-Options", "nosniff".parse().unwrap());
    headers.insert(
        "Permissions-Policy",
        "geolocation=(), microphone=(), camera=()".parse().unwrap(),
    );
    headers.insert("Cross-Origin-Opener-Policy", "same-origin".parse().unwrap());
    resp
}
