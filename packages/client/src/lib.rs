//! Typed HTTP client for the `/api` endpoints, used by both the web (fetch)
//! and iOS (native) builds.

use std::fmt;

use serde::de::DeserializeOwned;
use shared::Health;

/// Errors a client call can end with. The UI decides what to show for each.
#[derive(Debug, Clone, PartialEq)]
pub enum ApiError {
    /// The request did not reach the server or the connection failed.
    Transport(String),
    /// The server answered with an unexpected status.
    Http { status: u16 },
    /// The response body did not match the expected shape.
    Decoding(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(message) => write!(f, "transport error: {message}"),
            Self::Http { status } => write!(f, "unexpected HTTP status {status}"),
            Self::Decoding(message) => write!(f, "invalid response: {message}"),
        }
    }
}

impl std::error::Error for ApiError {}

/// A client bound to one server origin, e.g. `http://127.0.0.1:3008`.
#[derive(Debug, Clone)]
pub struct ApiClient {
    base_url: String,
    http: reqwest::Client,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_owned();
        Self {
            base_url,
            http: reqwest::Client::new(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn health(&self) -> Result<Health, ApiError> {
        self.get_json("/api/health").await
    }

    async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        let response = self
            .http
            .get(format!("{}{path}", self.base_url))
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        let status = response.status();
        if !status.is_success() {
            return Err(ApiError::Http {
                status: status.as_u16(),
            });
        }
        response
            .json()
            .await
            .map_err(|error| ApiError::Decoding(error.to_string()))
    }
}
