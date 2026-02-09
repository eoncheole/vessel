//! Safe file deletion using macOS trash, with undo support.

use std::path::PathBuf;

/// Record of a trashed item for potential undo.
#[derive(Debug, Clone)]
pub struct TrashRecord {
    /// Original path of the trashed item.
    pub original_path: PathBuf,
    /// Name of the item.
    pub name: String,
}

/// Maximum number of trash operations to keep in history.
const MAX_HISTORY: usize = 100;

/// Trash manager that wraps the trash crate with undo support.
#[derive(Debug, Default)]
pub struct TrashManager {
    /// History of recent trash operations for undo.
    history: Vec<Vec<TrashRecord>>,
}

impl TrashManager {
    /// Create a new trash manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Move files to the system trash.
    pub fn trash_files(&mut self, paths: &[PathBuf]) -> anyhow::Result<()> {
        let mut records = Vec::with_capacity(paths.len());

        for path in paths {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();

            trash::delete(path)?;

            records.push(TrashRecord {
                original_path: path.clone(),
                name,
            });
        }

        self.history.push(records);

        // Trim history to bounded size.
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }

        Ok(())
    }

    /// Undo the most recent trash operation.
    /// Returns the records of trashed items (actual restore is platform-dependent).
    pub fn undo_last(&mut self) -> anyhow::Result<Option<Vec<TrashRecord>>> {
        Ok(self.history.pop())
    }

    /// Check whether there are any operations to undo.
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }
}
