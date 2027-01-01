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

/// Dedicated WebKit content world shared by adapter installation and calls.
pub const TRANSLATION_WORLD: &str = "kalsit-translation";

/// Build the adapter payload and return a boolean only after verifying its API.
pub fn adapter_install_script() -> String {
    format!(
        "{}\n; (() => {{ const api = window.{PAGE_ADAPTER_GLOBAL}; return !!api && Object.isFrozen(api) && typeof api.begin === 'function' && typeof api.getBatch === 'function' && typeof api.apply === 'function' && typeof api.restore === 'function' && typeof api.dispose === 'function'; }})()",
        PAGE_ADAPTER_SCRIPT
    )
}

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
        if !self.ok
            || self.token.is_empty()
            || self.token.len() > 128
            || !self
                .token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
            || self.count > MAX_PAGE_NODES
            || self.bytes > MAX_PAGE_SNAPSHOT_BYTES
            || ((self.count == 0) != (self.bytes == 0))
        {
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
    pub fn validate(
        &self,
        snapshot: &PageSnapshot,
        expected_offset: usize,
    ) -> Result<(), &'static str> {
        if !self.ok
            || self.token != snapshot.token
            || self.items.len() > MAX_PAGE_BATCH_NODES
            || expected_offset > snapshot.count
            || self.next_offset < expected_offset
            || self.next_offset > snapshot.count
            || self.next_offset - expected_offset != self.items.len()
        {
            return Err("El lote de texto no corresponde al documento activo");
        }

        let mut ids = HashSet::with_capacity(self.items.len());
        let mut bytes = 0usize;
        for item in &self.items {
            if item.id as usize != expected_offset + ids.len() + 1
                || !ids.insert(item.id)
                || item.text.trim().is_empty()
                || item.text.contains('\0')
            {
                return Err("El lote contiene texto o identificadores no válidos");
            }
            bytes = bytes
                .checked_add(item.text.len())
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
    Ok(format!(
        "window.{PAGE_ADAPTER_GLOBAL}.getBatch({token}, {offset});"
    ))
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
        bytes = bytes
            .checked_add(item.text.len())
            .ok_or("Tamaño de respuesta no válido")?;
        if bytes > MAX_PAGE_BATCH_BYTES {
            return Err("La respuesta supera el límite del lote".into());
        }
    }
    let token = serde_json::to_string(token).map_err(|error| error.to_string())?;
    let values = serde_json::to_string(translations).map_err(|error| error.to_string())?;
    Ok(format!(
        "window.{PAGE_ADAPTER_GLOBAL}.apply({token}, {values});"
    ))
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
    #[test]
    fn install_script_checks_the_complete_page_adapter_api() {
        let script = adapter_install_script();
        assert!(script.contains(PAGE_ADAPTER_SCRIPT));
        assert!(script.contains("Object.isFrozen(api)"));
        assert!(script.contains("typeof api.begin === 'function'"));
        assert!(script.contains("typeof api.dispose === 'function'"));
    }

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
                PageTextItem {
                    id: 1,
                    text: "Hola".into(),
                },
                PageTextItem {
                    id: 2,
                    text: "mundo".into(),
                },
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
                PageTextItem {
                    id: 2,
                    text: "segundo".into(),
                },
                PageTextItem {
                    id: 1,
                    text: "primero".into(),
                },
            ],
            next_offset: 2,
            done: true,
        };
        assert!(batch.validate(&snapshot(), 0).is_err());
    }

    #[test]
    fn builds_json_escaped_apply_call() {
        let call = apply_call(
            "document-token-1",
            &[PageTranslation {
                id: 7,
                text: "Texto \"traducido\"".into(),
            }],
        )
        .unwrap();
        assert!(call.contains("\\\"traducido\\\""));
        assert!(call.contains("document-token-1"));
    }

    #[test]
    fn rejects_duplicate_or_oversized_page_translations() {
        let duplicate = vec![
            PageTranslation {
                id: 1,
                text: "uno".into(),
            },
            PageTranslation {
                id: 1,
                text: "dos".into(),
            },
        ];
        assert!(apply_call("token", &duplicate).is_err());
        let huge = vec![PageTranslation {
            id: 1,
            text: "x".repeat(MAX_PAGE_BATCH_BYTES + 1),
        }];
        assert!(apply_call("token", &huge).is_err());
    }
}

/// Coordinates one page's DOM batches with a future translation engine.
///
/// The caller supplies globally unique batch IDs. Only one batch per page may
/// be in flight, which keeps the DOM cursor ordered and makes stale Worker
/// responses harmless after navigation or cancellation.
#[derive(Debug, Default)]
pub struct PageTranslationCoordinator {
    generation: u64,
    snapshot: Option<PageSnapshot>,
    next_offset: usize,
    pending: Option<PendingPageBatch>,
}

#[derive(Debug)]
struct PendingPageBatch {
    batch_id: u64,
    token: String,
    next_offset: usize,
    ids: Vec<u32>,
}

