use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use url::Url;

const MAX_HISTORY_ENTRY_BYTES: usize = 4096;
const MAX_HISTORY_FILE_BYTES: u64 = 256 * 1024;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryDocument {
    version: u32,
    entries: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct VisitHistory {
    entries: Vec<String>,
    capacity: usize,
    path: Option<PathBuf>,
}

impl VisitHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: Vec::new(),
            capacity: capacity.max(1),
            path: None,
        }
    }

    pub fn load(capacity: usize) -> Result<Self, String> {
        Self::load_from_path(crate::profile::history_path()?, capacity)
    }

    pub fn load_from_path(path: PathBuf, capacity: usize) -> Result<Self, String> {
        let capacity = capacity.max(1);
        let entries = match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("No se pudo inspeccionar el historial: {e}")),
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.is_file() {
                    return Err("El archivo de historial no es un archivo regular seguro.".into());
                }
                if meta.len() > MAX_HISTORY_FILE_BYTES {
                    return Err("El archivo de historial supera 256 KiB.".into());
                }
                let file = File::open(&path).map_err(|e| e.to_string())?;
                let opened = file.metadata().map_err(|e| e.to_string())?;
                if !opened.is_file() || opened.len() > MAX_HISTORY_FILE_BYTES {
                    return Err("El archivo de historial no es regular o supera el límite.".into());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if meta.dev() != opened.dev() || meta.ino() != opened.ino() {
                        return Err("El archivo de historial cambió durante su apertura.".into());
                    }
                }
                let mut bytes = Vec::new();
                file.take(MAX_HISTORY_FILE_BYTES + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| e.to_string())?;
                if bytes.len() as u64 > MAX_HISTORY_FILE_BYTES {
                    return Err("El archivo de historial supera 256 KiB.".into());
                }
                let doc: HistoryDocument = serde_json::from_slice(&bytes)
                    .map_err(|e| format!("Archivo de historial inválido: {e}"))?;
                if doc.version != 1 || doc.entries.len() > 500 {
                    return Err(
                        "La versión o cantidad de entradas del historial no es compatible.".into(),
                    );
                }
                let mut checked = Vec::with_capacity(doc.entries.len());
                for entry in doc.entries {
                    if normalize_address(&entry).as_deref() != Some(entry.as_str())
                        || checked.contains(&entry)
                    {
                        return Err(
                            "El archivo de historial contiene entradas no seguras o duplicadas."
                                .into(),
                        );
                    }
                    checked.push(entry);
                }
                checked.truncate(capacity);
                checked
            }
        };
        Ok(Self {
            entries,
            capacity,
            path: Some(path),
        })
    }

    pub fn record(&mut self, uri: &str) {
        let Some(safe) = normalize_address(uri) else {
            return;
        };
        self.entries.retain(|entry| entry != &safe);
        self.entries.insert(0, safe);
        self.entries.truncate(self.capacity);
        if let Err(error) = self.persist() {
            eprintln!("No se pudo guardar el historial: {error}");
        }
    }

    pub fn clear(&mut self) -> Result<(), String> {
        self.entries.clear();
        self.persist()
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    fn persist(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let bytes = serde_json::to_vec_pretty(&HistoryDocument {
            version: 1,
            entries: self.entries.clone(),
        })
        .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_HISTORY_FILE_BYTES {
            return Err("El historial supera el límite de almacenamiento.".into());
        }
        write_atomically(path, &bytes)
    }
}

fn normalize_address(uri: &str) -> Option<String> {
    let mut url = Url::parse(uri).ok()?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return None;
    }
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.set_query(None);
    url.set_fragment(None);
    let value = url.to_string();
    (value.len() <= MAX_HISTORY_ENTRY_BYTES).then_some(value)
}

fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => {
            return Err("Se rechazó reemplazar una ruta de historial no regular.".into());
        }
        Ok(meta) => {
            if meta.len() > MAX_HISTORY_FILE_BYTES {
                return Err("El archivo existente supera el límite y se conserva.".into());
            }
            let file = File::open(path).map_err(|e| e.to_string())?;
            let opened = file.metadata().map_err(|e| e.to_string())?;
            if !opened.is_file() || opened.len() > MAX_HISTORY_FILE_BYTES {
                return Err("El archivo existente no es regular y se conserva.".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.dev() != opened.dev() || meta.ino() != opened.ino() {
                    return Err("El archivo cambió durante su apertura.".into());
                }
            }
            let mut old = Vec::new();
            file.take(MAX_HISTORY_FILE_BYTES + 1)
                .read_to_end(&mut old)
                .map_err(|e| e.to_string())?;
            let doc: HistoryDocument = serde_json::from_slice(&old)
                .map_err(|e| format!("El archivo existente es inválido y se conserva: {e}"))?;
            if doc.version != 1
                || doc.entries.len() > 500
                || doc
                    .entries
                    .iter()
                    .any(|v| normalize_address(v).as_deref() != Some(v.as_str()))
            {
                return Err("El archivo existente contiene datos no válidos y se conserva.".into());
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let parent = path.parent().ok_or("La ruta no tiene directorio padre.")?;
    let filename = path.file_name().ok_or("La ruta no tiene nombre.")?;
    let mut reserved = None;
    for _ in 0..32 {
        let seq = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = filename.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), seq));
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
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let (temporary, mut file) = reserved.ok_or("No se pudo reservar un archivo temporal.")?;
    let result = (|| {
        file.write_all(bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temporary, path).map_err(|e| e.to_string())?;
        if let Ok(dir) = OpenOptions::new().read(true).open(parent) {
            let _ = dir.sync_all();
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
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    fn path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "kalsit-history-{}-{}.json",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn newest_visit_is_first() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example");
        history.record("https://two.example");
        assert_eq!(
            history.entries(),
            &["https://two.example/", "https://one.example/"]
        );
    }

    #[test]
    fn revisiting_moves_normalized_address_to_front_without_duplicate() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example/path?session=first#section");
        history.record("https://two.example");
        history.record("https://one.example/path?session=second#other");
        assert_eq!(
            history.entries(),
            &["https://one.example/path", "https://two.example/"]
        );
    }

    #[test]
    fn ignores_oversized_history_entries() {
        let mut history = VisitHistory::new(5);
        let uri = format!(
            "https://example.com/{}",
            "x".repeat(MAX_HISTORY_ENTRY_BYTES)
        );
        history.record(&uri);
        assert!(history.entries().is_empty());
    }

    #[test]
    fn ignores_empty_and_non_web_addresses() {
        let mut history = VisitHistory::new(3);
        history.record("  ");
        history.record("about:blank");
        history.record("file:///tmp/private");
        history.record("not a URL");
        assert!(history.entries().is_empty());
    }

    #[test]
    fn capacity_is_never_zero() {
        let mut history = VisitHistory::new(0);
        history.record("https://one.example");
        history.record("https://two.example");
        assert_eq!(history.entries(), &["https://two.example/"]);
    }

    #[test]
    fn persists_and_reloads_without_credentials_query_or_fragment() {
        let path = path();
        let mut h = VisitHistory::load_from_path(path.clone(), 30).unwrap();
        h.record("https://user:secret@example.com/path?q=private#fragment");
        let loaded = VisitHistory::load_from_path(path.clone(), 30).unwrap();
        assert_eq!(loaded.entries(), &["https://example.com/path"]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn clear_also_removes_persisted_entries() {
        let path = path();
        let mut h = VisitHistory::load_from_path(path.clone(), 30).unwrap();
        h.record("https://example.com");
        h.clear().unwrap();
        assert!(
            VisitHistory::load_from_path(path.clone(), 30)
                .unwrap()
                .entries()
                .is_empty()
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn persisted_history_obeys_capacity() {
        let path = path();
        let mut h = VisitHistory::load_from_path(path.clone(), 2).unwrap();
        h.record("https://one.example");
        h.record("https://two.example");
        h.record("https://three.example");
        assert_eq!(
            VisitHistory::load_from_path(path.clone(), 2)
                .unwrap()
                .entries(),
            &["https://three.example/", "https://two.example/"]
        );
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
        assert!(VisitHistory::load_from_path(path.clone(), 30).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"important");
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(target);
    }

    #[test]
    fn refuses_to_overwrite_corrupt_file() {
        let path = path();
        fs::write(&path, b"not json").unwrap();
        let original = fs::read(&path).unwrap();
        assert!(VisitHistory::load_from_path(path.clone(), 30).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        let _ = fs::remove_file(path);
    }
}
