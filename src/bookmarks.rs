use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use url::Url;

const MAX_BOOKMARKS: usize = 500;
const MAX_BOOKMARK_FILE_BYTES: u64 = 256 * 1024;
const MAX_TITLE_BYTES: usize = 512;
const MAX_URL_BYTES: usize = 8192;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct BookmarkDocument {
    version: u32,
    entries: Vec<Bookmark>,
}

/// A bounded, private bookmark store. Only ordinary HTTP(S) destinations are
/// accepted; credentials and non-web schemes are deliberately rejected.
#[derive(Debug, Clone)]
pub struct BookmarkStore {
    path: PathBuf,
    entries: Vec<Bookmark>,
}

impl BookmarkStore {
    pub fn load() -> Result<Self, String> {
        let path = crate::profile::bookmarks_path()?;
        Self::load_from_path(path)
    }

    pub fn load_from_path(path: PathBuf) -> Result<Self, String> {
        let entries = match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(format!("No se pudo inspeccionar los marcadores: {error}")),
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Err("El archivo de marcadores no es un archivo regular seguro.".into());
                }
                if metadata.len() > MAX_BOOKMARK_FILE_BYTES {
                    return Err("El archivo de marcadores supera 256 KiB.".into());
                }
                let file = File::open(&path).map_err(|error| error.to_string())?;
                let opened = file.metadata().map_err(|error| error.to_string())?;
                if !opened.is_file() || opened.len() > MAX_BOOKMARK_FILE_BYTES {
                    return Err("El archivo de marcadores no es regular o supera el límite.".into());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if metadata.dev() != opened.dev() || metadata.ino() != opened.ino() {
                        return Err("El archivo de marcadores cambió durante su apertura.".into());
                    }
                }
                let mut bytes = Vec::with_capacity(opened.len() as usize);
                file.take(MAX_BOOKMARK_FILE_BYTES + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|error| error.to_string())?;
                if bytes.len() as u64 > MAX_BOOKMARK_FILE_BYTES {
                    return Err("El archivo de marcadores supera 256 KiB.".into());
                }
                let document: BookmarkDocument = serde_json::from_slice(&bytes)
                    .map_err(|error| format!("Archivo de marcadores inválido: {error}"))?;
                if document.version != 1 || document.entries.len() > MAX_BOOKMARKS {
                    return Err("La versión o cantidad de marcadores no es compatible.".into());
                }
                let mut validated = Vec::with_capacity(document.entries.len());
                for entry in document.entries {
                    validated.push(validate_bookmark(entry.title, &entry.url)?);
                }
                validated
            }
        };
        Ok(Self { path, entries })
    }

    pub fn entries(&self) -> &[Bookmark] {
        &self.entries
    }

    pub fn add(&mut self, title: &str, url: &str) -> Result<(), String> {
        let bookmark = validate_bookmark(title.to_string(), url)?;
        let mut updated = self.entries.clone();
        updated.retain(|entry| entry.url != bookmark.url);
        if updated.len() >= MAX_BOOKMARKS {
            return Err("Se alcanzó el límite de 500 marcadores.".into());
        }
        updated.insert(0, bookmark);
        self.persist(updated)
    }

    pub fn remove(&mut self, url: &str) -> Result<bool, String> {
        let parsed = validate_url(url)?;
        let normalized = parsed.as_str();
        let mut updated = self.entries.clone();
        let old_len = updated.len();
        updated.retain(|entry| entry.url != normalized);
        if updated.len() == old_len {
            return Ok(false);
        }
        self.persist(updated)?;
        Ok(true)
    }

    /// Remove every bookmark while preserving the existing on-disk format.
    pub fn clear(&mut self) -> Result<(), String> {
        self.persist(Vec::new())
    }

    pub fn rename(&mut self, url: &str, title: &str) -> Result<bool, String> {
        let parsed = validate_url(url)?;
        let normalized = parsed.as_str();
        let title = validate_title(title)?;
        let mut updated = self.entries.clone();
        let Some(entry) = updated.iter_mut().find(|entry| entry.url == normalized) else {
            return Ok(false);
        };
        entry.title = title;
        self.persist(updated)?;
        Ok(true)
    }

    fn persist(&mut self, entries: Vec<Bookmark>) -> Result<(), String> {
        let document = BookmarkDocument {
            version: 1,
            entries: entries.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&document).map_err(|error| error.to_string())?;
        if bytes.len() as u64 > MAX_BOOKMARK_FILE_BYTES {
            return Err("Los marcadores superan el límite de almacenamiento.".into());
        }
        write_atomically(&self.path, &bytes)?;
        self.entries = entries;
        Ok(())
    }
}

