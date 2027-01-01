//! Strict parser for a locally cached PhishDestroy Primary feed.
//!
//! This module deliberately does not perform network requests or block
//! navigation. Feed acquisition, checksum verification, atomic persistence,
//! and user-facing warning behavior belong to separate layers.

use std::collections::HashSet;

use serde::Deserialize;
use url::{Host, Url};

const MAX_FEED_BYTES: usize = 32 * 1024 * 1024;
const MAX_FEED_ENTRIES: usize = 1_000_000;

#[derive(Debug, Deserialize)]
struct FeedEnvelope {
    list: String,
    count: usize,
    updated_at: String,
    domains: Vec<String>,
}

/// A validated, normalized snapshot of the provider's own Primary list.
#[derive(Debug, Clone)]
pub struct ThreatList {
    pub updated_at: String,
    domains: HashSet<String>,
}

impl ThreatList {
    /// Returns true only for an exact hostname match.
    ///
    /// Subdomain inheritance is intentionally not implemented here: doing it
    /// safely requires a maintained Public Suffix List and explicit handling
    /// for shared-hosting suffixes.
    pub fn contains_exact_host(&self, host: &str) -> bool {
        normalize_domain(host)
            .map(|normalized| self.domains.contains(&normalized))
            .unwrap_or(false)
    }

    pub fn len(&self) -> usize {
        self.domains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }
}

/// Parse the documented JSON envelope from the `primary` feed.
///
/// This validates structure and every hostname before returning a usable
/// snapshot. It does not establish that the downloaded bytes are authentic;
/// callers must verify the provider's published SHA-256 metadata first.
pub fn parse_primary_feed(bytes: &[u8]) -> Result<ThreatList, String> {
    if bytes.is_empty() {
        return Err("El feed está vacío".to_string());
    }
    if bytes.len() > MAX_FEED_BYTES {
        return Err("El feed supera el límite de tamaño permitido".to_string());
    }

    let envelope: FeedEnvelope = serde_json::from_slice(bytes)
        .map_err(|error| format!("El JSON del feed no es válido: {error}"))?;

    if envelope.list != "primary" {
        return Err("Solo se acepta el feed Primary".to_string());
    }
    if envelope.updated_at.trim().is_empty() || envelope.updated_at.len() > 64 {
        return Err("La fecha de actualización del feed no es válida".to_string());
    }
    if envelope.count == 0 || envelope.count > MAX_FEED_ENTRIES {
        return Err("El número de entradas del feed está fuera de los límites".to_string());
    }
    if envelope.count != envelope.domains.len() {
        return Err("El contador del feed no coincide con sus entradas".to_string());
    }

    let mut domains = HashSet::with_capacity(envelope.domains.len());
    for entry in envelope.domains {
        let normalized = normalize_domain(&entry)
            .map_err(|error| format!("Entrada de dominio no válida: {entry:?}: {error}"))?;
        if !domains.insert(normalized) {
            return Err(format!("El feed contiene un dominio duplicado: {entry}"));
        }
    }

    if domains.is_empty() {
        return Err("El feed no contiene dominios válidos".to_string());
    }

    Ok(ThreatList {
        updated_at: envelope.updated_at,
        domains,
    })
}

fn normalize_domain(value: &str) -> Result<String, String> {
    if value.is_empty() || value.len() > 253 {
        return Err("longitud no permitida".to_string());
    }
    if value.trim() != value
        || value.chars().any(|character| {
            character.is_whitespace()
                || character.is_control()
                || matches!(character, '/' | '?' | '#' | '@' | ':' | '\\')
        })
    {
        return Err("se esperaba un hostname simple, sin URL ni espacios".to_string());
    }

    let parsed =
        Url::parse(&format!("https://{value}/")).map_err(|_| "hostname mal formado".to_string())?;
    if parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
    {
        return Err("se esperaba un hostname sin ruta, credenciales ni puerto".to_string());
    }

    let host = match parsed.host() {
        Some(Host::Domain(domain)) => {
            // A single trailing dot is a valid absolute DNS name. Multiple
            // trailing dots are malformed and must not collapse to a valid host.
            let without_root_dot = domain.strip_suffix('.').unwrap_or(domain);
            if without_root_dot.ends_with('.') {
                return Err("el hostname contiene puntos finales repetidos".to_string());
            }
            without_root_dot.to_ascii_lowercase()
        }
        Some(Host::Ipv4(_)) | Some(Host::Ipv6(_)) | None => {
            return Err("no se aceptan direcciones IP".to_string());
        }
    };

    if host.len() > 253 || !host.contains('.') {
        return Err("se requiere un nombre DNS con al menos dos etiquetas".to_string());
    }

    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err("el hostname contiene una etiqueta DNS no válida".to_string());
        }
    }

    Ok(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(list: &str, count: usize, domains: &[&str]) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "list": list,
            "count": count,
            "updated_at": "2026-12-24T00:00:00Z",
            "domains": domains,
        }))
        .expect("test feed serializes")
    }

    #[test]
    fn parses_and_normalizes_primary_feed() {
        let bytes = feed("primary", 2, &["Example.COM", "xn--bcher-kva.example"]);
        let parsed = parse_primary_feed(&bytes).expect("valid primary feed");

        assert_eq!(parsed.len(), 2);
        assert!(parsed.contains_exact_host("example.com"));
        assert!(parsed.contains_exact_host("EXAMPLE.COM"));
        assert!(parsed.contains_exact_host("example.com."));
        assert!(!parsed.contains_exact_host("sub.example.com"));
    }

    #[test]
    fn rejects_community_feed() {
        let bytes = feed("community", 1, &["example.com"]);
        assert!(parse_primary_feed(&bytes).is_err());
    }

    #[test]
    fn rejects_count_mismatch_and_duplicates() {
        assert!(parse_primary_feed(&feed("primary", 2, &["example.com"])).is_err());
        assert!(parse_primary_feed(&feed("primary", 2, &["example.com", "EXAMPLE.com"])).is_err());
    }

    #[test]
    fn rejects_urls_ips_and_malformed_domains() {
        for value in [
            "https://example.com/login",
            "example.com/path",
            "127.0.0.1",
            "localhost",
            "example..com",
            "example.com..",
            "-bad.example",
            "bad-.example",
            "example.com:443",
            "example.com?query",
            "example.com#fragment",
        ] {
            let bytes = feed("primary", 1, &[value]);
            assert!(parse_primary_feed(&bytes).is_err(), "accepted {value:?}");
        }
    }

    #[test]
    fn rejects_empty_and_oversized_input() {
        assert!(parse_primary_feed(&[]).is_err());
        let oversized = vec![b' '; MAX_FEED_BYTES + 1];
        assert!(parse_primary_feed(&oversized).is_err());
    }
}
