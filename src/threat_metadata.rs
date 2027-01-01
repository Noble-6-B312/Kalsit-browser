//! Strict parser for the PhishDestroy feed catalogue.
//!
//! Only the documented Primary JSON feed is accepted. The URL is pinned to
//! the provider's HTTPS origin and exact path; metadata never supplies an
//! arbitrary destination for the future HTTP client.

use serde::Deserialize;
use url::Url;

const MAX_METADATA_BYTES: usize = 1024 * 1024;
const MAX_FEED_BYTES: usize = 32 * 1024 * 1024;
const MAX_FEED_ENTRIES: usize = 1_000_000;
const PRIMARY_JSON_URL: &str = "https://api.destroy.tools/v1/feed/primary.json";

#[derive(Debug, Deserialize)]
struct Catalogue {
    lists: Lists,
}

#[derive(Debug, Deserialize)]
struct Lists {
    primary: ListMetadata,
}

#[derive(Debug, Deserialize)]
struct ListMetadata {
    count: usize,
    updated_at: String,
    files: Files,
}

#[derive(Debug, Deserialize)]
struct Files {
    json: FileMetadata,
}

#[derive(Debug, Deserialize)]
struct FileMetadata {
    url: String,
    bytes: usize,
    sha256: String,
}

/// Metadata needed to request and verify one Primary JSON snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimaryFeedMetadata {
    pub count: usize,
    pub updated_at: String,
    pub bytes: usize,
    pub sha256: String,
}

pub fn parse_primary_metadata(bytes: &[u8]) -> Result<PrimaryFeedMetadata, String> {
    if bytes.is_empty() || bytes.len() > MAX_METADATA_BYTES {
        return Err("El catálogo está vacío o supera el límite de tamaño".to_string());
    }

    let catalogue: Catalogue = serde_json::from_slice(bytes)
        .map_err(|error| format!("El catálogo JSON no es válido: {error}"))?;
    let primary = catalogue.lists.primary;
    let file = primary.files.json;

    let url =
        Url::parse(&file.url).map_err(|_| "La URL del feed Primary no es válida".to_string())?;
    if url.as_str() != PRIMARY_JSON_URL {
        return Err("La URL del feed no coincide con el endpoint Primary autorizado".to_string());
    }

    if primary.count == 0 || primary.count > MAX_FEED_ENTRIES {
        return Err("El número de entradas anunciado está fuera de los límites".to_string());
    }
    if file.bytes == 0 || file.bytes > MAX_FEED_BYTES {
        return Err("El tamaño anunciado para el feed está fuera de los límites".to_string());
    }
    if primary.updated_at.len() > 64
        || !primary.updated_at.contains('T')
        || !primary.updated_at.ends_with('Z')
    {
        return Err("La fecha de actualización no tiene el formato UTC esperado".to_string());
    }
    if file.sha256.len() != 64 || !file.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("El SHA-256 anunciado no contiene 64 dígitos hexadecimales".to_string());
    }

    Ok(PrimaryFeedMetadata {
        count: primary.count,
        updated_at: primary.updated_at,
        bytes: file.bytes,
        sha256: file.sha256.to_ascii_lowercase(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue(url: &str, bytes: usize, sha256: &str, count: usize) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "updated_at": "2026-12-24T21:40:13Z",
            "lists": {
                "primary": {
                    "count": count,
                    "updated_at": "2026-12-24T21:40:09Z",
                    "files": {
                        "json": {
                            "url": url,
                            "bytes": bytes,
                            "sha256": sha256
                        }
                    }
                }
            }
        }))
        .expect("catalogue serializes")
    }

    #[test]
    fn accepts_only_primary_json_metadata() {
        let bytes = catalogue(PRIMARY_JSON_URL, 5_600_000, &"A".repeat(64), 247_000);
        let metadata = parse_primary_metadata(&bytes).expect("valid metadata");
        assert_eq!(metadata.count, 247_000);
        assert_eq!(metadata.bytes, 5_600_000);
        assert_eq!(metadata.sha256, "a".repeat(64));
    }

    #[test]
    fn rejects_arbitrary_or_downgraded_feed_urls() {
        for url in [
            "http://api.destroy.tools/v1/feed/primary.json",
            "https://evil.example/v1/feed/primary.json",
            "https://api.destroy.tools/v1/feed/community.json",
            "https://api.destroy.tools.evil.example/v1/feed/primary.json",
        ] {
            let bytes = catalogue(url, 100, &"a".repeat(64), 1);
            assert!(parse_primary_metadata(&bytes).is_err(), "accepted {url}");
        }
    }

    #[test]
    fn rejects_unreasonable_size_count_and_checksum() {
        assert!(
            parse_primary_metadata(&catalogue(
                PRIMARY_JSON_URL,
                MAX_FEED_BYTES + 1,
                &"a".repeat(64),
                1
            ))
            .is_err()
        );
        assert!(
            parse_primary_metadata(&catalogue(
                PRIMARY_JSON_URL,
                100,
                &"a".repeat(64),
                MAX_FEED_ENTRIES + 1
            ))
            .is_err()
        );
        assert!(
            parse_primary_metadata(&catalogue(PRIMARY_JSON_URL, 100, "not-a-hash", 1)).is_err()
        );
    }

    #[test]
    fn rejects_zero_entries_and_zero_bytes() {
        assert!(
            parse_primary_metadata(&catalogue(PRIMARY_JSON_URL, 100, &"a".repeat(64), 0)).is_err()
        );
        assert!(
            parse_primary_metadata(&catalogue(PRIMARY_JSON_URL, 0, &"a".repeat(64), 1)).is_err()
        );
    }
}
