//! Safe local library for user-imported start-page background images.
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;
static IMAGE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomBackground {
    pub id: String,
    pub path: PathBuf,
    pub format: &'static str,
}

fn library_dir() -> Result<PathBuf, String> {
    crate::profile::start_backgrounds_path()
}

fn valid_id(id: &str) -> bool {
    id.len() >= 8
        && id.len() <= 64
        && id.starts_with("custom-")
        && id[7..]
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn detect_format(header: &[u8]) -> Option<(&'static str, &'static str)> {
    if header.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(("jpg", "JPEG"))
    } else if header.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("png", "PNG"))
    } else if header.len() >= 12 && &header[..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        Some(("webp", "WebP"))
    } else {
        None
    }
}

/// Import a JPEG, PNG or WebP into Kalsit's private data directory.
/// The original filename is never used as a destination path.
pub fn import_image(source: &Path) -> Result<CustomBackground, String> {
    let metadata = fs::symlink_metadata(source).map_err(|error| error.to_string())?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("El fondo debe ser un archivo regular, no un enlace simbólico.".into());
    }
    if metadata.len() == 0 || metadata.len() > MAX_IMAGE_BYTES {
        return Err("La imagen debe ocupar entre 1 byte y 20 MiB.".into());
    }

    let mut input = OpenOptions::new()
        .read(true)
        .open(source)
        .map_err(|error| error.to_string())?;
    let opened = input.metadata().map_err(|error| error.to_string())?;
    if !opened.is_file() || opened.len() != metadata.len() {
        return Err("El archivo cambió mientras se abría.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if opened.dev() != metadata.dev() || opened.ino() != metadata.ino() {
            return Err("El archivo cambió mientras se abría.".into());
        }
    }

    let mut header = [0u8; 12];
    let read = input.read(&mut header).map_err(|error| error.to_string())?;
    let (extension, format) = detect_format(&header[..read])
        .ok_or_else(|| "Formato no compatible. Usa JPEG, PNG o WebP.".to_string())?;
    input.rewind().map_err(|error| error.to_string())?;

    let directory = library_dir()?;
    let sequence = IMAGE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let id = format!("custom-{:x}-{:x}-{:x}", std::process::id(), stamp, sequence);
    let destination = directory.join(format!("{id}.{extension}"));
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .map_err(|error| error.to_string())?;

    let result = (|| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            output
                .set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|error| error.to_string())?;
        }
        let copied = std::io::copy(&mut input.take(MAX_IMAGE_BYTES + 1), &mut output)
            .map_err(|error| error.to_string())?;
        if copied != metadata.len() || copied > MAX_IMAGE_BYTES {
            return Err("La imagen cambió o supera el límite permitido durante la copia.".into());
        }
        output.flush().map_err(|error| error.to_string())?;
        output.sync_all().map_err(|error| error.to_string())?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&destination);
        return Err(error);
    }

    Ok(CustomBackground {
        id,
        path: destination,
        format,
    })
}

/// List only regular, non-symlink images created by this library.
pub fn list() -> Result<Vec<CustomBackground>, String> {
    let directory = library_dir()?;
    let mut backgrounds = Vec::new();
    for entry in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink()
            || !metadata.is_file()
            || metadata.len() > MAX_IMAGE_BYTES
        {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        if !valid_id(stem) {
            continue;
        }
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        let format = match extension {
            "jpg" => "JPEG",
            "png" => "PNG",
            "webp" => "WebP",
            _ => continue,
        };
        backgrounds.push(CustomBackground {
            id: stem.to_string(),
            path,
            format,
        });
    }
    backgrounds.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(backgrounds)
}

/// Remove a user-imported background. Built-in assets cannot be addressed here.
pub fn remove(id: &str) -> Result<(), String> {
    if !valid_id(id) {
        return Err("Identificador de fondo personalizado no válido.".into());
    }
    let directory = library_dir()?;
    for extension in ["jpg", "png", "webp"] {
        let path = directory.join(format!("{id}.{extension}"));
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err("Se rechazó eliminar una ruta que no es un archivo regular.".into());
            }
            Ok(_) => return fs::remove_file(path).map_err(|error| error.to_string()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    Err("No se encontró ese fondo personalizado.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_supported_image_signatures() {
        assert_eq!(
            detect_format(&[0xff, 0xd8, 0xff, 0, 0]),
            Some(("jpg", "JPEG"))
        );
        assert_eq!(detect_format(b"\x89PNG\r\n\x1a\n"), Some(("png", "PNG")));
        assert_eq!(detect_format(b"RIFFxxxxWEBP"), Some(("webp", "WebP")));
        assert_eq!(detect_format(b"not an image"), None);
    }

    #[test]
    fn rejects_paths_that_could_target_builtins_or_escape_library() {
        assert!(!valid_id("castle"));
        assert!(!valid_id("../custom-12345678"));
        assert!(!valid_id("custom-../../etc"));
        assert!(valid_id("custom-12345678"));
    }
}
