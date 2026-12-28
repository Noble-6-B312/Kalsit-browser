//! Routes shared translation Worker responses to the owning browser tab.
use std::collections::HashMap;

use crate::translation::WorkerEvent;

pub const MAX_ROUTED_TRANSLATION_BATCHES: usize = 16;

#[derive(Debug, Clone, PartialEq)]
pub struct RoutedWorkerEvent {
    pub tab_id: u32,
    pub generation: u64,
    pub event: WorkerEvent,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DispatchEvent {
    Global(WorkerEvent),
    Tab(RoutedWorkerEvent),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BatchOwner {
    tab_id: u32,
    generation: u64,
}

/// Allocates process-wide batch IDs and remembers which tab/document owns each
/// in-flight request. The Worker remains shared; page state remains per-tab.
#[derive(Debug, Default)]
pub struct TranslationEventRouter {
    next_batch_id: u64,
    pending: HashMap<u64, BatchOwner>,
}

impl TranslationEventRouter {
    pub fn reserve(&mut self, tab_id: u32, generation: u64) -> Result<u64, &'static str> {
        if tab_id == 0 || generation == 0 {
            return Err("La pestaña o generación de traducción no es válida");
        }
        if self.pending.len() >= MAX_ROUTED_TRANSLATION_BATCHES {
            return Err("Se alcanzó el límite global de lotes de traducción");
        }
        self.next_batch_id = self.next_batch_id.checked_add(1)
            .ok_or("Se agotaron los identificadores de lotes de traducción")?;
        let id = self.next_batch_id;
        self.pending.insert(id, BatchOwner { tab_id, generation });
        Ok(id)
    }

    /// Remove all outstanding work belonging to a tab, including older
    /// document generations. Late Worker replies will then be discarded.
    pub fn cancel_tab(&mut self, tab_id: u32) {
        self.pending.retain(|_, owner| owner.tab_id != tab_id);
    }

    /// Cancel only work for a specific document generation.
    pub fn cancel_generation(&mut self, tab_id: u32, generation: u64) {
        self.pending.retain(|_, owner| {
            owner.tab_id != tab_id || owner.generation != generation
        });
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn route(&mut self, event: WorkerEvent) -> Option<DispatchEvent> {
        let batch_id = match &event {
            WorkerEvent::TranslationBatchResponse { batch_id, .. }
            | WorkerEvent::TranslationBatchError { batch_id, .. } => *batch_id,
            _ => return Some(DispatchEvent::Global(event)),
        };
        let owner = self.pending.remove(&batch_id)?;
        Some(DispatchEvent::Tab(RoutedWorkerEvent {
            tab_id: owner.tab_id,
            generation: owner.generation,
            event,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translation::{TranslatedBatchItem, WorkerError};

    #[test]
    fn routes_shared_worker_batches_to_the_correct_tab_and_generation() {
        let mut router = TranslationEventRouter::default();
        let first = router.reserve(4, 2).unwrap();
        let second = router.reserve(9, 7).unwrap();
        assert_ne!(first, second);

        let event = WorkerEvent::TranslationBatchResponse {
            batch_id: second,
            translations: vec![TranslatedBatchItem { id: 1, text: "Hello".into() }],
            inference_milliseconds: Some(3.0),
        };
        assert_eq!(router.route(event.clone()), Some(DispatchEvent::Tab(RoutedWorkerEvent {
            tab_id: 9,
            generation: 7,
            event,
        })));
        assert_eq!(router.pending_count(), 1);
    }

    #[test]
    fn cancellation_discards_late_responses_without_affecting_other_tabs() {
        let mut router = TranslationEventRouter::default();
        let stale = router.reserve(4, 2).unwrap();
        let current = router.reserve(4, 3).unwrap();
        let other_tab = router.reserve(9, 1).unwrap();

        router.cancel_generation(4, 2);
        let stale_event = WorkerEvent::TranslationBatchError {
            batch_id: stale,
            error: WorkerError { message: "cancelled".into() },
        };
        assert_eq!(router.route(stale_event), None);
        assert!(router.route(WorkerEvent::TranslationBatchError {
            batch_id: current,
            error: WorkerError { message: "failed".into() },
        }).is_some());
        assert!(router.route(WorkerEvent::TranslationBatchError {
            batch_id: other_tab,
            error: WorkerError { message: "failed".into() },
        }).is_some());
    }

    #[test]
    fn enforces_global_pending_limit_and_rejects_unknown_batch_ids() {
        let mut router = TranslationEventRouter::default();
        for _ in 0..MAX_ROUTED_TRANSLATION_BATCHES {
            router.reserve(1, 1).unwrap();
        }
        assert!(router.reserve(1, 1).is_err());
        assert_eq!(router.route(WorkerEvent::TranslationBatchError {
            batch_id: u64::MAX,
            error: WorkerError { message: "unknown".into() },
        }), None);
    }
}
