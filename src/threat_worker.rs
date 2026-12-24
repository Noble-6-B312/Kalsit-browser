//! Background-thread entry points for threat cache I/O.
//!
//! These functions never touch GTK objects. Their receivers can be polled by
//! the GTK main loop; blocking network and filesystem work stays off that loop.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::io::Read;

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


struct RefreshLock(PathBuf);

impl RefreshLock {
    fn acquire(parent: &Path) -> Result<Self, String> {
        let path = parent.join("primary-update.lock");
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    "Ya hay una actualización del feed en curso".to_string()
                } else {
                    format!("No se pudo reservar la actualización del feed: {error}")
                }
            })?;
        Ok(Self(path))
    }
}

impl Drop for RefreshLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Install immutable, content-addressed snapshots, then atomically switch the
/// sidecar pointer. A crash before the sidecar replacement leaves the previous
/// cache usable; at worst it leaves an unreferenced snapshot file.
fn refresh_versioned_snapshot(
    snapshot_path: &Path,
    state_path: &Path,
) -> Result<UpdateReport, String> {
    if snapshot_path.parent() != state_path.parent() {
        return Err("El snapshot y el estado deben estar en el mismo directorio".to_string());
    }
    let parent = snapshot_path.parent()
        .ok_or_else(|| "La ruta del snapshot no tiene directorio padre".to_string())?;
    let _lock = RefreshLock::acquire(parent)?;
    let staging_path = parent.join("primary-update.pending.json");
    let report = fetch_and_install_primary(&staging_path)?;
    let final_path = parent.join(format!("primary-{}.json", report.sha256));

    match fs::symlink_metadata(&final_path) {
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err("El destino versionado existe y no es un archivo regular".to_string());
        }
        Ok(_) => {
            if metadata.len() > 32 * 1024 * 1024 {
                return Err("El snapshot versionado existente supera el límite permitido".to_string());
            }
            let file = File::open(&final_path)
                .map_err(|error| format!("No se pudo abrir el snapshot versionado existente: {error}"))?;
            let mut existing = Vec::with_capacity(metadata.len() as usize);
            file.take(32 * 1024 * 1024 + 1).read_to_end(&mut existing)
                .map_err(|error| format!("No se pudo verificar el snapshot versionado existente: {error}"))?;
            if existing.len() > 32 * 1024 * 1024 {
                return Err("El snapshot versionado existente supera el límite permitido".to_string());
            }
            use sha2::{Digest, Sha256};
            let digest = format!("{:x}", Sha256::digest(&existing));
            if digest != report.sha256 {
                return Err("El snapshot versionado existente no coincide con su nombre".to_string());
            }
            fs::remove_file(&staging_path)
                .map_err(|error| format!("No se pudo retirar el snapshot temporal: {error}"))?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::rename(&staging_path, &final_path)
                .map_err(|error| format!("No se pudo fijar el snapshot versionado: {error}"))?;
        }
        Err(error) => return Err(format!("No se pudo inspeccionar el snapshot versionado: {error}")),
    }

    let directory = OpenOptions::new().read(true).open(parent)
        .map_err(|error| format!("No se pudo abrir el directorio de snapshots: {error}"))?;
    directory.sync_all()
        .map_err(|error| format!("No se pudo sincronizar el directorio de snapshots: {error}"))?;

    record_successful_update(&final_path, state_path, &report)?;
    Ok(report)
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
            let result = refresh_versioned_snapshot(&snapshot_path, &state_path)
                .map(RefreshWorkerResult::Updated)
                .unwrap_or_else(RefreshWorkerResult::Failed);
            let _ = sender.send(result);
        })
        .map_err(|error| format!("No se pudo iniciar el trabajador de actualización: {error}"))?;
    Ok(receiver)
}
