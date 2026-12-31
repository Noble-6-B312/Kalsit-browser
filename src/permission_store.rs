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

/// Owns a loaded policy and persists permanent decisions transactionally.
/// Temporary decisions remain in memory and are never written to disk.
#[derive(Debug)]
pub struct PermissionManager {
    policy: crate::permissions::PermissionPolicy,
    // None means decisions are session-local and must never touch disk.
    path: Option<PathBuf>,
}

impl PermissionManager {
    /// Open an existing policy or initialize an empty one when the file is absent.
    /// Unsafe or corrupt data is returned as an error; callers must not silently
    /// replace it with an empty document.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, String> {
        let path = path.into();
        let document = load(&path)?;
        let policy = crate::permissions::PermissionPolicy::from_document(document)
            .map_err(|error| format!("No se pudo construir la política de permisos: {error:?}"))?;
        Ok(Self {
            policy,
            path: Some(path),
        })
    }

    /// Create a manager whose permission decisions exist only in memory.
    /// Used by private browsing so even "remember" choices disappear on close.
    pub fn ephemeral() -> Self {
        Self {
            policy: crate::permissions::PermissionPolicy::default(),
            path: None,
        }
    }

    pub fn decide(
        &self,
        tab_id: u64,
        key: &crate::permissions::PermissionKey,
    ) -> crate::permissions::Decision {
        self.policy.decide(tab_id, key)
    }

    /// Save first, then publish the new in-memory state. A failed write leaves
    /// both the previous policy and its temporary overrides unchanged.
    pub fn set_persistent(
        &mut self,
        key: crate::permissions::PermissionKey,
        decision: crate::permissions::Decision,
    ) -> Result<(), String> {
        let mut candidate = self.policy.clone();
        candidate.set_persistent(key, decision);
        if let Some(path) = &self.path {
            save(candidate.document(), path)?;
        }
        self.policy = candidate;
        Ok(())
    }

    pub fn set_temporary(
        &mut self,
        tab_id: u64,
        key: crate::permissions::PermissionKey,
        decision: crate::permissions::Decision,
    ) {
        self.policy.set_temporary(tab_id, key, decision);
    }

    pub fn clear_tab(&mut self, tab_id: u64) {
        self.policy.clear_tab(tab_id);
    }

    pub fn document(&self) -> &PermissionDocument {
        self.policy.document()
    }
}

/// Load the permission document. A missing file is the safe empty default.
pub fn load(path: &Path) -> Result<PermissionDocument, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PermissionDocument::default());
        }
        Err(error) => {
            return Err(format!(
                "No se pudo inspeccionar el archivo de permisos: {error}"
            ));
        }
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("El archivo de permisos no es un archivo regular seguro".to_string());
        }
        Ok(_) => {}
    }

    let file = File::open(path)
        .map_err(|error| format!("No se pudo abrir el archivo de permisos: {error}"))?;
    let opened_metadata = file
        .metadata()
        .map_err(|error| format!("No se pudo verificar el archivo de permisos: {error}"))?;
    if !opened_metadata.is_file() || opened_metadata.len() > MAX_DOCUMENT_BYTES {
        return Err(
            "El archivo de permisos no es regular o supera el límite de 256 KiB".to_string(),
        );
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

    let document: PermissionDocument = serde_json::from_slice(&bytes).map_err(|error| {
        format!("El archivo de permisos está corrupto o no es compatible: {error}")
    })?;
    document
        .validate()
        .map_err(|error| format!("El documento de permisos no supera la validación: {error:?}"))?;
    Ok(document)
}

