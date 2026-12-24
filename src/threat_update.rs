//! Bounded HTTPS acquisition for the PhishDestroy Primary snapshot.
//!
//! This module is synchronous by design and MUST be called from a worker
//! thread, never from the GTK main thread. It never receives a URL from page
//! content or user navigation.

use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use reqwest::blocking::{Client, Response};
use reqwest::header::{ACCEPT, ACCEPT_ENCODING, CONTENT_LENGTH, RETRY_AFTER};

use crate::threat_list::parse_primary_feed;
use crate::threat_metadata::{PrimaryFeedMetadata, parse_primary_metadata};
use crate::threat_store::install_verified_snapshot;

const CATALOGUE_URL: &str = "https://api.destroy.tools/v1/feeds";
const MAX_CATALOGUE_BYTES: usize = 1024 * 1024;
const MAX_FEED_BYTES: usize = 32 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(45);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateReport {
    pub count: usize,
    pub updated_at: String,
    pub bytes: usize,
}

/// Fetch metadata and a complete Primary JSON snapshot, verify both, then
/// atomically install it. Run this function on a dedicated worker thread.
///
/// Redirects and HTTP compression are disabled so the downloaded bytes match
/// the provider's published byte count and SHA-256 exactly.
pub fn fetch_and_install_primary(destination: &Path) -> Result<UpdateReport, String> {
    let client = Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .user_agent(concat!("Caldris/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|error| format!("No se pudo preparar el cliente HTTPS: {error}"))?;

    let catalogue_response = client
        .get(CATALOGUE_URL)
        .header(ACCEPT, "application/json")
        .header(ACCEPT_ENCODING, "identity")
        .send()
        .map_err(|error| format!("No se pudo consultar el catálogo de amenazas: {error}"))?;

    let catalogue_response = require_success(catalogue_response, "catálogo")?;
    let catalogue_bytes = read_limited(catalogue_response, MAX_CATALOGUE_BYTES, "catálogo")?;
    let metadata = parse_primary_metadata(&catalogue_bytes)?;

    let feed_response = client
        .get("https://api.destroy.tools/v1/feed/primary.json")
        .header(ACCEPT, "application/json")
        .header(ACCEPT_ENCODING, "identity")
        .send()
        .map_err(|error| format!("No se pudo descargar el feed Primary: {error}"))?;

    let feed_response = require_success(feed_response, "feed Primary")?;
    if let Some(length) = feed_response.content_length() {
        if length != metadata.bytes as u64 {
            return Err("El Content-Length del feed no coincide con los metadatos".to_string());
        }
    }
    let feed_bytes = read_limited(feed_response, MAX_FEED_BYTES, "feed Primary")?;
    validate_feed_snapshot(&feed_bytes, &metadata)?;

    let parsed = install_verified_snapshot(&feed_bytes, &metadata.sha256, destination)?;
    if parsed.len() != metadata.count || parsed.updated_at != metadata.updated_at {
        return Err("El feed instalado no coincide con el catálogo verificado".to_string());
    }

    Ok(UpdateReport {
        count: parsed.len(),
        updated_at: parsed.updated_at,
        bytes: feed_bytes.len(),
    })
}

fn require_success(response: Response, resource: &str) -> Result<Response, String> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }

    if status.as_u16() == 429 {
        let retry_after = response.headers()
            .get(RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("desconocido");
        return Err(format!(
            "El proveedor limitó la solicitud de {resource} (HTTP 429). Retry-After: {retry_after}"
        ));
    }

    Err(format!("El proveedor rechazó {resource} (HTTP {status})"))
}

fn read_limited(
    response: Response,
    maximum: usize,
    resource: &str,
) -> Result<Vec<u8>, String> {
    if let Some(length) = response.headers().get(CONTENT_LENGTH) {
        let length = length.to_str()
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .ok_or_else(|| format!("Content-Length no válido para {resource}"))?;
        if length > maximum as u64 {
            return Err(format!("{resource} supera el límite de tamaño permitido"));
        }
    }

    let mut bytes = Vec::new();
    response
        .take(maximum as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("No se pudo leer {resource}: {error}"))?;
    if bytes.len() > maximum {
        return Err(format!("{resource} supera el límite de tamaño permitido"));
    }
    Ok(bytes)
}

fn validate_feed_snapshot(
    bytes: &[u8],
    metadata: &PrimaryFeedMetadata,
) -> Result<(), String> {
    if bytes.len() != metadata.bytes {
        return Err("El tamaño descargado no coincide con los metadatos del proveedor".to_string());
    }
    let parsed = parse_primary_feed(bytes)?;
    if parsed.len() != metadata.count {
        return Err("El número de dominios no coincide con los metadatos del proveedor".to_string());
    }
    if parsed.updated_at != metadata.updated_at {
        return Err("La fecha del feed no coincide con los metadatos del proveedor".to_string());
    }
    Ok(())
}

/// Remove a partially written snapshot only when the caller explicitly
/// decides to discard it; the updater itself never writes temporary files.
pub fn snapshot_exists(destination: &Path) -> bool {
    fs::symlink_metadata(destination)
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata(bytes: usize, count: usize, updated_at: &str) -> PrimaryFeedMetadata {
        PrimaryFeedMetadata {
            count,
            updated_at: updated_at.to_string(),
            bytes,
            sha256: "a".repeat(64),
        }
    }

    fn feed(updated_at: &str, domains: &[&str]) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "list": "primary",
            "count": domains.len(),
            "updated_at": updated_at,
            "domains": domains
        })).expect("feed serializes")
    }

    #[test]
    fn accepts_feed_only_when_catalogue_count_time_and_size_match() {
        let bytes = feed("2026-12-24T21:40:09Z", &["example.com", "example.org"]);
        let metadata = metadata(bytes.len(), 2, "2026-12-24T21:40:09Z");
        assert!(validate_feed_snapshot(&bytes, &metadata).is_ok());
    }

    #[test]
    fn rejects_count_timestamp_and_size_mismatches() {
        let bytes = feed("2026-12-24T21:40:09Z", &["example.com"]);
        assert!(validate_feed_snapshot(
            &bytes,
            &metadata(bytes.len(), 2, "2026-12-24T21:40:09Z")
        ).is_err());
        assert!(validate_feed_snapshot(
            &bytes,
            &metadata(bytes.len(), 1, "2026-12-24T21:40:10Z")
        ).is_err());
        assert!(validate_feed_snapshot(
            &bytes,
            &metadata(bytes.len() + 1, 1, "2026-12-24T21:40:09Z")
        ).is_err());
    }

    #[test]
    fn snapshot_check_does_not_follow_symlinks() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let root = std::env::temp_dir().join(format!("caldris-updater-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir(&root).expect("directory created");
            let target = root.join("target");
            let link = root.join("link");
            fs::write(&target, b"data").expect("target written");
            symlink(&target, &link).expect("symlink created");
            assert!(!snapshot_exists(&link));
            assert!(snapshot_exists(&target));
            fs::remove_dir_all(root).expect("directory removed");
        }
    }
}
