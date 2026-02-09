//! Git integration — repository info and per-file status via libgit2.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use git2::{Repository, StatusOptions};

use crate::core::entry::GitStatus;

/// Summary information about a git repository.
#[derive(Debug, Clone)]
pub struct GitInfo {
    /// Current branch name (None if detached HEAD).
    pub branch: Option<String>,
    /// Whether the path is inside a git repository.
    pub is_repo: bool,
    /// Root directory of the repository worktree.
    pub repo_root: Option<PathBuf>,
}

/// Get git repository information for a given path.
/// Returns a GitInfo with is_repo=false if the path is not in a git repo.
pub fn get_git_info(path: &Path) -> GitInfo {
    let repo = match Repository::discover(path) {
        Ok(repo) => repo,
        Err(_) => {
            return GitInfo {
                branch: None,
                is_repo: false,
                repo_root: None,
            };
        }
    };

    let branch = repo
        .head()
        .ok()
        .and_then(|head| head.shorthand().map(String::from));

    let repo_root = repo.workdir().map(Path::to_path_buf);

    GitInfo {
        branch,
        is_repo: true,
        repo_root,
    }
}

/// Get the git status of a single file relative to the repository root.
pub fn get_file_git_status(repo_root: &Path, file_path: &Path) -> Option<GitStatus> {
    let repo = Repository::open(repo_root).ok()?;
    let relative = file_path.strip_prefix(repo_root).ok()?;

    let status = repo.status_file(relative).ok()?;
    Some(map_git_status(status))
}

/// Get git statuses for all files in a directory (batch operation).
/// Returns a map from absolute file paths to their git status.
/// Returns an empty map if the directory is not in a git repo.
pub fn get_directory_git_statuses(dir: &Path) -> HashMap<PathBuf, GitStatus> {
    let mut result = HashMap::new();

    let repo = match Repository::discover(dir) {
        Ok(repo) => repo,
        Err(_) => return result,
    };

    let workdir = match repo.workdir() {
        Some(wd) => wd.to_path_buf(),
        None => return result, // bare repo
    };

    let relative_dir = match dir.strip_prefix(&workdir) {
        Ok(rel) => rel,
        Err(_) => return result,
    };

    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(false)
        .include_ignored(false);

    // Scope the status query to the requested directory.
    let pathspec = format!("{}/*", relative_dir.display());
    if !relative_dir.as_os_str().is_empty() {
        opts.pathspec(&pathspec);
    }

    let statuses = match repo.statuses(Some(&mut opts)) {
        Ok(s) => s,
        Err(_) => return result,
    };

    for entry in statuses.iter() {
        if let Some(path_str) = entry.path() {
            let abs_path = workdir.join(path_str);
            let status = map_git_status(entry.status());
            result.insert(abs_path, status);
        }
    }

    result
}

/// Map git2 status flags to our GitStatus enum.
fn map_git_status(status: git2::Status) -> GitStatus {
    if status.is_conflicted() {
        // Conflicted files show as Modified (closest semantic match).
        return GitStatus::Modified;
    }
    if status.intersects(
        git2::Status::INDEX_NEW
            | git2::Status::INDEX_MODIFIED
            | git2::Status::INDEX_DELETED
            | git2::Status::INDEX_RENAMED
            | git2::Status::INDEX_TYPECHANGE,
    ) {
        return GitStatus::Added; // staged
    }
    if status.contains(git2::Status::WT_NEW) {
        return GitStatus::Untracked;
    }
    if status.contains(git2::Status::WT_MODIFIED) || status.contains(git2::Status::WT_TYPECHANGE) {
        return GitStatus::Modified;
    }
    if status.contains(git2::Status::WT_DELETED) {
        return GitStatus::Deleted;
    }
    if status.contains(git2::Status::WT_RENAMED) {
        return GitStatus::Renamed;
    }
    if status.contains(git2::Status::IGNORED) {
        return GitStatus::Ignored;
    }
    GitStatus::Clean
}
