//! Navigation history with back/forward stacks.

use std::path::PathBuf;

/// Tracks directory navigation history for back/forward movement.
#[derive(Debug, Default)]
pub struct NavigationHistory {
    back_stack: Vec<PathBuf>,
    forward_stack: Vec<PathBuf>,
}

impl NavigationHistory {
    /// Create a new empty history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Push a directory onto the history when navigating forward.
    /// Clears the forward stack.
    pub fn push(&mut self, path: PathBuf) {
        self.back_stack.push(path);
        self.forward_stack.clear();
    }

    /// Go back to the previous directory.
    pub fn go_back(&mut self, current: PathBuf) -> Option<PathBuf> {
        if let Some(prev) = self.back_stack.pop() {
            self.forward_stack.push(current);
            Some(prev)
        } else {
            None
        }
    }

    /// Go forward to the next directory.
    pub fn go_forward(&mut self, current: PathBuf) -> Option<PathBuf> {
        if let Some(next) = self.forward_stack.pop() {
            self.back_stack.push(current);
            Some(next)
        } else {
            None
        }
    }

    /// Check if back navigation is possible.
    pub fn can_go_back(&self) -> bool {
        !self.back_stack.is_empty()
    }

    /// Check if forward navigation is possible.
    pub fn can_go_forward(&self) -> bool {
        !self.forward_stack.is_empty()
    }
}
