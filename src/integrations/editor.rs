//! Editor integration — open files in $EDITOR / Neovim.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

/// Editor integration for opening files in external editors.
pub struct EditorIntegration;

impl EditorIntegration {
    /// Open a file in the user's preferred editor.
    /// Checks $VISUAL, then $EDITOR, then falls back to "nvim".
    pub fn open_file(path: &Path) -> Result<()> {
        let editor = detect_editor();
        Command::new(&editor)
            .arg(path)
            .status()
            .with_context(|| format!("Failed to open editor '{editor}'"))?;
        Ok(())
    }

    /// Open a file at a specific line number.
    /// For nvim/vim, uses the +N syntax. Other editors just open the file.
    pub fn open_file_at_line(path: &Path, line: usize) -> Result<()> {
        let editor = detect_editor();
        let mut cmd = Command::new(&editor);

        if is_vim_like(&editor) {
            cmd.arg(format!("+{line}"));
        }

        cmd.arg(path)
            .status()
            .with_context(|| format!("Failed to open editor '{editor}'"))?;
        Ok(())
    }

    /// Open multiple files in the editor.
    /// For nvim, uses -p to open files in tabs.
    pub fn open_files(paths: &[PathBuf]) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }

        let editor = detect_editor();
        let mut cmd = Command::new(&editor);

        if is_vim_like(&editor) {
            cmd.arg("-p");
        }

        for path in paths {
            cmd.arg(path);
        }

        cmd.status()
            .with_context(|| format!("Failed to open editor '{editor}'"))?;
        Ok(())
    }

    /// Check if vessel is running inside a Neovim :terminal buffer.
    /// Neovim sets the NVIM environment variable in its terminal buffers.
    pub fn is_inside_nvim() -> bool {
        env::var("NVIM").is_ok()
    }

    /// Open a file in the parent Neovim instance (when running inside :terminal).
    /// Uses --server and --remote to send the file to the existing nvim.
    pub fn open_in_parent_nvim(path: &Path) -> Result<()> {
        let nvim_addr = env::var("NVIM")
            .context("Not running inside a Neovim terminal (NVIM env var not set)")?;

        Command::new("nvim")
            .arg("--server")
            .arg(&nvim_addr)
            .arg("--remote")
            .arg(path)
            .status()
            .context("Failed to open file in parent Neovim instance")?;
        Ok(())
    }
}

/// Detect the user's preferred editor from environment variables.
/// Priority: $VISUAL -> $EDITOR -> "nvim"
fn detect_editor() -> String {
    env::var("VISUAL")
        .or_else(|_| env::var("EDITOR"))
        .unwrap_or_else(|_| "nvim".to_string())
}

/// Check if the editor command is vim-like (supports +N and -p flags).
fn is_vim_like(editor: &str) -> bool {
    let base = Path::new(editor)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(editor);
    matches!(base, "nvim" | "vim" | "vi" | "neovim")
}
