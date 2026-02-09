//! File entry representation for directory listings.

use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Local};

use crate::config::icons;

/// Git status indicator for a file entry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum GitStatus {
    #[default]
    Untracked,
    Modified,
    Added,
    Deleted,
    Renamed,
    Ignored,
    Clean,
}

/// A single file or directory entry with associated metadata.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// Display name of the entry.
    pub name: String,
    /// Full canonical path.
    pub path: PathBuf,
    /// File size in bytes (0 for directories).
    pub size: u64,
    /// Whether this entry is a directory.
    pub is_dir: bool,
    /// Whether this entry is a symlink.
    pub is_symlink: bool,
    /// Whether the file is hidden (starts with '.').
    pub is_hidden: bool,
    /// Last modification time.
    pub modified: Option<DateTime<Local>>,
    /// Unix permissions (mode bits).
    pub permissions: Option<u32>,
    /// Git status of this file.
    pub git_status: GitStatus,
    /// Nerd Font icon for display.
    pub icon: &'static str,
    /// File extension (lowercased), if any.
    pub extension: Option<String>,
}

impl FileEntry {
    /// Create a new FileEntry from a path, reading metadata.
    pub fn from_path(path: PathBuf) -> anyhow::Result<Self> {
        // Use symlink_metadata first to detect symlinks without following them.
        let sym_meta = fs::symlink_metadata(&path)?;
        let is_symlink = sym_meta.file_type().is_symlink();

        // Follow symlinks for the actual metadata (size, is_dir, etc.).
        let meta = if is_symlink {
            fs::metadata(&path).unwrap_or(sym_meta.clone())
        } else {
            sym_meta.clone()
        };

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());

        let is_dir = meta.is_dir();
        let is_hidden = name.starts_with('.');
        let size = if is_dir { 0 } else { meta.len() };

        let modified = meta
            .modified()
            .ok()
            .map(|t| DateTime::<Local>::from(t));

        #[cfg(unix)]
        let permissions = {
            use std::os::unix::fs::PermissionsExt;
            Some(meta.permissions().mode())
        };
        #[cfg(not(unix))]
        let permissions = None;

        let extension = if is_dir {
            None
        } else {
            path.extension()
                .map(|e| e.to_string_lossy().to_lowercase())
        };

        // Detect if executable (unix only).
        #[cfg(unix)]
        let is_executable = permissions.map_or(false, |m| m & 0o111 != 0) && !is_dir;
        #[cfg(not(unix))]
        let is_executable = false;

        // Resolve icon using the unified icon_for_file function.
        let icon = icons::icon_for_file(
            &name,
            extension.as_deref(),
            is_dir,
            is_symlink,
            is_executable,
        );

        Ok(Self {
            name,
            path,
            size,
            is_dir,
            is_symlink,
            is_hidden,
            modified,
            permissions,
            git_status: GitStatus::default(),
            icon,
            extension,
        })
    }

    /// Return a human-readable size string (e.g. "4.2 KB").
    pub fn human_size(&self) -> String {
        const KB: u64 = 1024;
        const MB: u64 = 1024 * KB;
        const GB: u64 = 1024 * MB;
        const TB: u64 = 1024 * GB;

        if self.is_dir {
            return String::from("-");
        }

        match self.size {
            0 => String::from("0 B"),
            s if s < KB => format!("{s} B"),
            s if s < MB => format!("{:.1} KB", s as f64 / KB as f64),
            s if s < GB => format!("{:.1} MB", s as f64 / MB as f64),
            s if s < TB => format!("{:.1} GB", s as f64 / GB as f64),
            s => format!("{:.1} TB", s as f64 / TB as f64),
        }
    }

    /// Return the icon for this file type.
    pub fn resolve_icon(&self) -> &'static str {
        #[cfg(unix)]
        let is_executable = self.permissions.map_or(false, |m| m & 0o111 != 0) && !self.is_dir;
        #[cfg(not(unix))]
        let is_executable = false;

        icons::icon_for_file(
            &self.name,
            self.extension.as_deref(),
            self.is_dir,
            self.is_symlink,
            is_executable,
        )
    }
}
