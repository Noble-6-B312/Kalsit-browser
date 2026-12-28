//! Gecko Remote Settings collection canonicalization.
//!
//! Input must be a complete, already-merged collection snapshot. This mirrors
//! Gecko's current canonicalStringify algorithm: stable sort by id, then remove
//! every deleted record and every record whose next sorted record has the same
//! strictly-equal id. Consequently, the last record in a duplicate-id run wins
//! unless that last record is a tombstone.
//!
//! CanonicalJSON recursively sorts object keys and escapes non-ASCII Unicode
//! code points as lowercase \u escapes. Keep this behavior aligned with
//! toolkit/modules/CanonicalJSON.sys.mjs in Firefox.

use serde_json::Value;

const MAX_RECORDS: usize = 100_000;
const MAX_CANONICAL_BYTES: usize = 16 * 1024 * 1024;

/// Build Gecko's signed JSON payload (without Content-Signature NUL prefix).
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

    let mut sorted = Vec::with_capacity(records.len());
    for record in records {
        let object = record
            .as_object()
            .ok_or_else(|| "Cada registro Remote Settings debe ser un objeto JSON".to_string())?;
        let id = object
            .get("id")
            .filter(|id| matches!(id, Value::String(_) | Value::Number(_)))
            .ok_or_else(|| "Cada registro Remote Settings debe tener un id string o numérico".to_string())?;
        sorted.push((id.clone(), record));
    }

    // Rust's slice::sort_by is stable, matching modern JavaScript Array.sort.
    sorted.sort_by(|a, b| compare_js_ids(&a.0, &b.0));

    let mut active = Vec::with_capacity(sorted.len());
    for index in 0..sorted.len() {
        let (id, record) = &sorted[index];
        let deleted = record
            .get("deleted")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let superseded = sorted
            .get(index + 1)
            .is_some_and(|(next_id, _)| js_strict_equal(id, next_id));
        if !deleted && !superseded {
            active.push((*record).clone());
        }
    }

    let payload = serde_json::json!({
        "collection": format!("{bucket}/{collection}"),
        "last_modified": last_modified.to_string(),
        "data": active,
    });
    let mut output = String::new();
    write_canonical_value(&payload, &mut output)?;
    if output.is_empty() || output.len() > MAX_CANONICAL_BYTES {
        return Err("El JSON canónico está vacío o supera el límite permitido".into());
    }
    Ok(output.into_bytes())
}

fn compare_js_ids(left: &Value, right: &Value) -> std::cmp::Ordering {
    match (left, right) {
        (Value::String(a), Value::String(b)) => a.encode_utf16().cmp(b.encode_utf16()),
        _ => {
            let a = js_number(left);
            let b = js_number(right);
            match (a, b) {
                (Some(a), Some(b)) if a.is_nan() || b.is_nan() => std::cmp::Ordering::Equal,
                (Some(a), Some(b)) => a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal),
                _ => std::cmp::Ordering::Equal,
            }
        }
    }
}

fn js_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(string) => {
            // ECMAScript Number() trims the full ECMAScript whitespace set,
            // treats an empty string as +0, and accepts unsigned radix
            // prefixes. Rust's FromStr accepts a few non-JavaScript spellings
            // (notably "inf"), so reject those rather than misordering IDs.
            let trimmed = string.trim_matches(is_ecmascript_whitespace);
            if trimmed.is_empty() {
                return Some(0.0);
            }
            match trimmed {
                "Infinity" | "+Infinity" => return Some(f64::INFINITY),
                "-Infinity" => return Some(f64::NEG_INFINITY),
                _ => {}
            }
            if let Some((radix, digits)) = trimmed
                .strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")).map(|s| (16, s))
                .or_else(|| trimmed.strip_prefix("0b").or_else(|| trimmed.strip_prefix("0B")).map(|s| (2, s)))
                .or_else(|| trimmed.strip_prefix("0o").or_else(|| trimmed.strip_prefix("0O")).map(|s| (8, s)))
            {
                if digits.is_empty() {
                    return Some(f64::NAN);
                }
                let mut number = 0.0;
                for character in digits.chars() {
                    let digit = character.to_digit(radix)?;
                    number = number * radix as f64 + digit as f64;
                }
                return Some(number);
            }
            match trimmed.parse::<f64>() {
                Ok(number) if number.is_infinite() => Some(f64::NAN),
                Ok(number) => Some(number),
                Err(_) => Some(f64::NAN),
            }
        }
        _ => None,
    }
}

fn is_ecmascript_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}' | '\u{000A}' | '\u{000B}' | '\u{000C}' | '\u{000D}'
            | '\u{0020}' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}'
            | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn js_strict_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Number(a), Value::Number(b)) => a == b,
        _ => false,
    }
}

