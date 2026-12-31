//! Persistent local state for the verified Primary threat-list snapshot.
//!
//! The sidecar records when Caldris downloaded a snapshot. It is not an
//! independent signature: integrity still depends on the provider metadata
//! received over HTTPS. Both files must live in a private application-owned
//! directory.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::threat_list::{ThreatList, parse_primary_feed};
use crate::threat_update::UpdateReport;

const STATE_VERSION: u32 = 2;
const MAX_STATE_BYTES: usize = 4096;
const MAX_SNAPSHOT_BYTES: usize = 32 * 1024 * 1024;
/// A snapshot older than this is retained but must be presented as stale.
pub const STALE_AFTER_SECONDS: u64 = 24 * 60 * 60;

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PersistedState {
    version: u32,
    #[serde(default)]
    snapshot_file: Option<String>,
    provider: String,
    count: usize,
    updated_at: String,
    downloaded_at_unix: u64,
    bytes: usize,
    sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheFreshness {
    Fresh,
    Stale,
    ClockSkew,
}

#[derive(Debug, Clone)]
pub struct CachedThreatList {
    pub list: ThreatList,
    pub count: usize,
    pub updated_at: String,
    pub downloaded_at_unix: u64,
    pub age_seconds: u64,
    pub freshness: CacheFreshness,
}

/// Persist metadata only after the updater has installed the snapshot.
/// The snapshot is re-read and checked before the sidecar is replaced.
pub fn record_successful_update(
    snapshot_path: &Path,
    state_path: &Path,
    report: &UpdateReport,
) -> Result<(), String> {
    validate_pair_paths(snapshot_path, state_path)?;
    let bytes = read_regular_file(snapshot_path, MAX_SNAPSHOT_BYTES, "snapshot")?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if digest != report.sha256.to_ascii_lowercase() {
        return Err(
            "El snapshot no coincide con el checksum del informe de actualización".to_string(),
        );
    }
    let parsed = parse_primary_feed(&bytes)?;
    if parsed.len() != report.count
        || parsed.updated_at != report.updated_at
        || bytes.len() != report.bytes
    {
        return Err(
            "El snapshot no coincide con los datos del informe de actualización".to_string(),
        );
    }

    let downloaded_at_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "El reloj del sistema está antes de Unix epoch".to_string())?
        .as_secs();

    let state = PersistedState {
        version: STATE_VERSION,
        snapshot_file: Some(
            snapshot_path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| "El nombre del snapshot no es UTF-8".to_string())?
                .to_string(),
        ),
        provider: "phishdestroy-primary".to_string(),
        count: report.count,
        updated_at: report.updated_at.clone(),
        downloaded_at_unix,
        bytes: report.bytes,
        sha256: report.sha256.to_ascii_lowercase(),
    };
    write_state_atomically(state_path, &state)?;

    Ok(())
}

/// Load and verify a cached snapshot. A stale or clock-skewed cache remains
/// available to the caller, but its freshness state must be shown honestly.
pub fn load_cached_snapshot(
    snapshot_path: &Path,
    state_path: &Path,
) -> Result<CachedThreatList, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "El reloj del sistema está antes de Unix epoch".to_string())?
        .as_secs();
    load_cached_snapshot_at(snapshot_path, state_path, now)
}

fn load_cached_snapshot_at(
    snapshot_path: &Path,
    state_path: &Path,
    now_unix: u64,
) -> Result<CachedThreatList, String> {
    validate_pair_paths(snapshot_path, state_path)?;
    let state_bytes = read_regular_file(state_path, MAX_STATE_BYTES, "estado de caché")?;
    let state: PersistedState = serde_json::from_slice(&state_bytes)
        .map_err(|error| format!("El estado local de amenazas no es válido: {error}"))?;
    validate_state(&state)?;

    let resolved_snapshot_path = match state.version {
        1 => snapshot_path.to_path_buf(),
        2 => {
            let filename = state
                .snapshot_file
                .as_deref()
                .ok_or_else(|| "El estado no identifica el snapshot versionado".to_string())?;
            validate_snapshot_filename(filename)?;
            snapshot_path
                .parent()
                .ok_or_else(|| "La ruta base del snapshot no tiene directorio padre".to_string())?
                .join(filename)
        }
        _ => return Err("La versión del estado local de amenazas no es compatible".to_string()),
    };
    let snapshot = read_regular_file(&resolved_snapshot_path, MAX_SNAPSHOT_BYTES, "snapshot")?;
    if snapshot.len() != state.bytes {
        return Err("El tamaño del snapshot no coincide con el estado local".to_string());
    }
    let digest = format!("{:x}", Sha256::digest(&snapshot));
    if digest != state.sha256 {
        return Err("El checksum del snapshot local no coincide con su estado".to_string());
    }

    let list = parse_primary_feed(&snapshot)?;
    if list.len() != state.count || list.updated_at != state.updated_at {
        return Err("El contenido del snapshot no coincide con su estado local".to_string());
    }

    let (age_seconds, freshness) = if state.downloaded_at_unix > now_unix {
        (0, CacheFreshness::ClockSkew)
    } else {
        let age = now_unix - state.downloaded_at_unix;
        let freshness = if age > STALE_AFTER_SECONDS {
            CacheFreshness::Stale
        } else {
            CacheFreshness::Fresh
        };
        (age, freshness)
    };

    Ok(CachedThreatList {
        list,
        count: state.count,
        updated_at: state.updated_at,
        downloaded_at_unix: state.downloaded_at_unix,
        age_seconds,
        freshness,
    })
}

