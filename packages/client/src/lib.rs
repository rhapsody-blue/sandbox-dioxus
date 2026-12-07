//! Typed HTTP client for the `/api` endpoints (`openapi/openapi.yaml`). In the
//! browser reqwest uses `fetch`; natively (tests, server rendering) it uses
//! hyper.

use std::fmt;

use reqwest::{RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;
use shared::{CreateTask, ErrorBody, Health, Task, UpdateTask, ValidationIssue};

/// Errors a client call can end with. The UI decides what to show for each.
#[derive(Debug, Clone, PartialEq)]
pub enum ApiError {
    /// The request did not reach the server or the connection failed.
    Transport(String),
    /// 404: the task does not exist (or the id is not a UUID).
    NotFound,
    /// 400 with field issues (`Request validation failed`).
    Validation(Vec<ValidationIssue>),
    /// Any other error status, with the `error` message of the body if any.
    Http {
        status: u16,
        message: Option<String>,
    },
    /// The response body did not match the expected shape.
    Decoding(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(message) => write!(f, "transport error: {message}"),
            Self::NotFound => write!(f, "not found"),
            Self::Validation(issues) => write!(f, "validation failed ({} issues)", issues.len()),
            Self::Http {
                status,
                message: Some(message),
            } => write!(f, "HTTP {status}: {message}"),
            Self::Http {
                status,
                message: None,
            } => write!(f, "HTTP {status}"),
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

/// Compared by origin, so it can be a component prop or context value.
impl PartialEq for ApiClient {
    fn eq(&self, other: &Self) -> bool {
        self.base_url == other.base_url
    }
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
        json(self.send(self.http.get(self.url("/api/health"))).await?).await
    }

    /// All tasks, newest first.
    pub async fn list_tasks(&self) -> Result<Vec<Task>, ApiError> {
        json(self.send(self.http.get(self.url("/api/tasks"))).await?).await
    }

    pub async fn get_task(&self, id: &str) -> Result<Task, ApiError> {
        json(self.send(self.http.get(self.task_url(id))).await?).await
    }

    pub async fn create_task(&self, body: &CreateTask) -> Result<Task, ApiError> {
        let request = self.http.post(self.url("/api/tasks")).json(body);
        json(self.send(request).await?).await
    }

    pub async fn update_task(&self, id: &str, body: &UpdateTask) -> Result<Task, ApiError> {
        let request = self.http.put(self.task_url(id)).json(body);
        json(self.send(request).await?).await
    }

    pub async fn delete_task(&self, id: &str) -> Result<(), ApiError> {
        self.send(self.http.delete(self.task_url(id))).await?;
        Ok(())
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    /// The id comes from the page URL, so it is percent-encoded as one path
    /// segment: `a/b` must not reach another route.
    fn task_url(&self, id: &str) -> String {
        self.url(&format!("/api/tasks/{}", encode_segment(id)))
    }

    /// Sends the request and turns error statuses into [`ApiError`].
    async fn send(&self, request: RequestBuilder) -> Result<Response, ApiError> {
        let response = request
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        // The body is informative only; a missing or odd body keeps the status.
        let body = response.json::<ErrorBody>().await.ok();
        Err(match (status, body) {
            (StatusCode::NOT_FOUND, _) => ApiError::NotFound,
            (StatusCode::BAD_REQUEST, Some(body)) if !body.issues.is_empty() => {
                ApiError::Validation(body.issues)
            }
            (status, body) => ApiError::Http {
                status: status.as_u16(),
                message: body.map(|body| body.error),
            },
        })
    }
}

async fn json<T: DeserializeOwned>(response: Response) -> Result<T, ApiError> {
    response
        .json()
        .await
        .map_err(|error| ApiError::Decoding(error.to_string()))
}

/// Percent-encodes everything but RFC 3986 unreserved characters.
fn encode_segment(segment: &str) -> String {
    let mut encoded = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_encoded_as_one_path_segment() {
        assert_eq!(
            encode_segment("01a25099-4f45-70fe-b913-f641645a86a3"),
            "01a25099-4f45-70fe-b913-f641645a86a3"
        );
        assert_eq!(encode_segment("a/b?c#d"), "a%2Fb%3Fc%23d");
        assert_eq!(encode_segment("あ"), "%E3%81%82");
    }

    #[test]
    fn the_base_url_loses_its_trailing_slash() {
        let client = ApiClient::new("http://localhost:3008/");
        assert_eq!(client.task_url("x"), "http://localhost:3008/api/tasks/x");
    }
}
