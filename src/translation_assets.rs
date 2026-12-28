//! Private URI scheme used only by Kalsit's translation worker and verified assets.
use std::path::{Component, Path, PathBuf};

use webkit6::{WebContext, gtk::{gio, glib}};
use gio::prelude::*;

const SCHEME: &str = "kalsit-translation";
const WORKER_JS: &[u8] = include_bytes!("../assets/translation/worker.js");
const HOST_HTML: &[u8] = include_bytes!("../assets/translation/host.html");
const HOST_JS: &[u8] = include_bytes!("../assets/translation/host.js");
const MAX_MODEL_FILE_BYTES: u64 = 128 * 1024 * 1024;

/// Register a secure, isolated origin for the translation worker and its local files.
pub fn register(context: &WebContext) -> Result<(), String> {
    let security = context.security_manager()
        .ok_or_else(|| "WebKit no proporcionó SecurityManager para el traductor".to_string())?;
    security.register_uri_scheme_as_secure(SCHEME);
    security.register_uri_scheme_as_local(SCHEME);
    security.register_uri_scheme_as_display_isolated(SCHEME);

    let model_root = crate::profile::translation_models_path()?;
    let asset_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    context.register_uri_scheme(SCHEME, move |request| {
        serve_request(request, &asset_root, &model_root);
    });
    Ok(())
}

fn serve_request(request: &webkit6::URISchemeRequest, asset_root: &Path, model_root: &Path) {
    if request.http_method().as_deref().is_some_and(|method| method != "GET") {
        finish_error(request, gio::IOErrorEnum::NotSupported, "Only GET is supported");
        return;
    }

    let Some(path) = request.path() else {
        finish_error(request, gio::IOErrorEnum::InvalidArgument, "Missing asset path");
        return;
    };
    let path = path.as_str();

    let embedded = match path {
        "/translation/worker.js" => Some((WORKER_JS, "text/javascript; charset=utf-8")),
        "/translation/host.html" => Some((HOST_HTML, "text/html; charset=utf-8")),
        "/translation/host.js" => Some((HOST_JS, "text/javascript; charset=utf-8")),
        _ => None,
    };
    if let Some((content, content_type)) = embedded {
        let bytes = glib::Bytes::from_static(content);
        let stream = gio::MemoryInputStream::from_bytes(&bytes);
        request.finish(&stream, bytes.len() as i64, Some(content_type));
        return;
    }

    let (file_path, content_type) = if let Some(relative) = path.strip_prefix("/translation/models/") {
        let Some(file_path) = crate::translation_store::resolve_active_file(model_root, relative) else {
            finish_error(request, gio::IOErrorEnum::NotFound, "Verified active translation model not found");
            return;
        };
        (file_path, "application/octet-stream")
    } else if let Some(relative) = path.strip_prefix("/translation/") {
        let content_type = match relative {
            "bergamot-translator.js" => "text/javascript; charset=utf-8",
            "bergamot-translator.wasm" => "application/wasm",
            _ => {
                finish_error(request, gio::IOErrorEnum::NotFound, "Translation asset not found");
                return;
            }
        };
        let Some(file_path) = resolve_confined_file(&asset_root.join("translation"), relative) else {
            finish_error(request, gio::IOErrorEnum::NotFound, "Translation asset not found");
            return;
        };
        (file_path, content_type)
    } else {
        finish_error(request, gio::IOErrorEnum::NotFound, "Translation asset not found");
        return;
    };
    let metadata = match std::fs::metadata(&file_path) {
        Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_MODEL_FILE_BYTES => metadata,
        _ => {
            finish_error(request, gio::IOErrorEnum::NotFound, "Translation asset not found or too large");
            return;
        }
    };
    let file = gio::File::for_path(&file_path);
    match file.read(None::<&gio::Cancellable>) {
        Ok(stream) => request.finish(&stream, metadata.len() as i64, Some(content_type)),
        Err(_) => finish_error(request, gio::IOErrorEnum::NotFound, "Translation asset could not be opened"),
    }
}

fn resolve_confined_file(root: &Path, relative: &str) -> Option<PathBuf> {
    if relative.is_empty() || relative.chars().any(|ch| matches!(ch, '\\\\' | '?' | '#' | '%')) {
        return None;
    }
    let mut candidate = root.to_path_buf();
    for component in Path::new(relative).components() {
        let Component::Normal(part) = component else { return None };
        let name = part.to_str()?;
        if name.is_empty() || !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')) {
            return None;
        }
        candidate.push(part);
        let metadata = std::fs::symlink_metadata(&candidate).ok()?;
        if metadata.file_type().is_symlink() {
            return None;
        }
    }
    let canonical_root = std::fs::canonicalize(root).ok()?;
    let canonical_file = std::fs::canonicalize(candidate).ok()?;
    if !canonical_file.starts_with(canonical_root) || !canonical_file.is_file() {
        return None;
    }
    Some(canonical_file)
}

fn finish_error(request: &webkit6::URISchemeRequest, code: gio::IOErrorEnum, message: &str) {
    let mut error = glib::Error::new(code, message);
    request.finish_error(&mut error);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confines_model_paths_to_the_model_cache() {
        let root = std::env::temp_dir().join(format!("kalsit-translation-assets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("es-en")).unwrap();
        std::fs::write(root.join("es-en/model"), b"model").unwrap();
        assert!(resolve_confined_file(&root, "es-en/model").is_some());
        assert!(resolve_confined_file(&root, "../outside").is_none());
        assert!(resolve_confined_file(&root, "/etc/passwd").is_none());
        assert!(resolve_confined_file(&root, "es-en\\\\model").is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
