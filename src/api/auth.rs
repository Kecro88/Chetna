//! Authentication middleware for Chetna API
//!
//! Provides optional API key authentication for securing the service.
//! Supports both environment variable (CHETNA_API_KEY) and user config file.

use axum::{
    extract::State,
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::config_file::UserConfig;

fn timing_safe_eq(a: &str, b: &str) -> bool {
    use std::hint::black_box;
    if a.len() != b.len() {
        return false;
    }
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let mut result = 0u8;
    for i in 0..a_bytes.len() {
        result |= a_bytes[i] ^ b_bytes[i];
        black_box(result);
    }
    result == 0
}

pub type SharedConfig = Arc<RwLock<UserConfig>>;

pub async fn api_key_auth(
    State(user_config): State<SharedConfig>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let uri = req.uri();

    // Skip auth for health check, root, and static content
    let public_paths = ["/health", "/", "/docs", "/index.html"];
    if public_paths.iter().any(|p| uri.path() == *p) || uri.path().starts_with("/static") {
        return Ok(next.run(req).await);
    }

    // Check if API key is configured (from env or user config)
    // Environment variable takes precedence
    let configured_key = std::env::var("CHETNA_API_KEY")
        .ok()
        .filter(|k| !k.is_empty())
        .or_else(|| {
            // Try to read from config - if fails (locked), skip auth
            match user_config.try_read() {
                Ok(config_guard) => config_guard.api_key.clone().filter(|k| !k.is_empty()),
                Err(_) => None, // Config locked, skip auth
            }
        });

    // If no API key is configured, allow all requests (development mode)
    if configured_key.is_none() {
        use std::sync::Once;
        static WARNED: Once = Once::new();
        WARNED.call_once(|| {
            tracing::warn!("API authentication is DISABLED - no CHETNA_API_KEY configured. This is insecure for production!");
        });
        return Ok(next.run(req).await);
    }

    // Check for API key in header
    let api_key = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string());

    // Validate API key
    if let Some(key) = api_key {
        if let Some(ref configured) = configured_key {
            if timing_safe_eq(&key, configured) {
                return Ok(next.run(req).await);
            }
        }
    }

    // Invalid or missing API key
    Err(StatusCode::UNAUTHORIZED)
}

pub fn check_api_key(request_key: Option<&str>, configured_key: Option<&str>) -> bool {
    match (request_key, configured_key) {
        (Some(req), Some(cfg)) => timing_safe_eq(req, cfg),
        (None, None) => true, // No auth configured
        _ => false,
    }
}
