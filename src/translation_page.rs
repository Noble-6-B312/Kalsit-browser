//! Safe, bounded page-content adapter for the translation pipeline.
//!
//! The script is intended for injection into an individual page WebView when
//! translation is requested. It has no native bridge and exposes only a narrow,
//! document-local API. Native code validates every value returned by the page.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// JavaScript adapter to install into a page only when translation is requested.
pub const PAGE_ADAPTER_SCRIPT: &str = include_str!("../assets/translation/page-adapter.js");

/// Name of the page-local API installed by the adapter.
pub const PAGE_ADAPTER_GLOBAL: &str = "__kalsitPageTranslationV1";

pub const MAX_PAGE_NODES: usize = 5_000;
pub const MAX_PAGE_SNAPSHOT_BYTES: usize = 512 * 1024;
pub const MAX_PAGE_BATCH_NODES: usize = 100;
pub const MAX_PAGE_BATCH_BYTES: usize = 48 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSnapshot {
    pub ok: bool,
    pub token: String,
    pub count: usize,
    pub bytes: usize,
    pub truncated: bool,
}

impl PageSnapshot {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.ok || self.token.is_empty() || self.token.len() > 128
            || !self.token.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
            || self.count > MAX_PAGE_NODES || self.bytes > MAX_PAGE_SNAPSHOT_BYTES
            || ((self.count == 0) != (self.bytes == 0)) {
            return Err("El documento devolvió una sesión de traducción no válida");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageTextItem {
    pub id: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextBatch {
    pub ok: bool,
    pub token: String,
    pub items: Vec<PageTextItem>,
    pub next_offset: usize,
    pub done: bool,
}

impl PageTextBatch {
    pub fn validate(&self, snapshot: &PageSnapshot, expected_offset: usize) -> Result<(), &'static str> {
        if !self.ok || self.token != snapshot.token || self.items.len() > MAX_PAGE_BATCH_NODES
            || expected_offset > snapshot.count || self.next_offset < expected_offset
            || self.next_offset > snapshot.count
            || self.next_offset - expected_offset != self.items.len() {
            return Err("El lote de texto no corresponde al documento activo");
        }

        let mut ids = HashSet::with_capacity(self.items.len());
        let mut bytes = 0usize;
        for item in &self.items {
            if item.id as usize != expected_offset + ids.len() + 1
                || !ids.insert(item.id) || item.text.trim().is_empty()
                || item.text.contains('\0') {
                return Err("El lote contiene texto o identificadores no válidos");
            }
            bytes = bytes.checked_add(item.text.len())
                .ok_or("El tamaño del lote no es válido")?;
            if bytes > MAX_PAGE_BATCH_BYTES {
                return Err("El lote supera el límite de memoria permitido");
            }
        }
        if self.done != (self.next_offset == snapshot.count) {
            return Err("El cursor del lote no coincide con el estado del documento");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PageTranslation {
    pub id: u32,
    pub text: String,
}

pub fn begin_call() -> String {
    format!("window.{PAGE_ADAPTER_GLOBAL}.begin();")
}

pub fn get_batch_call(token: &str, offset: usize) -> Result<String, String> {
    if token.is_empty() || token.len() > 128 || offset > MAX_PAGE_NODES {
        return Err("El cursor de traducción no es válido".into());
    }
    let token = serde_json::to_string(token).map_err(|error| error.to_string())?;
    Ok(format!("window.{PAGE_ADAPTER_GLOBAL}.getBatch({token}, {offset});"))
}

/// Build a JSON-safe call into the page-local adapter. The page never receives
/// the privileged native message channel; only bounded text and numeric IDs.
pub fn apply_call(token: &str, translations: &[PageTranslation]) -> Result<String, String> {
    if token.is_empty() || token.len() > 128 || translations.len() > MAX_PAGE_BATCH_NODES {
        return Err("La respuesta de traducción no es válida".into());
    }
    let mut bytes = 0usize;
    let mut ids = HashSet::with_capacity(translations.len());
    for item in translations {
        if item.id == 0 || !ids.insert(item.id) || item.text.contains('\0') {
            return Err("La respuesta contiene datos no válidos".into());
        }
        bytes = bytes.checked_add(item.text.len()).ok_or("Tamaño de respuesta no válido")?;
        if bytes > MAX_PAGE_BATCH_BYTES {
            return Err("La respuesta supera el límite del lote".into());
        }
    }
    let token = serde_json::to_string(token).map_err(|error| error.to_string())?;
    let values = serde_json::to_string(translations).map_err(|error| error.to_string())?;
    Ok(format!("window.{PAGE_ADAPTER_GLOBAL}.apply({token}, {values});"))
}

pub fn restore_call(token: &str) -> Result<String, String> {
    if token.is_empty() || token.len() > 128 {
        return Err("La sesión de traducción no es válida".into());
    }
    let token = serde_json::to_string(token).map_err(|error| error.to_string())?;
    Ok(format!("window.{PAGE_ADAPTER_GLOBAL}.restore({token});"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> PageSnapshot {
        PageSnapshot {
            ok: true,
            token: "document-token-1".into(),
            count: 2,
            bytes: 10,
            truncated: false,
        }
    }

    #[test]
    fn validates_page_snapshot_bounds_and_token() {
        assert!(snapshot().validate().is_ok());
        let mut bad = snapshot();
        bad.token = "token;window.alert(1)".into();
        assert!(bad.validate().is_err());
        let mut oversized = snapshot();
        oversized.bytes = MAX_PAGE_SNAPSHOT_BYTES + 1;
        assert!(oversized.validate().is_err());
    }

    #[test]
    fn validates_batch_cursor_token_and_total_bytes() {
        let batch = PageTextBatch {
            ok: true,
            token: "document-token-1".into(),
            items: vec![
                PageTextItem { id: 1, text: "Hola".into() },
                PageTextItem { id: 2, text: "mundo".into() },
            ],
            next_offset: 2,
            done: true,
        };
        assert!(batch.validate(&snapshot(), 0).is_ok());
        assert!(batch.validate(&snapshot(), 1).is_err());
        let mut stale = batch.clone();
        stale.token = "old-document".into();
        assert!(stale.validate(&snapshot(), 0).is_err());
    }

    #[test]
    fn rejects_reordered_or_nonsequential_node_ids() {
        let batch = PageTextBatch {
            ok: true,
            token: "document-token-1".into(),
            items: vec![
                PageTextItem { id: 2, text: "segundo".into() },
                PageTextItem { id: 1, text: "primero".into() },
            ],
            next_offset: 2,
            done: true,
        };
        assert!(batch.validate(&snapshot(), 0).is_err());
    }

    #[test]
    fn builds_json_escaped_apply_call() {
        let call = apply_call("document-token-1", &[PageTranslation {
            id: 7,
            text: "Texto \"traducido\"".into(),
        }]).unwrap();
        assert!(call.contains("\\\"traducido\\\""));
        assert!(call.contains("document-token-1"));
    }

    #[test]
    fn rejects_duplicate_or_oversized_page_translations() {
        let duplicate = vec![
            PageTranslation { id: 1, text: "uno".into() },
            PageTranslation { id: 1, text: "dos".into() },
        ];
        assert!(apply_call("token", &duplicate).is_err());
        let huge = vec![PageTranslation { id: 1, text: "x".repeat(MAX_PAGE_BATCH_BYTES + 1) }];
        assert!(apply_call("token", &huge).is_err());
    }
}
