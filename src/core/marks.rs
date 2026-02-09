//! Bookmark registers ('a'-'z') for quick directory access.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Bookmark marks mapped to directory paths.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Marks {
    registers: HashMap<char, PathBuf>,
}

impl Marks {
    /// Create a new empty marks register.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a mark for the given register character.
    /// Only lowercase 'a'-'z' are valid.
    pub fn set(&mut self, register: char, path: PathBuf) -> anyhow::Result<()> {
        if !register.is_ascii_lowercase() {
            anyhow::bail!("Mark register must be a-z, got '{}'", register);
        }
        self.registers.insert(register, path);
        Ok(())
    }

    /// Get the path for a given mark register.
    pub fn get(&self, register: char) -> Option<&PathBuf> {
        self.registers.get(&register)
    }

    /// Remove a mark.
    pub fn remove(&mut self, register: char) {
        self.registers.remove(&register);
    }

    /// List all active marks.
    pub fn list(&self) -> Vec<(char, &PathBuf)> {
        let mut marks: Vec<_> = self.registers.iter().map(|(&c, p)| (c, p)).collect();
        marks.sort_by_key(|(c, _)| *c);
        marks
    }

    /// Save marks to a JSON file.
    pub fn save(&self, config_path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self)?;
        std::fs::write(config_path, json)?;
        Ok(())
    }

    /// Load marks from a JSON file.
    pub fn load(config_path: &Path) -> anyhow::Result<Self> {
        if !config_path.exists() {
            return Ok(Self::new());
        }
        let contents = std::fs::read_to_string(config_path)?;
        let marks: Self = serde_json::from_str(&contents)?;
        Ok(marks)
    }

    /// Default marks file path.
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("vessel")
            .join("marks.json")
    }
}
