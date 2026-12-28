//! Gecko Remote Settings collection canonicalization.
//!
//! This module accepts a complete, already-merged collection snapshot.
//! Incremental changesets must be applied to a local snapshot before calling
//! this function. Tombstones are removed here; duplicate live IDs are rejected
//! rather than resolved ambiguously.
//!
//! The serialized object has Gecko's current shape:
//! {"collection":"<bucket>/<collection>","last_modified":"<timestamp>","data":[...]}
//! serde_json::Map is lexicographically ordered unless preserve_order is enabled.

use serde_json::{Map, Value};

const MAX_RECORDS: usize = 100_000;
const MAX_CANONICAL_BYTES: usize = 16 * 1024 * 1024;

/// Build the JSON payload used by Gecko's content-signature protocol.
/// The returned bytes do not include the Content-Signature NUL prefix;
/// the signature verifier adds it.
pub fn canonicalize_gecko_collection(
    bucket: &str,
    collection: &str,
    last_modified: u64,
    records: &[Value],
) -> Result<Vec<u8>, String> {
    validate_segment("bucket", bucket)?;
    validate_segment("collection", collection)?;
    if records.len() > MAX_RECORDS {
        return Err("La colección supera el límite de registros".into());
    }

    let mut active = Vec::with_capacity(records.len());
    let mut seen_ids = std::collections::HashSet::with_capacity(records.len());

    for record in records {
        let object = record
            .as_object()
            .ok_or_else(|| "Cada registro Remote Settings debe ser un objeto JSON".to_string())?;
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| "Cada registro Remote Settings debe tener un id no vacío".to_string())?;

        if object.get("deleted").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        if !seen_ids.insert(id.to_owned()) {
            return Err(format!("ID duplicado en la instantánea Remote Settings: {id}"));
        }
        active.push((id, record));
    }

    active.sort_unstable_by(|a, b| a.0.cmp(b.0));

    // Keep serde_json's default sorted-map behavior; do not enable preserve_order.
    let mut payload = Map::new();
    payload.insert(
        "collection".into(),
        Value::String(format!("{bucket}/{collection}")),
    );
    payload.insert(
        "last_modified".into(),
        Value::String(last_modified.to_string()),
    );
    payload.insert(
        "data".into(),
        Value::Array(active.into_iter().map(|(_, value)| value.clone()).collect()),
    );

    let bytes = serde_json::to_vec(&Value::Object(payload))
        .map_err(|e| format!("No se pudo serializar la colección canónica: {e}"))?;
    if bytes.is_empty() || bytes.len() > MAX_CANONICAL_BYTES {
        return Err("El JSON canónico está vacío o supera el límite permitido".into());
    }
    Ok(bytes)
}

fn validate_segment(name: &str, value: &str) -> Result<(), String> {
    if value.is_empty()
        || value.len() > 128
        || value.contains('/')
        || value.bytes().any(|byte| byte.is_ascii_control())
    {
        return Err(format!("Segmento Remote Settings {name} inválido"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn matches_gecko_payload_shape_and_string_timestamp() {
        let records = [json!({"id":"b","value":2}), json!({"id":"a","value":1})];
        let bytes = canonicalize_gecko_collection("main", "translations-models-v2", 42, &records)
            .unwrap();
        assert_eq!(
            std::str::from_utf8(&bytes).unwrap(),
            r#"{"collection":"main/translations-models-v2","data":[{"id":"a","value":1},{"id":"b","value":2}],"last_modified":"42"}"#
        );
    }

    #[test]
    fn removes_tombstones_before_sorting_and_signing() {
        let records = [
            json!({"id":"gone","deleted":true}),
            json!({"id":"keep","value":"model"}),
        ];
        let bytes = canonicalize_gecko_collection("main", "translations-wasm-v2", 7, &records)
            .unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(!text.contains("gone"));
        assert!(text.contains("keep"));
    }

    #[test]
    fn rejects_duplicate_live_ids_instead_of_signing_ambiguous_data() {
        let records = [json!({"id":"same","value":1}), json!({"id":"same","value":2})];
        let error = canonicalize_gecko_collection("main", "models", 1, &records).unwrap_err();
        assert!(error.contains("duplicado"));
    }

    #[test]
    fn ignores_duplicate_id_tombstone_when_live_snapshot_is_unique() {
        let records = [
            json!({"id":"same","deleted":true}),
            json!({"id":"same","value":2}),
        ];
        assert!(canonicalize_gecko_collection("main", "models", 1, &records).is_ok());
    }

    #[test]
    fn rejects_invalid_collection_identity() {
        assert!(canonicalize_gecko_collection("main/other", "models", 1, &[]).is_err());
        assert!(canonicalize_gecko_collection("main", "../models", 1, &[]).is_err());
    }
}
