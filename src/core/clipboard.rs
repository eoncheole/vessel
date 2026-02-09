//! Clipboard with yank ring for file operations.

use std::path::PathBuf;

/// The type of clipboard operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOperation {
    Copy,
    Cut,
}

/// A single clipboard entry.
#[derive(Debug, Clone)]
pub struct ClipboardEntry {
    pub paths: Vec<PathBuf>,
    pub operation: ClipboardOperation,
}

/// Clipboard with a yank ring (history of clipboard entries).
#[derive(Debug, Default)]
pub struct Clipboard {
    /// The yank ring — most recent entry is last.
    ring: Vec<ClipboardEntry>,
    /// Maximum number of entries to keep.
    max_size: usize,
}

impl Clipboard {
    /// Create a new clipboard with default ring size.
    pub fn new() -> Self {
        Self {
            ring: Vec::new(),
            max_size: 10,
        }
    }

    /// Yank (copy) paths to the clipboard.
    pub fn yank(&mut self, paths: Vec<PathBuf>, operation: ClipboardOperation) {
        self.ring.push(ClipboardEntry { paths, operation });
        if self.ring.len() > self.max_size {
            self.ring.remove(0);
        }
    }

    /// Get the most recent clipboard entry.
    pub fn current(&self) -> Option<&ClipboardEntry> {
        self.ring.last()
    }

    /// Cycle through the yank ring, making the previous entry the current one.
    /// Returns the new current entry, if any.
    pub fn cycle_ring(&mut self) -> Option<&ClipboardEntry> {
        if self.ring.len() < 2 {
            return self.ring.last();
        }
        // Rotate: move last element to the front.
        let last = self.ring.pop().unwrap();
        self.ring.insert(0, last);
        self.ring.last()
    }

    /// Clear the clipboard.
    pub fn clear(&mut self) {
        self.ring.clear();
    }

    /// Check if the clipboard is empty.
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    /// Number of entries in the yank ring.
    pub fn ring_len(&self) -> usize {
        self.ring.len()
    }
}
