use std::fs;
use std::path::{Path, PathBuf};

use gtk::glib;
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
    /// Missing files use defaults; malformed or unreadable files are surfaced.
    pub fn load() -> Result<Self, glib::Error> {
        Self::load_from_path(&config_path())
    }

    pub fn load_or_default() -> Self {
        Self::load().unwrap_or_default()
    }

    pub fn load_from_path(path: &Path) -> Result<Self, glib::Error> {
        let key_file = glib::KeyFile::new();
        match key_file.load_from_file(path, glib::KeyFileFlags::NONE) {
            Ok(()) => {}
            Err(error) if error.matches(glib::FileError::Noent) => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        }

        let id = key_file.string(SETTINGS_GROUP, "provider-id")?;
        let name = key_file.string(SETTINGS_GROUP, "provider-name")?;
        let template = key_file.string(SETTINGS_GROUP, "provider-template")?;
        let provider = SearchProvider::new(id, name, template);

        // Validate persisted provider data before it can reach navigation.
        provider
            .build_search_url("validation")
            .map_err(|error| glib::Error::new(
                glib::KeyFileError::InvalidValue,
                &error.to_string(),
            ))?;

        Ok(Self {
            search_provider: provider,
        })
    }

    pub fn save(&self) -> Result<(), glib::Error> {
        self.save_to_path(&config_path())
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), glib::Error> {
        self.search_provider
            .build_search_url("validation")
            .map_err(|error| glib::Error::new(
                glib::KeyFileError::InvalidValue,
                &error.to_string(),
            ))?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| glib::Error::new(glib::FileError::from(error.kind()), &error.to_string()))?;
        }

        let key_file = glib::KeyFile::new();
        key_file.set_string(SETTINGS_GROUP, "provider-id", &self.search_provider.id);
        key_file.set_string(SETTINGS_GROUP, "provider-name", &self.search_provider.name);
        key_file.set_string(SETTINGS_GROUP, "provider-template", &self.search_provider.template);
        key_file.save_to_file(path)
    }
}

fn config_path() -> PathBuf {
    glib::user_config_dir()
        .join(CONFIG_DIRECTORY)
        .join(CONFIG_FILE)
}
