//! Background-thread entry points for threat cache I/O.
//!
//! These functions never touch GTK objects. Their receivers can be polled by
//! the GTK main loop; blocking network and filesystem work stays off that loop.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::threat_state::{CachedThreatList, load_cached_snapshot, record_successful_update};
use crate::threat_update::{UpdateReport, fetch_and_install_primary};

#[derive(Debug)]
pub enum CacheWorkerResult {
    Loaded(CachedThreatList),
    Unavailable(String),
}

#[derive(Debug)]
pub enum RefreshWorkerResult {
    Updated(UpdateReport),
    Failed(String),
}

/// Verify and load the persisted snapshot on a dedicated thread.
pub fn load_cache_async(
    snapshot_path: PathBuf,
    state_path: PathBuf,
) -> Result<Receiver<CacheWorkerResult>, String> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("caldris-threat-cache".to_string())
        .spawn(move || {
            let result = load_cached_snapshot(&snapshot_path, &state_path)
                .map(CacheWorkerResult::Loaded)
                .unwrap_or_else(CacheWorkerResult::Unavailable);
            let _ = sender.send(result);
        })
        .map_err(|error| format!("No se pudo iniciar el trabajador de caché: {error}"))?;
    Ok(receiver)
}

/// Download, verify, install and persist a new Primary snapshot on a worker.
///
/// The destination directory and its state sidecar must be the same private,
/// application-owned directory. This function is intentionally not called by
/// GTK callbacks until the UI has a non-blocking result-polling integration.
pub fn refresh_async(
    snapshot_path: PathBuf,
    state_path: PathBuf,
) -> Result<Receiver<RefreshWorkerResult>, String> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("caldris-threat-update".to_string())
        .spawn(move || {
            let result = fetch_and_install_primary(&snapshot_path)
                .and_then(|report| {
                    record_successful_update(&snapshot_path, &state_path, &report)?;
                    Ok(report)
                })
                .map(RefreshWorkerResult::Updated)
                .unwrap_or_else(RefreshWorkerResult::Failed);
            let _ = sender.send(result);
        })
        .map_err(|error| format!("No se pudo iniciar el trabajador de actualización: {error}"))?;
    Ok(receiver)
}