fn validate_pair_paths(snapshot_path: &Path, state_path: &Path) -> Result<(), String> {
    if snapshot_path == state_path {
        return Err("El snapshot y el estado deben usar rutas distintas".to_string());
    }
    if snapshot_path.parent() != state_path.parent() {
        return Err(
            "El snapshot y el estado deben estar en el mismo directorio privado".to_string(),
        );
    }
    Ok(())
}

fn validate_state(state: &PersistedState) -> Result<(), String> {
    if state.version != 1 && state.version != STATE_VERSION {
        return Err("La versión del estado local de amenazas no es compatible".to_string());
    }
    match (state.version, state.snapshot_file.as_deref()) {
        (1, None) => {}
        (2, Some(filename)) => validate_snapshot_filename(filename)?,
        _ => return Err("La referencia al snapshot del estado no es válida".to_string()),
    }
    if state.provider != "phishdestroy-primary" {
        return Err("El proveedor del estado local no está autorizado".to_string());
    }
    if state.count == 0
        || state.count > 1_000_000
        || state.bytes == 0
        || state.bytes > MAX_SNAPSHOT_BYTES
    {
        return Err("Los límites del estado local de amenazas no son válidos".to_string());
    }
    if state.updated_at.trim().is_empty() || state.updated_at.len() > 64 {
        return Err("La fecha del feed guardada no es válida".to_string());
    }
    if state.sha256.len() != 64 || !state.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("El checksum guardado no es válido".to_string());
    }
    Ok(())
}

fn validate_snapshot_filename(filename: &str) -> Result<(), String> {
    let path = Path::new(filename);
    if filename.is_empty()
        || filename.len() > 128
        || path.components().count() != 1
        || path.file_name().and_then(|name| name.to_str()) != Some(filename)
        || filename == "."
        || filename == ".."
    {
        return Err("El nombre del snapshot guardado no es válido".to_string());
    }
    Ok(())
}

fn read_regular_file(path: &Path, maximum: usize, label: &str) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("No se pudo inspeccionar {label}: {error}"))?;
    if !metadata.file_type().is_file() {
        return Err(format!("{label} no es un archivo regular"));
    }
    if metadata.len() > maximum as u64 {
        return Err(format!("{label} supera el límite de tamaño permitido"));
    }

    let file = File::open(path).map_err(|error| format!("No se pudo abrir {label}: {error}"))?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(maximum as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("No se pudo leer {label}: {error}"))?;
    if bytes.len() > maximum {
        return Err(format!("{label} supera el límite de tamaño permitido"));
    }
    Ok(bytes)
}

