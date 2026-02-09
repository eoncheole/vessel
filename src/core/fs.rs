//! Async file system operations.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::entry::{FileEntry, GitStatus};
use super::sort::Sorter;

/// Read directory entries, respecting .gitignore and hidden file settings.
pub async fn read_directory(path: &Path, show_hidden: bool) -> anyhow::Result<Vec<FileEntry>> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || read_directory_sync(&path, show_hidden)).await?
}

/// Synchronous directory reading (run on blocking thread).
fn read_directory_sync(path: &Path, show_hidden: bool) -> anyhow::Result<Vec<FileEntry>> {
    let git_statuses = collect_git_statuses(path);

    let mut entries = Vec::new();

    for dir_entry in std::fs::read_dir(path)? {
        let dir_entry = match dir_entry {
            Ok(e) => e,
            Err(err) => {
                eprintln!("vessel: skipping entry: {err}");
                continue;
            }
        };

        let mut entry = match FileEntry::from_path(dir_entry.path()) {
            Ok(e) => e,
            Err(err) => {
                eprintln!("vessel: skipping entry: {err}");
                continue;
            }
        };

        if !show_hidden && entry.is_hidden {
            continue;
        }

        // Apply git status from batch query.
        if let Some(ref statuses) = git_statuses {
            if let Some(status) = statuses.get(&entry.name) {
                entry.git_status = status.clone();
            } else {
                entry.git_status = GitStatus::Clean;
            }
        }

        entries.push(entry);
    }

    // Sort: directories first, then natural name order.
    Sorter::default().sort(&mut entries);

    Ok(entries)
}

/// Batch-collect git statuses for all files in a directory.
fn collect_git_statuses(dir: &Path) -> Option<HashMap<String, GitStatus>> {
    let repo = git2::Repository::discover(dir).ok()?;
    let repo_root = repo.workdir()?;
    let statuses = repo.statuses(None).ok()?;

    let mut map = HashMap::new();

    for status_entry in statuses.iter() {
        let file_path = status_entry.path()?;
        let relative_to_root = Path::new(file_path);
        let full_path = repo_root.join(relative_to_root);

        if full_path.parent() == Some(dir) {
            // Direct child of this directory.
            let name = full_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            map.insert(name, convert_git_status(status_entry.status()));
        } else if let Ok(rel) = full_path.strip_prefix(dir) {
            // File inside a subdirectory — mark the subdirectory.
            if let Some(first) = rel.components().next() {
                let dir_name = first.as_os_str().to_string_lossy().to_string();
                let git_status = convert_git_status(status_entry.status());
                map.entry(dir_name)
                    .and_modify(|existing: &mut GitStatus| {
                        if *existing == GitStatus::Clean {
                            *existing = git_status.clone();
                        }
                    })
                    .or_insert(git_status);
            }
        }
    }

    Some(map)
}

fn convert_git_status(status: git2::Status) -> GitStatus {
    if status.is_index_new() || status.is_wt_new() {
        GitStatus::Added
    } else if status.is_index_modified() || status.is_wt_modified() {
        GitStatus::Modified
    } else if status.is_index_deleted() || status.is_wt_deleted() {
        GitStatus::Deleted
    } else if status.is_index_renamed() || status.is_wt_renamed() {
        GitStatus::Renamed
    } else if status.is_ignored() {
        GitStatus::Ignored
    } else {
        GitStatus::Untracked
    }
}

/// Copy files/directories to a destination.
pub async fn copy_items(sources: &[PathBuf], dest: &Path) -> anyhow::Result<()> {
    let sources = sources.to_vec();
    let dest = dest.to_path_buf();

    tokio::task::spawn_blocking(move || {
        for source in &sources {
            let file_name = source
                .file_name()
                .ok_or_else(|| anyhow::anyhow!("source has no file name"))?;
            let target = dest.join(file_name);

            if source.is_dir() {
                copy_dir_recursive(source, &target)?;
            } else {
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(source, &target)?;
            }
        }
        Ok(())
    })
    .await?
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Move files/directories to a destination.
pub async fn move_items(sources: &[PathBuf], dest: &Path) -> anyhow::Result<()> {
    let sources = sources.to_vec();
    let dest = dest.to_path_buf();

    tokio::task::spawn_blocking(move || {
        for source in &sources {
            let file_name = source
                .file_name()
                .ok_or_else(|| anyhow::anyhow!("source has no file name"))?;
            let target = dest.join(file_name);

            match std::fs::rename(source, &target) {
                Ok(()) => {}
                Err(err) if err.raw_os_error() == Some(libc::EXDEV) => {
                    // Cross-filesystem: copy then delete.
                    if source.is_dir() {
                        copy_dir_recursive(source, &target)?;
                        std::fs::remove_dir_all(source)?;
                    } else {
                        std::fs::copy(source, &target)?;
                        std::fs::remove_file(source)?;
                    }
                }
                Err(err) => return Err(err.into()),
            }
        }
        Ok(())
    })
    .await?
}

/// Delete files/directories permanently (bypasses trash).
pub async fn delete_items(paths: &[PathBuf]) -> anyhow::Result<()> {
    let paths = paths.to_vec();

    tokio::task::spawn_blocking(move || {
        for path in &paths {
            if path.is_dir() {
                std::fs::remove_dir_all(path)?;
            } else {
                std::fs::remove_file(path)?;
            }
        }
        Ok(())
    })
    .await?
}

/// Create a new directory at the given path.
pub async fn create_directory(path: &Path) -> anyhow::Result<()> {
    tokio::fs::create_dir_all(path).await?;
    Ok(())
}

/// Create a new empty file at the given path.
pub async fn create_file(path: &Path) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::File::create(path).await?;
    Ok(())
}

/// Rename a file or directory.
pub async fn rename(from: &Path, to: &Path) -> anyhow::Result<()> {
    tokio::fs::rename(from, to).await?;
    Ok(())
}

/// Calculate total size of a directory recursively.
pub async fn get_directory_size(path: &Path) -> anyhow::Result<u64> {
    let path = path.to_path_buf();

    tokio::task::spawn_blocking(move || {
        let mut total: u64 = 0;
        let walker = ignore::WalkBuilder::new(&path)
            .hidden(false)
            .git_ignore(false)
            .build();

        for entry in walker {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            if entry.file_type().is_some_and(|ft| ft.is_file()) {
                if let Ok(meta) = entry.metadata() {
                    total += meta.len();
                }
            }
        }

        Ok(total)
    })
    .await?
}
