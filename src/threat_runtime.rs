//! In-memory, shareable runtime state for navigation threat protection.
//!
//! This layer owns no GTK objects and performs no I/O. The window starts the
//! one-shot threat service and applies its result here; tabs can then share an
//! immutable snapshot without starting duplicate workers.

use std::sync::Arc;

use crate::threat_guard::{ThreatDecision, classify_uri};
use crate::threat_service::{ThreatServiceResult, ThreatUpdateStatus};
use crate::threat_state::{CacheFreshness, CachedThreatList};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreatRuntimeStatus {
    Loading,
    ActiveFresh,
    ActiveStale,
    Unavailable { reason: String },
    UpdateFailed {
        reason: String,
        cache_freshness: CacheFreshness,
    },
}

/// A cheap-to-clone handle shared by all normal tabs in one browser window.
#[derive(Debug, Clone)]
pub struct ThreatRuntime {
    cache: Option<Arc<CachedThreatList>>,
    status: ThreatRuntimeStatus,
}

impl Default for ThreatRuntime {
    fn default() -> Self {
        Self::loading()
    }
}

impl ThreatRuntime {
    pub fn loading() -> Self {
        Self {
            cache: None,
            status: ThreatRuntimeStatus::Loading,
        }
    }

    /// Apply the one-shot service result without treating missing data as clean.
    pub fn apply_service_result(&mut self, result: ThreatServiceResult) {
        let ThreatServiceResult {
            cache,
            update,
            cache_error,
        } = result;

        let freshness = cache.as_ref().map(|cached| cached.freshness);
        self.cache = cache.map(Arc::new);

        self.status = match update {
            ThreatUpdateStatus::NotNeeded | ThreatUpdateStatus::Updated(_) => {
                match freshness {
                    Some(CacheFreshness::Fresh) => ThreatRuntimeStatus::ActiveFresh,
                    Some(CacheFreshness::Stale | CacheFreshness::ClockSkew) => {
                        ThreatRuntimeStatus::ActiveStale
                    }
                    None => ThreatRuntimeStatus::Unavailable {
                        reason: cache_error.unwrap_or_else(|| {
                            "No hay una lista verificada disponible".to_string()
                        }),
                    },
                }
            }
            ThreatUpdateStatus::Failed(reason) => match freshness {
                Some(cache_freshness) => ThreatRuntimeStatus::UpdateFailed {
                    reason,
                    cache_freshness,
                },
                None => ThreatRuntimeStatus::Unavailable {
                    reason: cache_error.unwrap_or(reason),
                },
            },
        };
    }

    pub fn status(&self) -> &ThreatRuntimeStatus {
        &self.status
    }

    pub fn cache(&self) -> Option<&CachedThreatList> {
        self.cache.as_deref()
    }

    /// None means there is no verified snapshot; it must never be rendered as
    /// a clean/no-match result by the caller.
    pub fn classify(&self, uri: &str) -> Option<ThreatDecision> {
        self.cache
            .as_ref()
            .map(|cached| classify_uri(uri, &cached.list))
    }

    pub fn has_verified_cache(&self) -> bool {
        self.cache.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::threat_service::ThreatUpdateStatus;
    use crate::threat_state::CachedThreatList;
    use crate::threat_update::UpdateReport;

    fn cached(freshness: CacheFreshness) -> CachedThreatList {
        CachedThreatList {
            list: crate::threat_list::parse_primary_feed(
                br#"{"list":"primary","count":1,"updated_at":"2026-12-24T00:00:00Z","domains":["blocked.example"]}"#,
            )
            .expect("fixture parses"),
            count: 1,
            updated_at: "2026-12-24T00:00:00Z".to_string(),
            downloaded_at_unix: 1,
            age_seconds: 1,
            freshness,
        }
    }

    fn result(
        cache: Option<CachedThreatList>,
        update: ThreatUpdateStatus,
        cache_error: Option<&str>,
    ) -> ThreatServiceResult {
        ThreatServiceResult {
            cache,
            update,
            cache_error: cache_error.map(str::to_string),
        }
    }

    #[test]
    fn starts_loading_without_claiming_sites_are_clean() {
        let runtime = ThreatRuntime::default();
        assert_eq!(*runtime.status(), ThreatRuntimeStatus::Loading);
        assert!(!runtime.has_verified_cache());
        assert_eq!(runtime.classify("https://safe.example/"), None);
    }

    #[test]
    fn fresh_verified_cache_becomes_active() {
        let mut runtime = ThreatRuntime::loading();
        runtime.apply_service_result(result(
            Some(cached(CacheFreshness::Fresh)),
            ThreatUpdateStatus::NotNeeded,
            None,
        ));

        assert_eq!(*runtime.status(), ThreatRuntimeStatus::ActiveFresh);
        assert!(matches!(
            runtime.classify("https://blocked.example/login"),
            Some(ThreatDecision::Match { .. })
        ));
    }

    #[test]
    fn stale_verified_cache_remains_available_but_is_not_fresh() {
        let mut runtime = ThreatRuntime::loading();
        runtime.apply_service_result(result(
            Some(cached(CacheFreshness::Stale)),
            ThreatUpdateStatus::NotNeeded,
            None,
        ));

        assert_eq!(*runtime.status(), ThreatRuntimeStatus::ActiveStale);
        assert!(matches!(
            runtime.classify("https://blocked.example/"),
            Some(ThreatDecision::Match { .. })
        ));
    }

    #[test]
    fn failed_update_preserves_verified_cache_and_reports_failure() {
        let mut runtime = ThreatRuntime::loading();
        runtime.apply_service_result(result(
            Some(cached(CacheFreshness::Fresh)),
            ThreatUpdateStatus::Failed("sin conexión".to_string()),
            None,
        ));

        assert_eq!(
            *runtime.status(),
            ThreatRuntimeStatus::UpdateFailed {
                reason: "sin conexión".to_string(),
                cache_freshness: CacheFreshness::Fresh,
            }
        );
        assert!(runtime.has_verified_cache());
    }

    #[test]
    fn missing_cache_is_unavailable_not_no_match() {
        let mut runtime = ThreatRuntime::loading();
        runtime.apply_service_result(result(
            None,
            ThreatUpdateStatus::Failed("falló la descarga".to_string()),
            Some("no existe caché"),
        ));

        assert_eq!(
            *runtime.status(),
            ThreatRuntimeStatus::Unavailable {
                reason: "no existe caché".to_string(),
            }
        );
        assert_eq!(runtime.classify("https://safe.example/"), None);
    }

    #[test]
    fn cloned_runtime_shares_the_same_immutable_snapshot() {
        let mut runtime = ThreatRuntime::loading();
        runtime.apply_service_result(result(
            Some(cached(CacheFreshness::Fresh)),
            ThreatUpdateStatus::NotNeeded,
            None,
        ));
        let cloned = runtime.clone();

        assert!(Arc::ptr_eq(
            runtime.cache.as_ref().expect("cache"),
            cloned.cache.as_ref().expect("shared cache")
        ));
    }

    #[test]
    fn successful_update_without_reverified_cache_is_unavailable() {
        let mut runtime = ThreatRuntime::loading();
        runtime.apply_service_result(result(
            None,
            ThreatUpdateStatus::Updated(UpdateReport {
                sha256: "a".repeat(64),
                count: 1,
                updated_at: "2026-12-24T00:00:00Z".to_string(),
                bytes: 10,
            }),
            Some("no se pudo releer el snapshot"),
        ));

        assert!(matches!(
            runtime.status(),
            ThreatRuntimeStatus::Unavailable { .. }
        ));
    }
}
