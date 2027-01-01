//! One-shot policy and orchestration for the local Primary threat cache.
//!
//! Cache verification and any network refresh run on one dedicated thread.
//! This module has no GTK dependencies and does not schedule periodic work.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::threat_state::{CacheFreshness, CachedThreatList, load_cached_snapshot};
use crate::threat_update::UpdateReport;
use crate::threat_worker::refresh_versioned_snapshot;

/// Recheck the provider snapshot after six hours; the cache is marked stale
/// after 24 hours but remains usable as a last-known verified list.
pub const REFRESH_AFTER_SECONDS: u64 = 6 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreatUpdateStatus {
    NotNeeded,
    Updated(UpdateReport),
    Failed(String),
}

#[derive(Debug)]
pub struct ThreatServiceResult {
    /// Last successfully verified cache, including a stale cache on failures.
    pub cache: Option<CachedThreatList>,
    pub update: ThreatUpdateStatus,
    /// Present when the previous on-disk cache could not be loaded.
    pub cache_error: Option<String>,
}

/// Pure refresh policy, exposed for deterministic unit tests.
pub fn refresh_is_due(cache: Option<&CachedThreatList>) -> bool {
    let Some(cache) = cache else {
        return true;
    };

    match cache.freshness {
        CacheFreshness::ClockSkew | CacheFreshness::Stale => true,
        CacheFreshness::Fresh => cache.age_seconds >= REFRESH_AFTER_SECONDS,
    }
}

/// Load the cache first, then refresh only when policy requires it.
///
/// A refresh failure never discards a previously verified cache. If no valid
/// cache exists, the result reports the failure and leaves cache as None.
/// This is a one-shot operation; callers decide when to start it.
pub fn start_threat_service_async(
    snapshot_path: PathBuf,
    state_path: PathBuf,
) -> Result<Receiver<ThreatServiceResult>, String> {
    let (sender, receiver) = mpsc::channel();

    thread::Builder::new()
        .name("caldris-threat-service".to_string())
        .spawn(move || {
            let previous = load_cached_snapshot(&snapshot_path, &state_path);
            let cache_error = previous.as_ref().err().cloned();
            let cached = previous.ok();

            if !refresh_is_due(cached.as_ref()) {
                let _ = sender.send(ThreatServiceResult {
                    cache: cached,
                    update: ThreatUpdateStatus::NotNeeded,
                    cache_error: None,
                });
                return;
            }

            match refresh_versioned_snapshot(&snapshot_path, &state_path) {
                Ok(report) => {
                    let (cache, verified_cache_error) =
                        match load_cached_snapshot(&snapshot_path, &state_path) {
                            Ok(cache) => (Some(cache), None),
                            Err(error) => (None, Some(error)),
                        };
                    let update = if cache.is_some() {
                        ThreatUpdateStatus::Updated(report)
                    } else {
                        ThreatUpdateStatus::Failed(format!(
                            "La actualización terminó, pero no se pudo volver a verificar la caché instalada: {}",
                            verified_cache_error.as_deref().unwrap_or("error desconocido"),
                        ))
                    };
                    let _ = sender.send(ThreatServiceResult {
                        cache,
                        update,
                        // An old cache-load error is no longer relevant after a
                        // successful update and successful verification.
                        cache_error: verified_cache_error,
                    });
                }
                Err(error) => {
                    let _ = sender.send(ThreatServiceResult {
                        cache: cached,
                        update: ThreatUpdateStatus::Failed(error),
                        cache_error,
                    });
                }
            }
        })
        .map_err(|error| format!("No se pudo iniciar el servicio de amenazas: {error}"))?;

    Ok(receiver)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::threat_state::STALE_AFTER_SECONDS;

    fn cache(age_seconds: u64, freshness: CacheFreshness) -> CachedThreatList {
        CachedThreatList {
            list: crate::threat_list::parse_primary_feed(
                br#"{"list":"primary","count":1,"updated_at":"2026-12-24T00:00:00Z","domains":["example.invalid"]}"#
            ).expect("fixture parses"),
            count: 1,
            updated_at: "2026-12-24T00:00:00Z".to_string(),
            downloaded_at_unix: 1,
            age_seconds,
            freshness,
        }
    }

    #[test]
    fn missing_cache_requires_refresh() {
        assert!(refresh_is_due(None));
    }

    #[test]
    fn fresh_cache_under_six_hours_does_not_refresh() {
        assert!(!refresh_is_due(Some(&cache(
            REFRESH_AFTER_SECONDS - 1,
            CacheFreshness::Fresh
        ))));
    }

    #[test]
    fn fresh_cache_at_six_hours_refreshes() {
        assert!(refresh_is_due(Some(&cache(
            REFRESH_AFTER_SECONDS,
            CacheFreshness::Fresh
        ))));
    }

    #[test]
    fn stale_cache_refreshes_but_remains_available_to_caller() {
        assert!(refresh_is_due(Some(&cache(
            STALE_AFTER_SECONDS + 1,
            CacheFreshness::Stale
        ))));
    }

    #[test]
    fn clock_skew_requires_refresh() {
        assert!(refresh_is_due(Some(&cache(0, CacheFreshness::ClockSkew))));
    }
}
