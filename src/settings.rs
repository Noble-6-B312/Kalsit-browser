use std::fs;
use std::path::{Path, PathBuf};

use webkit6::gtk::glib;

use crate::navigation::SearchProvider;

const CONFIG_DIRECTORY: &str = "rhovian-browser";
const CONFIG_FILE: &str = "settings.ini";
const SETTINGS_GROUP: &str = "search";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSettings {
    pub search_provider: SearchProvider,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_provider: SearchProvider::duckduckgo(),
        }
    }
}

impl BrowserSettings {
    /// Load settings from the user's XDG configuration directory.
    /// A missing file uses defaults; invalid files are reported to the caller.
    pub fn load() -> Result<Self, String> {
        Self::load_from_path(&config_path())
    }

    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        match path.try_exists() {
            Ok(true) => {}
            Ok(false) => return Ok(Self::default()),
            Err(error) => return Err(error.to_string()),
        }

        let key_file = glib::KeyFile::new();
        key_file
            .load_from_file(path, glib::KeyFileFlags::NONE)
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

        provider
            .build_search_url("validation")
            .map_err(|error| error.to_string())?;

        Ok(Self {
            search_provider: provider,
        })
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to_path(&config_path())
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        self.search_provider
            .build_search_url("validation")
            .map_err(|error| error.to_string())?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }

        let key_file = glib::KeyFile::new();
        key_file.set_string(SETTINGS_GROUP, "provider-id", &self.search_provider.id);
        key_file.set_string(SETTINGS_GROUP, "provider-name", &self.search_provider.name);
        key_file.set_string(
            SETTINGS_GROUP,
            "provider-template",
            &self.search_provider.template,
        );
        key_file
            .save_to_file(path)
            .map_err(|error| error.to_string())
    }
}

fn config_path() -> PathBuf {
    glib::user_config_dir()
        .join(CONFIG_DIRECTORY)
        .join(CONFIG_FILE)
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
        };

        settings.save_to_path(&path).unwrap();
        let loaded = BrowserSettings::load_from_path(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded, settings);
    }

    #[test]
    fn malformed_configuration_is_reported() {
        let path = temporary_path();
        std::fs::write(&path, "[broken\\n").unwrap();

        assert!(BrowserSettings::load_from_path(&path).is_err());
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
        };

        assert!(invalid.save_to_path(&path).is_err());
        assert!(!path.exists());
    }
}
