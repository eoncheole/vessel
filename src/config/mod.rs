//! Configuration loading from TOML files.

pub mod icons;
pub mod keymap;
pub mod theme;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use self::keymap::KeyMap;
use self::theme::Theme;

/// Application configuration.
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default = "default_panel_ratio")]
    pub panel_ratio: f32,
    #[serde(default)]
    pub keybindings: std::collections::HashMap<String, String>,
    #[serde(skip)]
    pub keymap: KeyMap,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeneralConfig {
    #[serde(default)]
    pub show_hidden: bool,
    #[serde(default = "default_sort")]
    pub default_sort: String,
    #[serde(default = "default_view")]
    pub default_view: String,
    #[serde(default = "default_true")]
    pub preview_enabled: bool,
    #[serde(default = "default_true")]
    pub confirm_delete: bool,
    #[serde(default)]
    pub editor: Option<String>,
    #[serde(default)]
    pub start_directory: Option<PathBuf>,
}

fn default_true() -> bool { true }
fn default_panel_ratio() -> f32 { 0.5 }
fn default_sort() -> String { "name".to_string() }
fn default_view() -> String { "detail".to_string() }

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            show_hidden: false,
            default_sort: default_sort(),
            default_view: default_view(),
            preview_enabled: true,
            confirm_delete: true,
            editor: None,
            start_directory: None,
        }
    }
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let mut config = Self::default();
        let global_path = Self::global_config_path();
        if global_path.exists() {
            let contents = std::fs::read_to_string(&global_path)?;
            config = toml::from_str(&contents)?;
        }
        if let Some(local_path) = Self::find_local_config() {
            let contents = std::fs::read_to_string(&local_path)?;
            let local: Config = toml::from_str(&contents)?;
            config.merge_local(local);
        }
        config.keymap = KeyMap::default_normal();
        if !config.keybindings.is_empty() {
            config.keymap.apply_overrides(&config.keybindings);
        }
        Ok(config)
    }

    pub fn global_config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("vessel")
            .join("config.toml")
    }

    pub fn find_local_config() -> Option<PathBuf> {
        let mut dir = std::env::current_dir().ok()?;
        loop {
            let candidate = dir.join(".vessel.toml");
            if candidate.exists() {
                return Some(candidate);
            }
            if !dir.pop() {
                return None;
            }
        }
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let contents = toml::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn merge_local(&mut self, local: Config) {
        self.general = local.general;
        self.panel_ratio = local.panel_ratio;
        for (key, action) in local.keybindings {
            self.keybindings.insert(key, action);
        }
    }

    pub fn show_hidden(&self) -> bool { self.general.show_hidden }
    pub fn show_preview(&self) -> bool { self.general.preview_enabled }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            theme: Theme::default(),
            panel_ratio: 0.5,
            keybindings: std::collections::HashMap::new(),
            keymap: KeyMap::default_normal(),
        }
    }
}
