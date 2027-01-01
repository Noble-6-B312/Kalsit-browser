use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use webkit6::gtk::glib;

use crate::navigation::SearchProvider;
use crate::profile;

const MAX_SETTINGS_BYTES: u64 = 16 * 1024;
const SETTINGS_GROUP: &str = "search";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    System,
    Light,
    Dark,
}

impl ColorScheme {
    fn from_setting(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }

    pub fn as_setting(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}
static SETTINGS_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSettings {
    pub search_provider: SearchProvider,
    pub start_background: String,
    pub color_scheme: ColorScheme,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_provider: SearchProvider::duckduckgo(),
            start_background: "castle".to_string(),
            color_scheme: ColorScheme::System,
        }
    }
}

fn valid_start_background(value: &str) -> bool {
    if matches!(
        value,
        "castle" | "aurora" | "dusk" | "forest" | "ocean" | "night"
    ) {
        return true;
    }
    rhovian_browser::start_backgrounds::list()
        .map(|items| items.iter().any(|item| item.id == value))
        .unwrap_or(false)
}

impl BrowserSettings {
    /// Load settings from the user's XDG configuration directory.
    /// A missing file uses defaults; invalid files are reported to the caller.
    pub fn load() -> Result<Self, String> {
        let path = profile::settings_path()?;
        Self::load_from_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error.to_string()),
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err("La configuración no es un archivo regular seguro.".to_string());
        }
        if metadata.len() > MAX_SETTINGS_BYTES {
            return Err("El archivo de configuración supera 16 KiB.".to_string());
        }

        let file = fs::File::open(path).map_err(|error| error.to_string())?;
        let opened_metadata = file.metadata().map_err(|error| error.to_string())?;
        if !opened_metadata.is_file() || opened_metadata.len() > MAX_SETTINGS_BYTES {
            return Err("El archivo de configuración no es regular o supera 16 KiB.".to_string());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if metadata.dev() != opened_metadata.dev() || metadata.ino() != opened_metadata.ino() {
                return Err("El archivo de configuración cambió durante su apertura.".to_string());
            }
        }

        let mut bytes = Vec::with_capacity(opened_metadata.len() as usize);
        file.take(MAX_SETTINGS_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Err("El archivo de configuración supera 16 KiB.".to_string());
        }
        let contents = String::from_utf8(bytes)
            .map_err(|error| format!("La configuración no es UTF-8 válido: {error}"))?;
        let key_file = glib::KeyFile::new();
        key_file
            .load_from_data(&contents, glib::KeyFileFlags::NONE)
            .map_err(|error| error.to_string())?;

        let id = key_file
            .string(SETTINGS_GROUP, "provider-id")
            .map_err(|error| error.to_string())?;
        let name = key_file
            .string(SETTINGS_GROUP, "provider-name")
            .map_err(|error| error.to_string())?;
        let template = key_file
            .string(SETTINGS_GROUP, "provider-template")
            .map_err(|error| error.to_string())?;
        let provider = SearchProvider::new(id, name, template);
        // Older settings files predate start-page backgrounds.
        let start_background = key_file
            .string(SETTINGS_GROUP, "start-background")
            .map(|value| value.to_string())
            .unwrap_or_else(|_| "castle".to_string());
        if !valid_start_background(start_background.as_str()) {
            return Err("El fondo de inicio guardado no existe o no es válido.".to_string());
        }
        // Older settings files predate the color-scheme preference.
        let color_scheme_value = key_file.string(SETTINGS_GROUP, "color-scheme");
        let color_scheme = match color_scheme_value {
            Ok(value) => ColorScheme::from_setting(value.as_str())
                .ok_or_else(|| "El modo de color guardado no es válido.".to_string())?,
            Err(_) => ColorScheme::System,
        };

        provider
            .build_search_url("validation")
            .map_err(|error| error.to_string())?;

        Ok(Self {
            search_provider: provider,
            start_background,
            color_scheme,
        })
    }

    pub fn save(&self) -> Result<(), String> {
        let path = profile::settings_path()?;
        self.save_to_path(&path)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        self.search_provider
            .build_search_url("validation")
            .map_err(|error| error.to_string())?;
        if !valid_start_background(self.start_background.as_str()) {
            return Err("El fondo de inicio no existe o no es válido.".to_string());
        }

        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(
                    "Se rechazó reemplazar una ruta de configuración no regular.".to_string(),
                );
            }
            Ok(_) => {
                // Preserve malformed or newer settings instead of silently
                // replacing them when the user changes only the search engine.
                Self::load_from_path(path).map_err(|error| {
                    format!("La configuración existente no se pudo validar y se conserva sin sobrescribirla: {error}")
                })?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }

        let key_file = glib::KeyFile::new();
        key_file.set_string(SETTINGS_GROUP, "provider-id", &self.search_provider.id);
        key_file.set_string(SETTINGS_GROUP, "provider-name", &self.search_provider.name);
        key_file.set_string(
            SETTINGS_GROUP,
            "provider-template",
            &self.search_provider.template,
        );
        key_file.set_string(SETTINGS_GROUP, "start-background", &self.start_background);
        key_file.set_string(
            SETTINGS_GROUP,
            "color-scheme",
            self.color_scheme.as_setting(),
        );
        write_settings_atomically(path, key_file.to_data().as_bytes())
    }
}

