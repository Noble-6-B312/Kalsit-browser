//! Private, versioned persistence for explicit site-permission decisions.
//!
//! This module never grants permissions. A missing file means an empty policy;
//! malformed, oversized, or unsafe files are errors and are never overwritten
//! automatically.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::permissions::PermissionDocument;

const MAX_DOCUMENT_BYTES: u64 = 256 * 1024;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Load the permission document. A missing file is the safe empty default.
pub fn load(path: &Path) -> Result<PermissionDocument, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PermissionDocument::default());
        }
        Err(error) => return Err(format!("No se pudo inspeccionar el archivo de permisos: {error}")),
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("El archivo de permisos no es un archivo regular seguro".to_string());
        }
        Ok(_) => {}
    }

    let mut file = File::open(path)
        .map_err(|error| format!("No se pudo abrir el archivo de permisos: {error}"))?;
    let opened_metadata = file.metadata()
        .map_err(|error| format!("No se pudo verificar el archivo de permisos: {error}"))?;
    if !opened_metadata.is_file() || opened_metadata.len() > MAX_DOCUMENT_BYTES {
        return Err("El archivo de permisos no es regular o supera el límite de 256 KiB".to_string());
    }

    // On Unix, ensure the opened inode is the same regular file inspected above.
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let path_metadata = fs::symlink_metadata(path)
            .map_err(|error| format!("No se pudo revalidar el archivo de permisos: {error}"))?;
        if path_metadata.file_type().is_symlink()
            || path_metadata.dev() != opened_metadata.dev()
            || path_metadata.ino() != opened_metadata.ino()
        {
            return Err("El archivo de permisos cambió durante su apertura".to_string());
        }
    }

    let mut bytes = Vec::with_capacity(opened_metadata.len() as usize);
    file.take(MAX_DOCUMENT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("No se pudo leer el archivo de permisos: {error}"))?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err("El archivo de permisos supera el límite de 256 KiB".to_string());
    }

    let document: PermissionDocument = serde_json::from_slice(&bytes)
        .map_err(|error| format!("El archivo de permisos está corrupto o no es compatible: {error}"))?;
    document.validate()
        .map_err(|error| format!("El documento de permisos no supera la validación: {error:?}"))?;
    Ok(document)
}

/// Validate and atomically persist the explicit permission document.
pub fn save(document: &PermissionDocument, destination: &Path) -> Result<(), String> {
    document.validate()
        .map_err(|error| format!("No se guardó el documento de permisos inválido: {error:?}"))?;
    let bytes = serde_json::to_vec_pretty(document)
        .map_err(|error| format!("No se pudo serializar el documento de permisos: {error}"))?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err("El documento de permisos supera el límite de 256 KiB".to_string());
    }

    let parent = destination.parent()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| "La ruta de permisos no tiene directorio padre".to_string())?;
    if !parent.is_dir() {
        return Err("El directorio privado de permisos no existe".to_string());
    }
    match fs::symlink_metadata(destination) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("Se rechazó el destino de permisos porque no es un archivo regular".to_string());
        }
        Ok(_) => {
            // Do not silently replace data that this version cannot read.
            // A future explicit recovery/reset flow may offer that operation.
            load(destination)?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("No se pudo inspeccionar el destino de permisos: {error}")),
    }

    let (temporary, file) = create_temporary_file(parent, destination.file_name())?;
    let result = write_and_replace(&bytes, file, &temporary, destination, parent);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn create_temporary_file(parent: &Path, filename: Option<&std::ffi::OsStr>) -> Result<(PathBuf, File), String> {
    let base = filename.unwrap_or_else(|| std::ffi::OsStr::new("permissions.json"));
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = base.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let path = parent.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("No se pudo crear el archivo temporal de permisos: {error}")),
        }
    }
    Err("No se pudo reservar un nombre temporal único para permisos".to_string())
}

fn write_and_replace(
    bytes: &[u8],
    mut file: File,
    temporary: &Path,
    destination: &Path,
    parent: &Path,
) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|error| format!("No se pudieron restringir los permisos del archivo: {error}"))?;
    }

    file.write_all(bytes)
        .map_err(|error| format!("No se pudo escribir el archivo temporal de permisos: {error}"))?;
    file.sync_all()
        .map_err(|error| format!("No se pudo sincronizar el archivo temporal de permisos: {error}"))?;
    drop(file);

    fs::rename(temporary, destination)
        .map_err(|error| format!("No se pudo instalar el documento de permisos: {error}"))?;
    let directory = OpenOptions::new().read(true).open(parent)
        .map_err(|error| format!("No se pudo abrir el directorio de permisos: {error}"))?;
    directory.sync_all()
        .map_err(|error| format!("No se pudo sincronizar el directorio de permisos: {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::permissions::{Capability, Decision, OriginKey};

    fn temporary_directory() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "caldris-permission-store-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("temporary directory created");
        path
    }

    fn sample() -> PermissionDocument {
        let mut document = PermissionDocument::default();
        document.set(
            OriginKey::from_url("https://example.com").unwrap(),
            Capability::Camera,
            Decision::Deny,
        );
        document
    }

    #[test]
    fn missing_file_loads_as_empty_ask_policy() {
        let directory = temporary_directory();
        let loaded = load(&directory.join("permissions.json")).expect("missing file is safe default");
        assert!(loaded.entries.is_empty());
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn round_trips_valid_document() {
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        let document = sample();
        save(&document, &path).expect("document saved");
        assert_eq!(load(&path).expect("document loaded"), document);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn rejects_corrupt_and_unknown_field_documents_without_overwriting() {
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        let corrupt = br#"{ "schema_version": 1, "entries": [], "unexpected": true }"#;
        fs::write(&path, corrupt).expect("corrupt document written");
        assert!(load(&path).is_err());
        assert!(save(&PermissionDocument::default(), &path).is_err());
        assert_eq!(fs::read(&path).expect("corrupt file remains"), corrupt);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn rejects_oversized_documents() {
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        fs::write(&path, vec![b' '; MAX_DOCUMENT_BYTES as usize + 1]).expect("large file written");
        assert!(load(&path).is_err());
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlink_load_and_destination() {
        use std::os::unix::fs::symlink;
        let directory = temporary_directory();
        let target = directory.join("target.json");
        let path = directory.join("permissions.json");
        fs::write(&target, b"untouched").expect("target written");
        symlink(&target, &path).expect("symlink created");
        assert!(load(&path).is_err());
        assert!(save(&sample(), &path).is_err());
        assert_eq!(fs::read(&target).expect("target read"), b"untouched");
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[cfg(unix)]
    #[test]
    fn writes_private_file_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        save(&sample(), &path).expect("document saved");
        assert_eq!(fs::metadata(&path).expect("metadata").permissions().mode() & 0o777, 0o600);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn invalid_document_is_never_saved() {
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        let mut invalid = PermissionDocument::default();
        invalid.schema_version += 1;
        assert!(save(&invalid, &path).is_err());
        assert!(!path.exists());
        fs::remove_dir_all(directory).expect("directory removed");
    }
}
