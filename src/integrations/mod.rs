//! External integrations — editor, git, macOS, and shell.

pub mod editor;
pub mod git;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod shell;
