use std::fs;
use std::path::PathBuf;

use webkit6::NetworkSession;

/// Create the persistent session used by all normal browser tabs.
///
/// Website data and cache are kept in separate XDG locations. Keeping these
/// paths explicit makes the profile boundary predictable and leaves room for
/// a future private context backed by an ephemeral NetworkSession.
pub fn create_persistent_session() -> Result<NetworkSession, String> {
    let data_directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("webkit-data");
    let cache_directory = glib::user_cache_dir()
        .join("rhovian-browser")
        .join("webkit-cache");

    prepare_directory(&data_directory)?;
    prepare_directory(&cache_directory)?;

    let data_path = path_as_utf8(&data_directory)?;
    let cache_path = path_as_utf8(&cache_directory)?;

    Ok(NetworkSession::new(Some(data_path), Some(cache_path)))
}

fn prepare_directory(path: &PathBuf) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| {
        format!("No se pudo preparar {}: {error}", path.display())
    })
}

fn path_as_utf8(path: &PathBuf) -> Result<&str, String> {
    path.to_str().ok_or_else(|| {
        format!("La ruta del perfil no se puede representar como UTF-8: {}", path.display())
    })
}

use webkit6::gtk::glib;