fn write_canonical_value(value: &Value, output: &mut String) -> Result<(), String> {
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
        Value::Number(value) => {
            let number = value.as_f64().ok_or_else(|| {
                "Número JSON fuera del rango IEEE-754 de JavaScript".to_string()
            })?;
            if number == 0.0 {
                output.push_str(if number.is_sign_negative() { "-0" } else { "0" });
            } else if number.is_finite() {
                let mut buffer = ryu_js::Buffer::new();
                output.push_str(buffer.format(number));
            } else {
                // JSON.stringify converts non-finite Number values to null.
                output.push_str("null");
            }
        },
        Value::String(value) => write_canonical_string(value, output),
        Value::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index != 0 { output.push(','); }
                write_canonical_value(value, output)?;
            }
            output.push(']');
        }
        Value::Object(values) => {
            output.push('{');
            let mut keys: Vec<_> = values.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            for (index, key) in keys.iter().enumerate() {
                if index != 0 { output.push(','); }
                write_canonical_string(key, output);
                output.push(':');
                write_canonical_value(&values[*key], output)?;
            }
            output.push('}');
        }
    }
    Ok(())
}

fn write_canonical_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0C}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(output, "\\u{:04x}", character as u32);
            }
            character if character as u32 > 0x7E => {
                use std::fmt::Write;
                let mut units = [0u16; 2];
                for unit in character.encode_utf16(&mut units).iter() {
                    let _ = write!(output, "\\u{:04x}", unit);
                }
            }
            character => output.push(character),
        }
    }
    output.push('"');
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
        let bytes = canonicalize_gecko_collection("main", "translations-models-v2", 42, &records).unwrap();
        assert_eq!(
            std::str::from_utf8(&bytes).unwrap(),
            r#"{"collection":"main/translations-models-v2","data":[{"id":"a","value":1},{"id":"b","value":2}],"last_modified":"42"}"#
        );
    }

    #[test]
    fn keeps_last_duplicate_id_like_gecko() {
        let records = [
            json!({"id":"same","value":"old"}),
            json!({"id":"same","value":"new"}),
        ];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(!text.contains("old"));
        assert!(text.contains("new"));
    }

    #[test]
    fn removes_duplicate_run_when_last_record_is_tombstone() {
        let records = [
            json!({"id":"same","value":"old"}),
            json!({"id":"same","deleted":true}),
        ];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        assert_eq!(
            std::str::from_utf8(&bytes).unwrap(),
            r#"{"collection":"main/models","data":[],"last_modified":"1"}"#
        );
    }

    #[test]
    fn matches_javascript_numeric_coercion_for_mixed_id_sorting() {
        let records = [
            json!({"id":"0x10","value":"hex"}),
            json!({"id":15,"value":"fifteen"}),
            json!({"id":"  ","value":"empty"}),
            json!({"id":"not-a-number","value":"nan"}),
        ];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        let empty = text.find(r#""value":"empty""#).unwrap();
        let fifteen = text.find(r#""value":"fifteen""#).unwrap();
        let hex = text.find(r#""value":"hex""#).unwrap();
        assert!(empty < fifteen && fifteen < hex);
        assert!(text.contains(r#""value":"nan""#));
    }

    #[test]
    fn preserves_distinct_numeric_and_string_ids() {
        let records = [
            json!({"id":1,"value":"number"}),
            json!({"id":"1","value":"string"}),
        ];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.contains(r#""id":1"#));
        assert!(text.contains(r#""id":"1""#));
    }

    #[test]
    fn escapes_unicode_recursively_as_lowercase_codepoints() {
        let records = [json!({"id":"a","title":"Español 😀"})];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.contains(r#"Espa\u00f1ol \ud83d\ude00"#));
    }

    #[test]
    fn serializes_numbers_using_ecmascript_number_to_string() {
        let records = [
            json!({"id":"a","integer_like_float":1.0,"large":9007199254740993u64,"tiny":1e-7,"huge":1e21}),
        ];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.contains(r#""integer_like_float":1"#));
        assert!(text.contains(r#""large":9007199254740992"#));
        assert!(text.contains(r#""tiny":1e-7"#));
        assert!(text.contains(r#""huge":1e+21"#));
    }

    #[test]
    fn sorts_nested_object_keys() {
        let records = [json!({"id":"a","z":{"b":1,"a":2}})];
        let bytes = canonicalize_gecko_collection("main", "models", 1, &records).unwrap();
        assert!(std::str::from_utf8(&bytes).unwrap().contains(r#""z":{"a":2,"b":1}"#));
    }

    #[test]
    fn rejects_invalid_collection_identity() {
        assert!(canonicalize_gecko_collection("main/other", "models", 1, &[]).is_err());
        assert!(canonicalize_gecko_collection("main", "../models", 1, &[]).is_err());
    }
}
