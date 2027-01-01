//! Private, versioned persistence for site-protection preferences.
//! The document contains preferences only; it does not install or activate engines.
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::permissions::OriginKey;
use crate::site_protection::{Protection, SiteProtectionDocument};

const MAX_DOCUMENT_BYTES: u64 = 256 * 1024;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct SiteProtectionStore {
    document: SiteProtectionDocument,
    path: Option<PathBuf>,
}

impl SiteProtectionStore {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, String> {
        let path = path.into();
        Ok(Self {
            document: load(&path)?,
            path: Some(path),
        })
    }

    /// Private browsing gets a fresh in-memory document and never touches disk.
    pub fn ephemeral() -> Self {
        Self {
            document: SiteProtectionDocument::default(),
            path: None,
        }
    }

    pub fn document(&self) -> &SiteProtectionDocument {
        &self.document
    }

    pub fn set_global(&mut self, protection: Protection, enabled: bool) -> Result<(), String> {
        let mut candidate = self.document.clone();
        candidate.set_global(protection, enabled);
        self.commit(candidate)
    }

    pub fn set_site(
        &mut self,
        origin: OriginKey,
        protection: Protection,
        enabled: bool,
    ) -> Result<(), String> {
        let mut candidate = self.document.clone();
        candidate.set_site(origin, protection, enabled);
        self.commit(candidate)
    }

    pub fn reset_site(&mut self, origin: &OriginKey) -> Result<(), String> {
        let mut candidate = self.document.clone();
        candidate.reset_site(origin);
        self.commit(candidate)
    }

    fn commit(&mut self, candidate: SiteProtectionDocument) -> Result<(), String> {
        if let Some(path) = &self.path {
            save(&candidate, path)?;
        }
        self.document = candidate;
        Ok(())
    }
}

pub fn load(path: &Path) -> Result<SiteProtectionDocument, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(SiteProtectionDocument::default());
        }
        Err(error) => {
            return Err(format!(
                "No se pudo inspeccionar las preferencias de protección: {error}"
            ));
        }
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("El archivo de preferencias de protección no es regular".into());
        }
        Ok(_) => {}
    }

    let file = File::open(path)
        .map_err(|error| format!("No se pudieron abrir las preferencias de protección: {error}"))?;
    let metadata = file
        .metadata()
        .map_err(|error| format!("No se pudo verificar el archivo de preferencias: {error}"))?;
    if !metadata.is_file() || metadata.len() > MAX_DOCUMENT_BYTES {
        return Err("El archivo de preferencias supera 256 KiB o no es regular".into());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let current = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if current.file_type().is_symlink()
            || current.dev() != metadata.dev()
            || current.ino() != metadata.ino()
        {
            return Err("El archivo de preferencias cambió durante su apertura".into());
        }
    }

    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_DOCUMENT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("No se pudieron leer las preferencias: {error}"))?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err("El archivo de preferencias supera 256 KiB".into());
    }
    let document: SiteProtectionDocument = serde_json::from_slice(&bytes).map_err(|error| {
        format!("Las preferencias están corruptas o no son compatibles: {error}")
    })?;
    document
        .validate()
        .map_err(|error| format!("Las preferencias no superan la validación: {error:?}"))?;
    Ok(document)
}