impl PageTranslationCoordinator {
    /// Invalidate every outstanding result and start a new document session.
    pub fn begin_document(&mut self, snapshot: PageSnapshot) -> Result<u64, &'static str> {
        snapshot.validate()?;
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or("Se agotó el contador de documentos de traducción")?;
        self.next_offset = 0;
        self.pending = None;
        self.snapshot = Some(snapshot);
        Ok(self.generation)
    }

    /// Cancel on navigation, reload, WebProcess termination, or tab close.
    pub fn cancel_document(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.snapshot = None;
        self.next_offset = 0;
        self.pending = None;
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn is_done(&self) -> bool {
        self.snapshot
            .as_ref()
            .is_some_and(|snapshot| self.next_offset == snapshot.count)
            && self.pending.is_none()
    }

    /// Reserve the next DOM batch before sending it to the Worker.
    pub fn reserve_batch(
        &mut self,
        batch_id: u64,
        batch: &PageTextBatch,
    ) -> Result<Vec<crate::translation::TranslationBatchItem>, &'static str> {
        if batch_id == 0 || self.pending.is_some() {
            return Err("Ya existe un lote pendiente o el identificador no es válido");
        }
        let snapshot = self
            .snapshot
            .as_ref()
            .ok_or("No hay un documento activo para traducir")?;
        batch.validate(snapshot, self.next_offset)?;
        if batch.items.is_empty() {
            return Err("El lote de traducción está vacío");
        }
        let pending = PendingPageBatch {
            batch_id,
            token: batch.token.clone(),
            next_offset: batch.next_offset,
            ids: batch.items.iter().map(|item| item.id).collect(),
        };
        let items = batch
            .items
            .iter()
            .map(|item| crate::translation::TranslationBatchItem {
                id: item.id,
                text: item.text.clone(),
            })
            .collect();
        self.pending = Some(pending);
        Ok(items)
    }

    /// Accept only the exact response belonging to the outstanding batch.
    /// The returned token is the document token to pass to the page adapter.
    pub fn complete_batch(
        &mut self,
        batch_id: u64,
        translations: &[crate::translation::TranslatedBatchItem],
    ) -> Result<(String, Vec<PageTranslation>), &'static str> {
        let pending = self
            .pending
            .as_ref()
            .ok_or("No hay un lote de traducción pendiente")?;
        if pending.batch_id != batch_id || translations.len() != pending.ids.len() {
            return Err("La respuesta no corresponde al lote pendiente");
        }
        let mut ids = HashSet::with_capacity(translations.len());
        let mut bytes = 0usize;
        for (translation, expected_id) in translations.iter().zip(&pending.ids) {
            if translation.id != *expected_id
                || !ids.insert(translation.id)
                || translation.text.trim().is_empty()
                || translation.text.contains('\0')
            {
                return Err("La respuesta contiene identificadores o texto no válidos");
            }
            bytes = bytes
                .checked_add(translation.text.len())
                .ok_or("El tamaño de la respuesta no es válido")?;
            if bytes > MAX_PAGE_BATCH_BYTES {
                return Err("La respuesta supera el límite del lote");
            }
        }

        let completed = self
            .pending
            .take()
            .expect("pending batch was checked above");
        self.next_offset = completed.next_offset;
        let values = translations
            .iter()
            .map(|item| PageTranslation {
                id: item.id,
                text: item.text.clone(),
            })
            .collect();
        Ok((completed.token, values))
    }

    /// Release a failed request without advancing the DOM cursor, allowing a
    /// controlled retry of the same page batch.
    pub fn fail_batch(&mut self, batch_id: u64) -> Result<(), &'static str> {
        match self.pending.as_ref() {
            Some(pending) if pending.batch_id == batch_id => {
                self.pending = None;
                Ok(())
            }
            _ => Err("El error recibido no corresponde al lote pendiente"),
        }
    }
}

#[cfg(test)]
mod coordinator_tests {
    use super::*;
    use crate::translation::TranslatedBatchItem;

    fn test_snapshot() -> PageSnapshot {
        PageSnapshot {
            ok: true,
            token: "page-token-1".into(),
            count: 2,
            bytes: 9,
            truncated: false,
        }
    }

    fn test_batch() -> PageTextBatch {
        PageTextBatch {
            ok: true,
            token: "page-token-1".into(),
            items: vec![
                PageTextItem {
                    id: 1,
                    text: "Hello".into(),
                },
                PageTextItem {
                    id: 2,
                    text: "world".into(),
                },
            ],
            next_offset: 2,
            done: true,
        }
    }

    #[test]
    fn coordinator_accepts_only_the_reserved_ordered_batch() {
        let mut coordinator = PageTranslationCoordinator::default();
        assert_eq!(coordinator.begin_document(test_snapshot()), Ok(1));
        assert!(!coordinator.is_done());

        let request = coordinator.reserve_batch(41, &test_batch()).unwrap();
        assert_eq!(request.len(), 2);
        assert!(coordinator.reserve_batch(42, &test_batch()).is_err());

        let reordered = [
            TranslatedBatchItem {
                id: 2,
                text: "mundo".into(),
            },
            TranslatedBatchItem {
                id: 1,
                text: "hola".into(),
            },
        ];
        assert!(coordinator.complete_batch(41, &reordered).is_err());

        let translated = [
            TranslatedBatchItem {
                id: 1,
                text: "hola".into(),
            },
            TranslatedBatchItem {
                id: 2,
                text: "mundo".into(),
            },
        ];
        let (token, values) = coordinator.complete_batch(41, &translated).unwrap();
        assert_eq!(token, "page-token-1");
        assert_eq!(values.len(), 2);
        assert!(coordinator.is_done());
    }

    #[test]
    fn failed_batch_can_retry_but_navigation_invalidates_old_response() {
        let mut coordinator = PageTranslationCoordinator::default();
        coordinator.begin_document(test_snapshot()).unwrap();
        coordinator.reserve_batch(7, &test_batch()).unwrap();
        coordinator.fail_batch(7).unwrap();
        assert_eq!(
            coordinator.reserve_batch(8, &test_batch()).unwrap().len(),
            2
        );

        coordinator.cancel_document();
        assert!(
            coordinator
                .complete_batch(
                    8,
                    &[
                        TranslatedBatchItem {
                            id: 1,
                            text: "hola".into()
                        },
                        TranslatedBatchItem {
                            id: 2,
                            text: "mundo".into()
                        }
                    ]
                )
                .is_err()
        );
        assert!(coordinator.reserve_batch(9, &test_batch()).is_err());
    }
}
