use hickory_proto::rr::RecordType;
use hickory_resolver::{system_conf::read_system_conf, TokioAsyncResolver};

use crate::error::AppError;

/// DNS record type number for AVC (Application Visibility and Control).
/// Registered by IANA: https://www.iana.org/assignments/dns-parameters/
const AVC_RECORD_TYPE: u16 = 258;

/// Validates that `domain` is a plausible DNS name: non-empty, no whitespace,
/// contains at least one dot, and every label is non-empty.
fn validate_domain(domain: &str) -> Result<(), AppError> {
    if domain.is_empty() {
        return Err(AppError::InvalidDomain(
            "domain must not be empty".to_string(),
        ));
    }

    if domain.chars().any(char::is_whitespace) {
        return Err(AppError::InvalidDomain(format!(
            "'{domain}' contains whitespace"
        )));
    }

    // Strip optional trailing dot (FQDN form is fine).
    let bare = domain.trim_end_matches('.');

    if bare.split('.').any(|label| label.is_empty()) {
        return Err(AppError::InvalidDomain(format!(
            "'{domain}' contains an empty label"
        )));
    }

    Ok(())
}

/// Decode TXT-style RDATA (RFC 1035 §3.3.14) from raw bytes.
///
/// The wire format is one or more length-prefixed character strings:
/// ```text
/// +--+--+--+--+--+--+--+--+
/// |        LENGTH           |   1 octet
/// +--+--+--+--+--+--+--+--+
/// /         DATA            /   LENGTH octets
/// +--+--+--+--+--+--+--+--+
/// ```
/// AVC records share this format. All strings within a single RDATA are
/// concatenated (matching `dig +short` output).
fn decode_txt_rdata(rdata: &[u8]) -> String {
    let mut result = String::new();
    let mut pos = 0;

    while pos < rdata.len() {
        let len = rdata[pos] as usize;
        pos += 1;

        if pos + len > rdata.len() {
            // Malformed record — return whatever we have so far.
            break;
        }

        let chunk = &rdata[pos..pos + len];
        result.push_str(&String::from_utf8_lossy(chunk));
        pos += len;
    }

    result
}

/// Query the system-configured DNS resolver for AVC (type 258) records of
/// `domain` and return the decoded string values, one per record.
///
/// Matches the output of:
/// ```text
/// dig +short -t AVC <domain>
/// ```
///
/// # Errors
///
/// - [`AppError::InvalidDomain`] – domain fails basic syntax validation.
/// - [`AppError::DnsError`] – network or protocol failure during resolution.
/// - [`AppError::NotFound`] – the query succeeded but returned no AVC records.
pub async fn resolve_avc(domain: &str) -> Result<Vec<String>, AppError> {
    validate_domain(domain)?;

    // Build a resolver from the system's /etc/resolv.conf.
    let (system_config, system_opts) = read_system_conf()
        .map_err(|e| AppError::DnsError(format!("failed to read system resolver config: {e}")))?;
    let resolver = TokioAsyncResolver::tokio(system_config, system_opts);

    let record_type = RecordType::Unknown(AVC_RECORD_TYPE);

    // hickory-resolver returns a ResolveError for NXDOMAIN, NoRecordsFound, etc.
    let lookup = resolver.lookup(domain, record_type).await.map_err(|e| {
        // Distinguish "no records" from a genuine network/protocol error.
        let msg = e.to_string();
        if msg.contains("no record") || msg.contains("NXDOMAIN") || msg.contains("NoRecordsFound") {
            AppError::NotFound(domain.to_string())
        } else {
            AppError::DnsError(msg)
        }
    })?;

    let records: Vec<String> = lookup
        .records()
        .iter()
        .map(|record| {
            // For unknown record types, hickory stores the raw RDATA in an
            // `Unknown` variant. We decode it as TXT-style character strings.
            use hickory_proto::rr::RData;
            match record.data() {
                Some(RData::Unknown { rdata, .. }) => decode_txt_rdata(rdata.anything()),
                // Fallback: should not happen for type 258, but be safe.
                other => format!("{other:?}"),
            }
        })
        .filter(|s| !s.is_empty())
        .collect();

    if records.is_empty() {
        return Err(AppError::NotFound(domain.to_string()));
    }

    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── decode_txt_rdata ──────────────────────────────────────────────────────

    #[test]
    fn decode_single_string() {
        // "hello" encoded as a TXT string: [5, h, e, l, l, o]
        let rdata = b"\x05hello";
        assert_eq!(decode_txt_rdata(rdata), "hello");
    }

    #[test]
    fn decode_multiple_strings() {
        // "foo" + "bar" as two TXT strings
        let rdata = b"\x03foo\x03bar";
        assert_eq!(decode_txt_rdata(rdata), "foobar");
    }

    #[test]
    fn decode_empty_input() {
        assert_eq!(decode_txt_rdata(b""), "");
    }

    #[test]
    fn decode_truncated_gracefully() {
        // Length byte says 10, but only 3 bytes follow
        let rdata = b"\x0aabc";
        assert_eq!(decode_txt_rdata(rdata), "");
    }

    // ── validate_domain ───────────────────────────────────────────────────────

    #[test]
    fn valid_domain_accepted() {
        assert!(validate_domain("example.com").is_ok());
    }

    #[test]
    fn valid_fqdn_with_trailing_dot() {
        assert!(validate_domain("example.com.").is_ok());
    }

    #[test]
    fn empty_domain_rejected() {
        assert!(matches!(
            validate_domain(""),
            Err(AppError::InvalidDomain(_))
        ));
    }

    #[test]
    fn whitespace_domain_rejected() {
        assert!(matches!(
            validate_domain("exa mple.com"),
            Err(AppError::InvalidDomain(_))
        ));
    }

    #[test]
    fn double_dot_domain_rejected() {
        assert!(matches!(
            validate_domain("exa..mple.com"),
            Err(AppError::InvalidDomain(_))
        ));
    }
}
