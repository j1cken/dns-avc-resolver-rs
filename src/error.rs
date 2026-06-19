use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// All error conditions the service can encounter.
#[derive(Debug, Error)]
pub enum AppError {
    /// The domain name provided by the caller is syntactically invalid.
    #[error("Invalid domain name: {0}")]
    InvalidDomain(String),

    /// The DNS lookup completed but returned no AVC records (NXDOMAIN or
    /// simply no records of type 258 present).
    #[error("No AVC records found for domain: {0}")]
    NotFound(String),

    /// Any lower-level DNS or network failure.
    #[error("DNS resolution failed: {0}")]
    DnsError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::InvalidDomain(_) => StatusCode::BAD_REQUEST,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::DnsError(_) => StatusCode::BAD_GATEWAY,
        };

        let body = Json(json!({ "error": self.to_string() }));
        (status, body).into_response()
    }
}
