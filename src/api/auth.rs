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
            // Fall back to user config file
            // Note: We use blocking_read here since middleware can't be async for State
            // This is safe because config reads are fast and infrequent
            let config_guard = user_config.try_read();
            config_guard
                .as_ref()
                .ok()
                .and_then(|cfg| cfg.api_key.clone())
                .filter(|k| !k.is_empty())
        });

    // If no API key is configured, allow all requests (development mode)
    if configured_key.is_none() {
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
            if key == *configured {
                return Ok(next.run(req).await);
            }
        }
    }

    // Invalid or missing API key
    Err(StatusCode::UNAUTHORIZED)
}

pub fn check_api_key(request_key: Option<&str>, configured_key: Option<&str>) -> bool {
    match (request_key, configured_key) {
        (Some(req), Some(cfg)) => req == cfg,
        (None, None) => true, // No auth configured
        _ => false,
    }
}
