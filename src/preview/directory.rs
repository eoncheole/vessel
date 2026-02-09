//! Directory tree preview — shows 2-level deep tree with entry counts.

use std::fs;
use std::path::Path;

use super::{PreviewContent, PreviewProvider};

/// Directory tree preview provider.
#[derive(Debug, Default)]
pub struct DirectoryPreview;

/// Maximum total entries to display before truncating.
const MAX_ENTRIES: usize = 100;

/// Format a byte size into a human-readable string.
fn human_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// Read and sort entries from a directory. Directories first, then files, alphabetical.
fn read_sorted_entries(path: &Path) -> Vec<(String, bool, u64)> {
    let entries: Vec<_> = match fs::read_dir(path) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                let meta = e.metadata().ok()?;
                let is_dir = meta.is_dir();
                let size = if is_dir { 0 } else { meta.len() };
                Some((name, is_dir, size))
            })
            .collect(),
        Err(_) => Vec::new(),
    };

    let mut dirs: Vec<_> = entries.iter().filter(|(_, d, _)| *d).cloned().collect();
    let mut files: Vec<_> = entries.iter().filter(|(_, d, _)| !*d).cloned().collect();

    dirs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

    dirs.extend(files);
    dirs
}

/// Icon for a directory or file entry.
fn entry_icon(name: &str, is_dir: bool) -> &'static str {
    if is_dir {
        return "\u{f115} "; //
    }
    // Simple extension-based icon mapping
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "rs" => "\u{e7a8} ",    //
        "py" => "\u{e73c} ",    //
        "js" => "\u{e74e} ",    //
        "ts" => "\u{e628} ",    //
        "go" => "\u{e626} ",    //
        "rb" => "\u{e739} ",    //
        "md" => "\u{e73e} ",    //
        "toml" | "yaml" | "yml" | "json" => "\u{e615} ", //
        "lock" => "\u{f023} ",  //
        "gitignore" | "git" => "\u{e702} ", //
        _ => "\u{f15b} ",       //
    }
}

impl PreviewProvider for DirectoryPreview {
    fn name(&self) -> &str {
        "directory"
    }

    fn can_preview(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent> {
        let top_entries = read_sorted_entries(path);

        let mut lines: Vec<String> = Vec::new();
        let mut total_files: usize = 0;
        let mut total_dirs: usize = 0;
        let mut total_size: u64 = 0;
        let entry_count = top_entries.len();

        for (i, (name, is_dir, size)) in top_entries.iter().enumerate() {
            if lines.len() >= MAX_ENTRIES {
                lines.push(format!(
                    "    ... and {} more entries",
                    entry_count - MAX_ENTRIES
                ));
                break;
            }

            let is_last = i == entry_count - 1;
            let connector = if is_last { "\u{2514}\u{2500}\u{2500}" } else { "\u{251c}\u{2500}\u{2500}" }; // └── or ├──
            let icon = entry_icon(&name, *is_dir);

            if *is_dir {
                total_dirs += 1;
                lines.push(format!("{} {}{}/", connector, icon, name));

                // Second level — show children of subdirectories
                let sub_path = path.join(&name);
                let sub_entries = read_sorted_entries(&sub_path);
                let sub_count = sub_entries.len();
                let vertical = if is_last { "    " } else { "\u{2502}   " }; // │    or (space)

                for (j, (sub_name, sub_is_dir, sub_size)) in sub_entries.iter().enumerate() {
                    if lines.len() >= MAX_ENTRIES {
                        lines.push(format!(
                            "{}    ... and {} more",
                            vertical,
                            sub_count - j
                        ));
                        break;
                    }

                    let sub_last = j == sub_count - 1;
                    let sub_connector = if sub_last { "\u{2514}\u{2500}\u{2500}" } else { "\u{251c}\u{2500}\u{2500}" };
                    let sub_icon = entry_icon(&sub_name, *sub_is_dir);

                    if *sub_is_dir {
                        lines.push(format!("{}{} {}{}/", vertical, sub_connector, sub_icon, sub_name));
                    } else {
                        lines.push(format!(
                            "{}{} {}{}  ({})",
                            vertical,
                            sub_connector,
                            sub_icon,
                            sub_name,
                            human_size(*sub_size)
                        ));
                    }
                }
            } else {
                total_files += 1;
                total_size += size;
                lines.push(format!(
                    "{} {}{}  ({})",
                    connector,
                    icon,
                    name,
                    human_size(*size)
                ));
            }
        }

        // Summary line
        lines.push(String::new());
        lines.push(format!(
            "{} files, {} directories, {} total",
            total_files,
            total_dirs,
            human_size(total_size)
        ));

        Ok(PreviewContent::DirectoryListing(lines))
    }
}
