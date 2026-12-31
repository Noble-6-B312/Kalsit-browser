use std::fs;
use std::path::Path;

use webkit6::{NetworkSession, gtk::glib};

/// Create the persistent session used by all normal browser tabs.
///
/// Website data and cache are kept in separate XDG locations. Keeping these
/// paths explicit makes the profile boundary predictable and leaves room for
/// a future private context backed by an ephemeral NetworkSession.
/// Create an isolated, non-persistent session for private browsing.
/// WebKit keeps cookies and website storage only for the lifetime of this session.
pub fn create_ephemeral_session() -> NetworkSession {
    let session = NetworkSession::new_ephemeral();
    session.set_itp_enabled(true);
    session.set_persistent_credential_storage_enabled(false);
    session
}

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

    let session = NetworkSession::new(Some(data_path), Some(cache_path));

    // Make WebKit's tracking protection explicit on Linux instead of relying
    // on platform-dependent defaults.
    session.set_itp_enabled(true);

    // Do not persist HTTP authentication credentials behind the user's back.
    session.set_persistent_credential_storage_enabled(false);

    Ok(session)
}

fn prepare_directory(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => validate_profile_directory(path, &metadata)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(path)
                .map_err(|error| format!("No se pudo preparar {}: {error}", path.display()))?;
        }
        Err(error) => {
            return Err(format!(
                "No se pudo inspeccionar el directorio {}: {error}",
                path.display()
            ));
        }
    }

    let metadata = fs::symlink_metadata(path).map_err(|error| {
        format!(
            "No se pudo verificar el directorio {}: {error}",
            path.display()
        )
    })?;
    validate_profile_directory(path, &metadata)?;
    set_private_directory_permissions(path)
}

fn validate_profile_directory(path: &Path, metadata: &fs::Metadata) -> Result<(), String> {
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "Se rechazó un enlace simbólico en el directorio del perfil: {}",
            path.display()
        ));
    }
    if !metadata.is_dir() {
        return Err(format!(
            "La ruta del perfil existe, pero no es un directorio: {}",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn set_private_directory_permissions(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|error| {
        format!(
            "No se pudieron restringir los permisos de {}: {error}",
            path.display()
        )
    })
}

#[cfg(not(unix))]
fn set_private_directory_permissions(_path: &Path) -> Result<(), String> {
    Ok(())
}

fn path_as_utf8(path: &Path) -> Result<&str, String> {
    path.to_str().ok_or_else(|| {
        format!(
            "La ruta del perfil no se puede representar como UTF-8: {}",
            path.display()
        )
    })
}

/// Prepare the private directory used for browser configuration.
pub fn settings_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_config_dir().join("rhovian-browser");
    prepare_directory(&directory)?;
    Ok(directory.join("settings.ini"))
}

/// Prepare the private directory used for download history.
pub fn download_history_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir().join("rhovian-browser");
    prepare_directory(&directory)?;
    Ok(directory.join("download-history.json"))
}

/// Prepare the private directory and return the persistent bookmark document path.
pub fn bookmarks_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir().join("rhovian-browser");
    prepare_directory(&directory)?;
    Ok(directory.join("bookmarks.json"))
}

/// Return the separate persistent store used by custom start-page shortcuts.
/// Private persistent history document in the application profile.
pub fn history_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir().join("rhovian-browser");
    prepare_directory(&directory)?;
    Ok(directory.join("history.json"))
}

pub fn start_shortcuts_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir().join("rhovian-browser");
    prepare_directory(&directory)?;
    Ok(directory.join("start-shortcuts.json"))
}

/// Prepare the private directory containing user-imported start-page images.
pub fn start_backgrounds_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("start-backgrounds");
    prepare_directory(&directory)?;
    Ok(directory)
}

/// Prepare the private directory holding verified, decompressed translation model files.
pub fn translation_models_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("translation")
        .join("models");
    prepare_directory(&directory)?;
    Ok(directory)
}

/// Prepare the private directory used for verified local threat-feed snapshots.
pub fn threat_cache_paths() -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
    let directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("threats");
    prepare_directory(&directory)?;

    Ok((directory.join("primary.json"), directory.join("state.json")))
}

/// Prepare the private directory and return the persistent permission document path.
pub fn permission_store_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("permissions");
    prepare_directory(&directory)?;
    Ok(directory.join("permissions.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn temporary_directory() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "caldris-profile-test-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("temporary directory created");
        path
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_profile_directory_without_changing_target_permissions() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let root = temporary_directory();
        let target = root.join("target");
        let link = root.join("profile");
        fs::create_dir(&target).expect("target directory created");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755))
            .expect("target permissions set");
        symlink(&target, &link).expect("profile symlink created");

        let result = prepare_directory(&link);

        assert!(result.is_err());
        assert_eq!(
            fs::metadata(&target)
                .expect("target metadata")
                .permissions()
                .mode()
                & 0o777,
            0o755
        );
        fs::remove_dir_all(root).expect("temporary directory removed");
    }

    #[test]
    fn rejects_file_instead_of_profile_directory() {
        let root = temporary_directory();
        let file = root.join("profile");
        fs::write(&file, b"not a directory").expect("file created");

        assert!(prepare_directory(&file).is_err());

        fs::remove_dir_all(root).expect("temporary directory removed");
    }
}

/// Prepare the private directory and return the separate site-protection preferences path.
pub fn site_protection_store_path() -> Result<std::path::PathBuf, String> {
    let directory = glib::user_data_dir()
        .join("rhovian-browser")
        .join("site-protection");
    prepare_directory(&directory)?;
    Ok(directory.join("preferences.json"))
}