fn write_settings_atomically(path: &Path, contents: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "La configuración no tiene directorio padre.".to_string())?;
    let filename = path
        .file_name()
        .ok_or_else(|| "La configuración no tiene nombre de archivo.".to_string())?;
    let mut temporary = None;

    for _ in 0..32 {
        let sequence = SETTINGS_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut temporary_name = filename.to_os_string();
        temporary_name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let candidate = parent.join(temporary_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }

    let (temporary_path, mut file) = temporary.ok_or_else(|| {
        "No se pudo reservar un archivo temporal para la configuración.".to_string()
    })?;

    let write_result = (|| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|error| error.to_string())?;
        }
        file.write_all(contents)
            .map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        drop(file);
        fs::rename(&temporary_path, path).map_err(|error| error.to_string())?;
        if let Ok(directory) = OpenOptions::new().read(true).open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    write_result
}

#[cfg(test)]
mod tests {
    use super::BrowserSettings;
    use crate::navigation::SearchProvider;
    use std::path::PathBuf;

    fn temporary_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "caldris-settings-{}-{:?}.ini",
            std::process::id(),
            std::thread::current().id()
        ))
    }

    #[test]
    fn missing_file_uses_default_provider() {
        let path = temporary_path();
        let _ = std::fs::remove_file(&path);

        let settings = BrowserSettings::load_from_path(&path).unwrap();
        assert_eq!(settings, BrowserSettings::default());
    }

    #[test]
    fn custom_provider_round_trips_through_key_file() {
        let path = temporary_path();
        let settings = BrowserSettings {
            search_provider: SearchProvider::new(
                "custom",
                "Example Search",
                "https://search.example/find?q=%s",
            ),
            start_background: "forest".to_string(),
            color_scheme: super::ColorScheme::Dark,
        };

        settings.save_to_path(&path).unwrap();
        let loaded = BrowserSettings::load_from_path(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded, settings);
    }

    #[test]
    fn legacy_settings_without_background_default_to_castle() {
        let path = temporary_path();
        std::fs::write(
            &path,
            "[search]\nprovider-id=duckduckgo\nprovider-name=DuckDuckGo\nprovider-template=https://duckduckgo.com/?q=%s\n",
        ).unwrap();

        let loaded = BrowserSettings::load_from_path(&path).unwrap();
        assert_eq!(loaded.start_background, "castle");
        assert_eq!(loaded.color_scheme, super::ColorScheme::System);
        assert_eq!(loaded.color_scheme, super::ColorScheme::System);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn invalid_persisted_color_scheme_is_rejected() {
        let path = temporary_path();
        std::fs::write(
            &path,
            "[search]\nprovider-id=duckduckgo\nprovider-name=DuckDuckGo\nprovider-template=https://duckduckgo.com/?q=%s\ncolor-scheme=neon\n",
        ).unwrap();

        assert!(BrowserSettings::load_from_path(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn invalid_background_is_rejected_on_save() {
        let path = temporary_path();
        let settings = BrowserSettings {
            start_background: "file:///etc/passwd".to_string(),
            ..Default::default()
        };

        assert!(settings.save_to_path(&path).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn malformed_configuration_is_reported() {
        let path = temporary_path();
        std::fs::write(&path, "[broken\\n").unwrap();

        assert!(BrowserSettings::load_from_path(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn refuses_to_overwrite_malformed_existing_configuration() {
        let path = temporary_path();
        let original = b"[broken\\n";
        std::fs::write(&path, original).unwrap();

        let replacement = BrowserSettings {
            search_provider: SearchProvider::new(
                "google",
                "Google",
                "https://www.google.com/search?q=%s",
            ),
            start_background: "aurora".to_string(),
            color_scheme: super::ColorScheme::System,
        };
        assert!(replacement.save_to_path(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn oversized_configuration_is_rejected() {
        let path = temporary_path();
        std::fs::write(&path, vec![b'x'; 16 * 1024 + 1]).unwrap();

        assert!(BrowserSettings::load_from_path(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(unix)]
    #[test]
    fn configuration_symlink_is_rejected_without_reading_target() {
        use std::os::unix::fs::symlink;

        let path = temporary_path();
        let target = temporary_path().with_extension("target");
        std::fs::write(&target, b"[search]").unwrap();
        symlink(&target, &path).unwrap();

        assert!(BrowserSettings::load_from_path(&path).is_err());

        let settings = BrowserSettings::default();
        assert!(settings.save_to_path(&path).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"[search]");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&target);
    }

    #[cfg(unix)]
    #[test]
    fn saved_configuration_has_private_file_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let path = temporary_path();
        BrowserSettings::default().save_to_path(&path).unwrap();

        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn invalid_persisted_provider_is_rejected() {
        let path = temporary_path();
        let invalid = BrowserSettings {
            search_provider: SearchProvider::new(
                "custom",
                "Insecure",
                "http://search.example/?q=%s",
            ),
            start_background: "aurora".to_string(),
            color_scheme: super::ColorScheme::System,
        };

        assert!(invalid.save_to_path(&path).is_err());
        assert!(!path.exists());
    }
}
