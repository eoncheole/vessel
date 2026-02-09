//! Shell integration — spawn subshell and process suspension.

use std::env;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

/// Spawn an interactive shell in the given directory.
/// Blocks until the shell exits. The caller should restore terminal state
/// (raw mode, alternate screen) after this returns.
pub fn spawn_shell(dir: &Path) -> Result<()> {
    let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());

    Command::new(&shell)
        .current_dir(dir)
        .status()
        .with_context(|| format!("Failed to spawn shell '{shell}'"))?;
    Ok(())
}

/// Suspend the current process by sending SIGTSTP (like Ctrl+Z in vim).
/// The caller must restore terminal state (raw mode, alternate screen)
/// when the process is resumed via SIGCONT.
#[cfg(unix)]
pub fn suspend_process() {
    unsafe {
        libc::raise(libc::SIGTSTP);
    }
}

#[cfg(not(unix))]
pub fn suspend_process() {
    // No-op on non-Unix platforms.
}