fn write_state_atomically(path: &Path, state: &PersistedState) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| "La ruta del estado no tiene directorio padre".to_string())?;
    if !parent.is_dir() {
        return Err("El directorio del estado no existe".to_string());
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err("El destino del estado no es un archivo regular".to_string());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "No se pudo inspeccionar el estado anterior: {error}"
            ));
        }
    }

    let bytes = serde_json::to_vec(state)
        .map_err(|error| format!("No se pudo serializar el estado local: {error}"))?;
    if bytes.len() > MAX_STATE_BYTES {
        return Err("El estado local supera el límite de tamaño".to_string());
    }

    let (temporary, mut file) = create_temporary_file(parent, path.file_name())?;
    let result = (|| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|error| {
                    format!("No se pudieron restringir los permisos del estado: {error}")
                })?;
        }
        file.write_all(&bytes)
            .map_err(|error| format!("No se pudo escribir el estado temporal: {error}"))?;
        file.sync_all()
            .map_err(|error| format!("No se pudo sincronizar el estado temporal: {error}"))?;
        drop(file);
        fs::rename(&temporary, path)
            .map_err(|error| format!("No se pudo instalar el estado local: {error}"))?;
        let directory = OpenOptions::new()
            .read(true)
            .open(parent)
            .map_err(|error| format!("No se pudo abrir el directorio del estado: {error}"))?;
        directory
            .sync_all()
            .map_err(|error| format!("No se pudo sincronizar el directorio del estado: {error}"))?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn create_temporary_file(
    parent: &Path,
    filename: Option<&std::ffi::OsStr>,
) -> Result<(PathBuf, File), String> {
    let base = filename.unwrap_or_else(|| std::ffi::OsStr::new("threat-state"));
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = base.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let path = parent.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("No se pudo crear el estado temporal: {error}")),
        }
    }
    Err("No se pudo reservar un nombre temporal único para el estado".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn fixture() -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "list": "primary",
            "count": 2,
            "updated_at": "2026-12-24T00:00:00Z",
            "domains": ["phishing-example.invalid", "another-example.invalid"]
        }))
        .expect("fixture serializes")
    }

    fn report(bytes: &[u8]) -> UpdateReport {
        let parsed = parse_primary_feed(bytes).expect("fixture parses");
        UpdateReport {
            count: parsed.len(),
            updated_at: parsed.updated_at,
            bytes: bytes.len(),
            sha256: format!("{:x}", Sha256::digest(bytes)),
        }
    }

    fn temporary_directory() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "caldris-threat-state-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("temporary directory created");
        path
    }

    fn install_fixture(directory: &Path) -> (PathBuf, PathBuf) {
        let snapshot = directory.join("primary.json");
        let state = directory.join("primary.state.json");
        let bytes = fixture();
        fs::write(&snapshot, &bytes).expect("snapshot written");
        record_successful_update(&snapshot, &state, &report(&bytes)).expect("state saved");
        (snapshot, state)
    }

    #[test]
    fn saves_and_loads_a_fresh_verified_snapshot() {
        let directory = temporary_directory();
        let (snapshot, state) = install_fixture(&directory);
        let saved: PersistedState =
            serde_json::from_slice(&fs::read(&state).expect("state read")).expect("state parses");
        let loaded = load_cached_snapshot_at(
            &snapshot,
            &state,
            saved.downloaded_at_unix + STALE_AFTER_SECONDS - 1,
        )
        .expect("snapshot loads");
        assert_eq!(loaded.count, 2);
        assert_eq!(loaded.freshness, CacheFreshness::Fresh);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn marks_old_snapshots_stale_without_discarding_them() {
        let directory = temporary_directory();
        let (snapshot, state) = install_fixture(&directory);
        let saved: PersistedState =
            serde_json::from_slice(&fs::read(&state).expect("state read")).expect("state parses");
        let loaded = load_cached_snapshot_at(
            &snapshot,
            &state,
            saved.downloaded_at_unix + STALE_AFTER_SECONDS + 1,
        )
        .expect("stale snapshot remains loadable");
        assert_eq!(loaded.freshness, CacheFreshness::Stale);
        assert_eq!(loaded.list.len(), 2);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn detects_clock_moving_backwards() {
        let directory = temporary_directory();
        let (snapshot, state) = install_fixture(&directory);
        let saved: PersistedState =
            serde_json::from_slice(&fs::read(&state).expect("state read")).expect("state parses");
        let loaded = load_cached_snapshot_at(
            &snapshot,
            &state,
            saved.downloaded_at_unix.saturating_sub(1),
        )
        .expect("snapshot still loads");
        assert_eq!(loaded.freshness, CacheFreshness::ClockSkew);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn rejects_snapshot_checksum_or_metadata_mismatch() {
        let directory = temporary_directory();
        let (snapshot, state) = install_fixture(&directory);
        fs::write(&snapshot, b"tampered").expect("snapshot changed");
        assert!(load_cached_snapshot_at(&snapshot, &state, u64::MAX / 2).is_err());
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn rejects_snapshot_filename_path_traversal() {
        assert!(validate_snapshot_filename("../outside.json").is_err());
        assert!(validate_snapshot_filename("/tmp/outside.json").is_err());
        assert!(validate_snapshot_filename("nested/snapshot.json").is_err());
        assert!(validate_snapshot_filename("primary-abc.json").is_ok());
    }

    #[test]
    fn loads_legacy_version_one_state_using_the_original_snapshot_path() {
        let directory = temporary_directory();
        let (snapshot, state) = install_fixture(&directory);
        let mut legacy: serde_json::Value =
            serde_json::from_slice(&fs::read(&state).expect("state read")).expect("state parses");
        legacy["version"] = serde_json::json!(1);
        legacy
            .as_object_mut()
            .expect("state object")
            .remove("snapshot_file");
        fs::write(
            &state,
            serde_json::to_vec(&legacy).expect("legacy state serializes"),
        )
        .expect("legacy state written");
        let loaded = load_cached_snapshot(&snapshot, &state).expect("legacy cache loads");
        assert_eq!(loaded.count, 2);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlink_state_and_snapshot_files() {
        use std::os::unix::fs::symlink;
        let directory = temporary_directory();
        let (snapshot, state) = install_fixture(&directory);
        let state_target = directory.join("state-target");
        fs::rename(&state, &state_target).expect("state moved");
        symlink(&state_target, &state).expect("state symlink created");
        assert!(load_cached_snapshot_at(&snapshot, &state, u64::MAX / 2).is_err());

        let snapshot_target = directory.join("snapshot-target");
        fs::rename(&snapshot, &snapshot_target).expect("snapshot moved");
        symlink(&snapshot_target, &snapshot).expect("snapshot symlink created");
        assert!(load_cached_snapshot_at(&snapshot, &state_target, u64::MAX / 2).is_err());
        fs::remove_dir_all(directory).expect("directory removed");
    }
}