/// Validate and atomically persist the explicit permission document.
pub fn save(document: &PermissionDocument, destination: &Path) -> Result<(), String> {
    document
        .validate()
        .map_err(|error| format!("No se guardó el documento de permisos inválido: {error:?}"))?;
    let bytes = serde_json::to_vec_pretty(document)
        .map_err(|error| format!("No se pudo serializar el documento de permisos: {error}"))?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err("El documento de permisos supera el límite de 256 KiB".to_string());
    }

    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| "La ruta de permisos no tiene directorio padre".to_string())?;
    if !parent.is_dir() {
        return Err("El directorio privado de permisos no existe".to_string());
    }
    match fs::symlink_metadata(destination) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(
                "Se rechazó el destino de permisos porque no es un archivo regular".to_string(),
            );
        }
        Ok(_) => {
            // Do not silently replace data that this version cannot read.
            // A future explicit recovery/reset flow may offer that operation.
            load(destination)?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "No se pudo inspeccionar el destino de permisos: {error}"
            ));
        }
    }

    let (temporary, file) = create_temporary_file(parent, destination.file_name())?;
    let result = write_and_replace(&bytes, file, &temporary, destination, parent);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn create_temporary_file(
    parent: &Path,
    filename: Option<&std::ffi::OsStr>,
) -> Result<(PathBuf, File), String> {
    let base = filename.unwrap_or_else(|| std::ffi::OsStr::new("permissions.json"));
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = base.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let path = parent.join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "No se pudo crear el archivo temporal de permisos: {error}"
                ));
            }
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
            .map_err(|error| {
                format!("No se pudieron restringir los permisos del archivo: {error}")
            })?;
    }

    file.write_all(bytes)
        .map_err(|error| format!("No se pudo escribir el archivo temporal de permisos: {error}"))?;
    file.sync_all().map_err(|error| {
        format!("No se pudo sincronizar el archivo temporal de permisos: {error}")
    })?;
    drop(file);

    fs::rename(temporary, destination)
        .map_err(|error| format!("No se pudo instalar el documento de permisos: {error}"))?;
    // The rename has already published the new document. Directory fsync is
    // a durability enhancement, not a transactional step: reporting failure
    // here would leave disk updated while PermissionManager keeps old memory.
    if let Ok(directory) = OpenOptions::new().read(true).open(parent) {
        let _ = directory.sync_all();
    }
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
    fn ephemeral_manager_keeps_remembered_decisions_in_memory_only() {
        use crate::permissions::{Capability, Decision, OriginKey, PermissionKey};

        let mut manager = PermissionManager::ephemeral();
        let key = PermissionKey {
            origin: OriginKey::from_url("https://private.example").unwrap(),
            capability: Capability::Camera,
        };

        manager
            .set_persistent(key.clone(), Decision::Allow)
            .expect("ephemeral decisions do not require filesystem access");

        assert_eq!(manager.decide(42, &key), Decision::Allow);
        assert!(manager.path.is_none());
    }

    #[test]
    fn missing_file_loads_as_empty_ask_policy() {
        let directory = temporary_directory();
        let loaded =
            load(&directory.join("permissions.json")).expect("missing file is safe default");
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
        assert_eq!(
            fs::metadata(&path).expect("metadata").permissions().mode() & 0o777,
            0o600
        );
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn manager_persists_before_publishing_permanent_decisions() {
        use crate::permissions::{Decision, PermissionKey};
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        let mut manager = PermissionManager::open(&path).expect("empty manager opened");
        let key = PermissionKey {
            origin: OriginKey::from_url("https://example.com").unwrap(),
            capability: Capability::Camera,
        };

        manager
            .set_persistent(key.clone(), Decision::Deny)
            .expect("decision saved");
        assert_eq!(manager.decide(1, &key), Decision::Deny);
        let reopened = PermissionManager::open(&path).expect("saved policy reopened");
        assert_eq!(reopened.decide(1, &key), Decision::Deny);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[cfg(unix)]
    #[test]
    fn failed_persistent_save_does_not_publish_new_decision() {
        use crate::permissions::{Decision, PermissionKey};
        use std::os::unix::fs::symlink;
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        let target = directory.join("target.json");
        let mut manager = PermissionManager::open(&path).expect("empty manager opened");
        let key = PermissionKey {
            origin: OriginKey::from_url("https://example.com").unwrap(),
            capability: Capability::Camera,
        };
        manager
            .set_persistent(key.clone(), Decision::Deny)
            .expect("initial decision saved");
        fs::write(&target, b"untouched").expect("target written");
        fs::remove_file(&path).expect("destination removed");
        symlink(&target, &path).expect("destination symlink created");

        assert!(
            manager
                .set_persistent(key.clone(), Decision::Allow)
                .is_err()
        );
        assert_eq!(manager.decide(1, &key), Decision::Deny);
        assert_eq!(fs::read(&target).expect("target read"), b"untouched");
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn manager_keeps_temporary_decisions_out_of_persistent_document() {
        use crate::permissions::{Decision, PermissionKey};
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        let mut manager = PermissionManager::open(&path).expect("empty manager opened");
        let key = PermissionKey {
            origin: OriginKey::from_url("https://example.com").unwrap(),
            capability: Capability::Microphone,
        };
        manager.set_temporary(9, key.clone(), Decision::Allow);
        assert_eq!(manager.decide(9, &key), Decision::Allow);
        assert!(manager.document().entries.is_empty());
        manager.clear_tab(9);
        assert_eq!(manager.decide(9, &key), Decision::Ask);
        fs::remove_dir_all(directory).expect("directory removed");
    }

    #[test]
    fn manager_refuses_to_open_corrupt_existing_policy() {
        let directory = temporary_directory();
        let path = directory.join("permissions.json");
        fs::write(&path, b"{not-json").expect("corrupt policy written");
        assert!(PermissionManager::open(&path).is_err());
        assert_eq!(
            fs::read(&path).expect("corrupt policy retained"),
            b"{not-json"
        );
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