pub fn save(document: &SiteProtectionDocument, destination: &Path) -> Result<(), String> {
    document
        .validate()
        .map_err(|error| format!("No se guardaron preferencias inválidas: {error:?}"))?;
    let bytes = serde_json::to_vec_pretty(document).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err("Las preferencias superan 256 KiB".into());
    }
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or("La ruta no tiene directorio padre")?;
    if !parent.is_dir() {
        return Err("El directorio privado de preferencias no existe".into());
    }

    match fs::symlink_metadata(destination) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("Se rechazó el destino porque no es un archivo regular".into());
        }
        Ok(_) => {
            load(destination)?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!("No se pudo inspeccionar el destino: {error}"));
        }
    }

    let base = destination
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("site-protection.json"));
    let (temporary, mut file) = create_temporary(parent, base)?;
    let result = (|| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|error| error.to_string())?;
        }
        file.write_all(&bytes).map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        drop(file);
        fs::rename(&temporary, destination).map_err(|error| error.to_string())?;
        if let Ok(directory) = OpenOptions::new().read(true).open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn create_temporary(parent: &Path, base: &std::ffi::OsStr) -> Result<(PathBuf, File), String> {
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
                return Err(format!("No se pudo crear el archivo temporal: {error}"));
            }
        }
    }
    Err("No se pudo reservar un archivo temporal único".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn temp_dir() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "kalsit-site-protection-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn missing_file_is_default_and_document_round_trips() {
        let directory = temp_dir();
        let path = directory.join("preferences.json");
        assert_eq!(load(&path).unwrap(), SiteProtectionDocument::default());
        let mut document = SiteProtectionDocument::default();
        document.set_global(Protection::Ads, false);
        save(&document, &path).unwrap();
        assert_eq!(load(&path).unwrap(), document);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn corrupt_and_unknown_fields_are_not_overwritten() {
        let directory = temp_dir();
        let path = directory.join("preferences.json");
        let bad = br#"{"schema_version":1,"global":{},"sites":[],"surprise":true}"#;
        fs::write(&path, bad).unwrap();
        assert!(load(&path).is_err());
        assert!(save(&SiteProtectionDocument::default(), &path).is_err());
        assert_eq!(fs::read(&path).unwrap(), bad);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ephemeral_store_never_writes_to_disk() {
        let mut store = SiteProtectionStore::ephemeral();
        store.set_global(Protection::Trackers, false).unwrap();
        assert!(!store.document().global_value(Protection::Trackers));
        assert!(store.path.is_none());
    }

    #[test]
    fn ephemeral_store_is_isolated_from_persistent_store() {
        let directory = temp_dir();
        let path = directory.join("preferences.json");
        let mut persistent = SiteProtectionStore::open(&path).unwrap();
        persistent.set_global(Protection::Trackers, false).unwrap();

        let mut private = SiteProtectionStore::ephemeral();
        private.set_global(Protection::Trackers, true).unwrap();
        private
            .set_site(
                OriginKey::from_url("https://private.example/path").unwrap(),
                Protection::Ads,
                false,
            )
            .unwrap();

        assert!(!persistent.document().global_value(Protection::Trackers));
        assert!(persistent.document().sites.is_empty());
        let reopened = SiteProtectionStore::open(&path).unwrap();
        assert!(!reopened.document().global_value(Protection::Trackers));
        assert!(reopened.document().sites.is_empty());
        assert!(private.document().global_value(Protection::Trackers));
        assert_eq!(private.document().sites.len(), 1);

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn failed_persistent_write_does_not_publish_candidate_state() {
        let directory = temp_dir();
        let path = directory.join("preferences.json");
        let mut store = SiteProtectionStore::open(&path).unwrap();
        store.set_global(Protection::Ads, false).unwrap();

        fs::write(&path, b"{corrupt").unwrap();
        assert!(store.set_global(Protection::Trackers, false).is_err());
        assert!(!store.document().global_value(Protection::Ads));
        assert!(store.document().global_value(Protection::Trackers));

        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_destination_and_preserves_target() {
        use std::os::unix::fs::symlink;

        let directory = temp_dir();
        let target = directory.join("target");
        let link = directory.join("preferences.json");
        fs::write(&target, b"untouched").unwrap();
        symlink(&target, &link).unwrap();
        assert!(save(&SiteProtectionDocument::default(), &link).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"untouched");
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn saved_file_is_private() {
        use std::os::unix::fs::PermissionsExt;

        let directory = temp_dir();
        let path = directory.join("preferences.json");
        save(&SiteProtectionDocument::default(), &path).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        fs::remove_dir_all(directory).unwrap();
    }
}
