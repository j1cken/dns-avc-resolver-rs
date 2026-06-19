use axum::{extract::Path, response::IntoResponse, Json};
use serde::Serialize;
use tracing::info;

use crate::{dns::resolve_avc, error::AppError};

/// Successful response body returned for a domain that has AVC records.
#[derive(Debug, Serialize)]
pub struct AvcResponse {
    /// The domain name that was queried.
    pub domain: String,
    /// The decoded AVC record strings, in the order returned by the resolver.
    pub records: Vec<String>,
}

/// `GET /resolve/:domain`
///
/// Resolves DNS AVC (type 258) records for the given domain and returns them
/// as a JSON array, mirroring `dig +short -t AVC <domain>`.
///
/// # Responses
///
/// | Status | Condition |
/// |--------|-----------|
/// | 200    | One or more AVC records found |
/// | 400    | Domain name is syntactically invalid |
/// | 404    | No AVC records exist for this domain |
/// | 502    | DNS/network failure during resolution |
pub async fn resolve_handler(Path(domain): Path<String>) -> Result<impl IntoResponse, AppError> {
    info!(domain = %domain, "AVC lookup requested");

    let records = resolve_avc(&domain).await?;

    info!(domain = %domain, count = records.len(), "AVC lookup succeeded");

    Ok(Json(AvcResponse { domain, records }))
}