fn validate_title(title: &str) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() || title.len() > MAX_TITLE_BYTES || title.chars().any(char::is_control) {
        return Err("El título debe tener entre 1 y 512 bytes y no contener controles.".into());
    }
    Ok(title.to_string())
}

fn validate_url(value: &str) -> Result<Url, String> {
    if value.len() > MAX_URL_BYTES {
        return Err("La dirección del marcador supera 8 KiB.".into());
    }
    let url = Url::parse(value).map_err(|error| format!("Dirección inválida: {error}"))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Solo se permiten direcciones HTTP(S) sin credenciales.".into());
    }
    Ok(url)
}

fn validate_bookmark(title: String, value: &str) -> Result<Bookmark, String> {
    Ok(Bookmark {
        title: validate_title(&title)?,
        url: validate_url(value)?.to_string(),
    })
}

fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("Se rechazó reemplazar una ruta de marcadores no regular.".into());
        }
        Ok(_) => {
            // Preserve malformed data rather than silently destroying it.
            let mut existing = Vec::new();
            let file = File::open(path).map_err(|error| error.to_string())?;
            file.take(MAX_BOOKMARK_FILE_BYTES + 1)
                .read_to_end(&mut existing)
                .map_err(|error| error.to_string())?;
            let _: BookmarkDocument = serde_json::from_slice(&existing).map_err(|error| {
                format!("El archivo existente es inválido y se conserva: {error}")
            })?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }

    let parent = path.parent().ok_or("La ruta no tiene directorio padre.")?;
    let filename = path.file_name().ok_or("La ruta no tiene nombre.")?;
    let mut reserved = None;
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = filename.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let candidate = parent.join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&candidate) {
            Ok(file) => {
                reserved = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    let (temporary, mut file) = reserved.ok_or("No se pudo reservar un archivo temporal.")?;
    let result = (|| {
        file.write_all(bytes).map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        drop(file);
        fs::rename(&temporary, path).map_err(|error| error.to_string())?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "kalsit-bookmarks-{}-{}.json",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn bookmarks_persist_and_round_trip() {
        let path = path();
        let mut store = BookmarkStore::load_from_path(path.clone()).unwrap();
        store
            .add("Example", "https://example.com/path?q=one")
            .unwrap();
        let loaded = BookmarkStore::load_from_path(path.clone()).unwrap();
        assert_eq!(loaded.entries()[0].title, "Example");
        assert_eq!(loaded.entries()[0].url, "https://example.com/path?q=one");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn duplicate_url_moves_to_front_and_updates_title() {
        let path = path();
        let mut store = BookmarkStore::load_from_path(path.clone()).unwrap();
        store.add("First", "https://example.com").unwrap();
        store.add("Second", "https://other.example").unwrap();
        store.add("Renamed", "https://example.com/").unwrap();
        assert_eq!(store.entries()[0].title, "Renamed");
        assert_eq!(store.entries().len(), 2);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_non_web_urls_and_embedded_credentials() {
        let path = path();
        let mut store = BookmarkStore::load_from_path(path.clone()).unwrap();
        assert!(store.add("Local file", "file:///etc/passwd").is_err());
        assert!(
            store
                .add("Secret", "https://user:pass@example.com")
                .is_err()
        );
        assert!(!path.exists());
    }

    #[test]
    fn rename_and_remove_are_explicit() {
        let path = path();
        let mut store = BookmarkStore::load_from_path(path.clone()).unwrap();
        store.add("Example", "https://example.com").unwrap();
        assert!(store.rename("https://example.com/", "Changed").unwrap());
        assert_eq!(store.entries()[0].title, "Changed");
        assert!(store.remove("https://example.com/").unwrap());
        assert!(store.entries().is_empty());
        let _ = fs::remove_file(path);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlink_target() {
        use std::os::unix::fs::symlink;
        let path = path();
        let target = path.with_extension("target");
        fs::write(&target, b"important").unwrap();
        symlink(&target, &path).unwrap();
        assert!(BookmarkStore::load_from_path(path.clone()).is_err());
        let mut store = BookmarkStore {
            path: path.clone(),
            entries: Vec::new(),
        };
        assert!(store.add("Example", "https://example.com").is_err());
        assert_eq!(fs::read(&target).unwrap(), b"important");
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(target);
    }

    #[test]
    fn rejects_corrupt_existing_data_without_overwriting_it() {
        let path = path();
        fs::write(&path, b"not json").unwrap();
        let original = fs::read(&path).unwrap();
        let mut store = BookmarkStore {
            path: path.clone(),
            entries: Vec::new(),
        };
        assert!(store.add("Example", "https://example.com").is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        let _ = fs::remove_file(path);
    }
}
