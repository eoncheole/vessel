//! macOS system integration — Finder, Quick Look, clipboard.
//!
//! This module is only compiled on macOS (`#[cfg(target_os = "macos")]`).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};

/// macOS-specific system integrations.
pub struct MacOSIntegration;

impl MacOSIntegration {
    /// Reveal a file or directory in Finder.
    pub fn reveal_in_finder(path: &Path) -> Result<()> {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .status()
            .context("Failed to reveal in Finder")?;
        Ok(())
    }

    /// Open a file with its default application.
    pub fn open_with_default(path: &Path) -> Result<()> {
        Command::new("open")
            .arg(path)
            .status()
            .context("Failed to open with default application")?;
        Ok(())
    }

    /// Preview a file with Quick Look.
    pub fn quick_look(path: &Path) -> Result<()> {
        Command::new("qlmanage")
            .arg("-p")
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("Failed to launch Quick Look")?;
        Ok(())
    }

    /// Copy the absolute path of a file to the system clipboard.
    pub fn copy_path_to_clipboard(path: &Path) -> Result<()> {
        let path_str = path
            .canonicalize()
            .unwrap_or_else(|_| path.to_path_buf())
            .display()
            .to_string();

        let mut child = Command::new("pbcopy")
            .stdin(Stdio::piped())
            .spawn()
            .context("Failed to spawn pbcopy")?;

        if let Some(ref mut stdin) = child.stdin {
            stdin
                .write_all(path_str.as_bytes())
                .context("Failed to write to pbcopy stdin")?;
        }

        child.wait().context("pbcopy failed")?;
        Ok(())
    }
}
