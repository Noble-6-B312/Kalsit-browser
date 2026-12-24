use std::fs;
use std::path::Path;

use webkit6::{NetworkSession, gtk::glib};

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

fn prepare_directory(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| {
        format!("No se pudo preparar {}: {error}", path.display())
    })?;
    set_private_directory_permissions(path)
}

#[cfg(unix)]
fn set_private_directory_permissions(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|error| {
        format!("No se pudieron restringir los permisos de {}: {error}", path.display())
    })
}

#[cfg(not(unix))]
fn set_private_directory_permissions(_path: &Path) -> Result<(), String> {
    Ok(())
}

fn path_as_utf8(path: &Path) -> Result<&str, String> {
    path.to_str().ok_or_else(|| {
        format!("La ruta del perfil no se puede representar como UTF-8: {}", path.display())
    })
}

/// Prepare the private directory used for verified local threat-feed snapshots.
pub fn threat_cache_paths() -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
    let directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("threats");
    prepare_directory(&directory)?;

    Ok((
        directory.join("primary.json"),
        directory.join("state.json"),
    ))
}
