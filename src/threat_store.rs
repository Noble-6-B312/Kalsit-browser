//! Integrity verification and atomic installation of a validated threat-list snapshot.
//!
//! Network acquisition and provider metadata parsing are deliberately kept out
//! of this module. The caller must supply the SHA-256 value obtained from the
//! provider's feed metadata over an authenticated connection.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use crate::threat_list::{ThreatList, parse_primary_feed};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Verify the provider checksum, fully parse the Primary feed, then atomically
/// replace the snapshot at `destination`.
///
/// The destination's parent directory must already exist and should be a
/// private, application-owned directory. The old snapshot is left untouched
/// if validation or writing fails.
pub fn install_verified_snapshot(
    bytes: &[u8],
    expected_sha256: &str,
    destination: &Path,
) -> Result<ThreatList, String> {
    let expected = decode_sha256(expected_sha256)?;
    let actual = Sha256::digest(bytes);
    if actual.as_slice() != expected.as_slice() {
        return Err("El SHA-256 del feed no coincide con los metadatos".to_string());
    }

    // Parse everything before touching the existing snapshot.
    let parsed = parse_primary_feed(bytes)?;

    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| "La ruta de destino no tiene directorio padre".to_string())?;
    if !parent.is_dir() {
        return Err("El directorio de destino no existe".to_string());
    }
    match fs::symlink_metadata(destination) {
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err("El destino existe y no es un archivo regular".to_string());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("No se pudo inspeccionar el destino: {error}")),
    }

    let (temporary, file) = create_temporary_file(parent, destination.file_name())?;
    let result = write_and_replace(bytes, file, &temporary, destination, parent);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    Ok(parsed)
}

fn decode_sha256(value: &str) -> Result<[u8; 32], String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(
            "El SHA-256 esperado debe contener exactamente 64 dígitos hexadecimales".to_string(),
        );
    }
    let mut decoded = [0u8; 32];
    for (index, chunk) in value.as_bytes().chunks_exact(2).enumerate() {
        let high = hex_nibble(chunk[0]).ok_or_else(|| "SHA-256 no válido".to_string())?;
        let low = hex_nibble(chunk[1]).ok_or_else(|| "SHA-256 no válido".to_string())?;
        decoded[index] = (high << 4) | low;
    }
    Ok(decoded)
}

fn hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn create_temporary_file(
    parent: &Path,
    filename: Option<&std::ffi::OsStr>,
) -> Result<(PathBuf, File), String> {
    let base = filename.unwrap_or_else(|| std::ffi::OsStr::new("threat-list"));
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = base.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let path = parent.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("No se pudo crear el archivo temporal: {error}")),
        }
    }
    Err("No se pudo reservar un nombre temporal único".to_string())
}

fn write_and_replace(
    bytes: &[u8],
    mut file: File,
    temporary: &Path,
    destination: &Path,
    parent: &Path,
) -> Result<(), String> {
    // Keep the handle returned by create_new: never reopen a path that could
    // have been replaced between reservation and writing.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|error| format!("No se pudieron restringir los permisos del feed: {error}"))?;
    }

    file.write_all(bytes)
        .map_err(|error| format!("No se pudo escribir el feed temporal: {error}"))?;
    file.sync_all()
        .map_err(|error| format!("No se pudo sincronizar el feed temporal: {error}"))?;
    drop(file);

    fs::rename(temporary, destination)
        .map_err(|error| format!("No se pudo instalar el nuevo feed: {error}"))?;

    // Persist the directory entry where supported; failure is reported because
    // claiming a durable update without this step would be misleading.
    let directory = OpenOptions::new()
        .read(true)
        .open(parent)
        .map_err(|error| format!("No se pudo abrir el directorio del feed: {error}"))?;
    directory
        .sync_all()
        .map_err(|error| format!("No se pudo sincronizar el directorio del feed: {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Vec<u8> {
        serde_json::to_vec(&json!({
            "list": "primary",
            "count": 1,
            "updated_at": "2026-12-24T00:00:00Z",
            "domains": ["phishing-example.invalid"]
        }))
        .expect("fixture serializes")
    }

    fn temporary_directory() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "caldris-threat-store-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("temporary directory created");
        path
    }

    fn checksum(bytes: &[u8]) -> String {
        format!("{:x}", Sha256::digest(bytes))
    }

    #[test]
    fn installs_only_checksum_verified_primary_snapshot() {
        let directory = temporary_directory();
        let destination = directory.join("primary.json");
        let bytes = fixture();
        let installed = install_verified_snapshot(&bytes, &checksum(&bytes), &destination)
            .expect("valid snapshot installs");

        assert_eq!(installed.len(), 1);
        assert_eq!(fs::read(&destination).expect("snapshot readable"), bytes);
        fs::remove_dir_all(directory).expect("temporary directory removed");
    }

    #[test]
    fn checksum_failure_preserves_previous_snapshot() {
        let directory = temporary_directory();
        let destination = directory.join("primary.json");
        fs::write(&destination, b"previous-valid-snapshot").expect("old snapshot written");
        let result = install_verified_snapshot(&fixture(), &"0".repeat(64), &destination);

        assert!(result.is_err());
        assert_eq!(
            fs::read(&destination).expect("old snapshot remains"),
            b"previous-valid-snapshot"
        );
        fs::remove_dir_all(directory).expect("temporary directory removed");
    }

    #[test]
    fn malformed_feed_preserves_previous_snapshot() {
        let directory = temporary_directory();
        let destination = directory.join("primary.json");
        fs::write(&destination, b"previous-valid-snapshot").expect("old snapshot written");
        let bytes = br#"{ "list": "community", "count": 0, "updated_at": "x", "domains": [] }"#;
        let result = install_verified_snapshot(bytes, &checksum(bytes), &destination);

        assert!(result.is_err());
        assert_eq!(
            fs::read(&destination).expect("old snapshot remains"),
            b"previous-valid-snapshot"
        );
        fs::remove_dir_all(directory).expect("temporary directory removed");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_to_replace_a_symlink_destination() {
        use std::os::unix::fs::symlink;

        let directory = temporary_directory();
        let target = directory.join("target.json");
        let destination = directory.join("primary.json");
        fs::write(&target, b"do-not-touch").expect("target written");
        symlink(&target, &destination).expect("symlink created");
        let bytes = fixture();

        let result = install_verified_snapshot(&bytes, &checksum(&bytes), &destination);
        assert!(result.is_err());
        assert_eq!(fs::read(&target).expect("target remains"), b"do-not-touch");
        assert!(
            fs::symlink_metadata(&destination)
                .expect("symlink remains")
                .file_type()
                .is_symlink()
        );
        fs::remove_dir_all(directory).expect("temporary directory removed");
    }

    #[test]
    fn rejects_malformed_checksum_before_writing() {
        let directory = temporary_directory();
        let destination = directory.join("primary.json");
        assert!(install_verified_snapshot(&fixture(), "not-a-checksum", &destination).is_err());
        assert!(!destination.exists());
        fs::remove_dir_all(directory).expect("temporary directory removed");
    }
}
