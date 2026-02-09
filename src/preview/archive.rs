//! Archive contents preview (zip, tar.gz, tar.bz2, tar).

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use super::{PreviewContent, PreviewLine, PreviewProvider, StyledSpan};

/// Archive contents preview provider.
#[derive(Debug, Default)]
pub struct ArchivePreview;

const ARCHIVE_EXTENSIONS: &[&str] = &["zip", "tar", "gz", "bz2", "xz", "7z", "rar", "tgz"];

/// Maximum number of entries to display.
const MAX_ENTRIES: usize = 200;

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

/// List contents of a ZIP file.
fn preview_zip(path: &Path) -> anyhow::Result<PreviewContent> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut archive = zip::ZipArchive::new(reader)?;

    let mut lines: Vec<PreviewLine> = Vec::new();
    let mut total_compressed: u64 = 0;
    let mut total_uncompressed: u64 = 0;
    let file_count = archive.len();

    // Header
    let header_spans = vec![
        StyledSpan::colored("ZIP Archive", 129, 162, 190).with_bold(),
        StyledSpan::dim(format!(" ({} entries)", file_count)),
    ];
    lines.push(PreviewLine::styled(1, header_spans));
    lines.push(PreviewLine::plain(2, ""));

    // Column header
    let col_spans = vec![
        StyledSpan::dim(format!("{:<50} {:>10} {:>10}", "Name", "Size", "Compressed")),
    ];
    lines.push(PreviewLine::styled(3, col_spans));
    lines.push(PreviewLine::styled(
        4,
        vec![StyledSpan::dim("\u{2500}".repeat(72))],
    ));

    for i in 0..file_count.min(MAX_ENTRIES) {
        let entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let size = entry.size();
        let compressed = entry.compressed_size();

        total_compressed += compressed;
        total_uncompressed += size;

        let line_num = lines.len() + 1;
        let is_dir = name.ends_with('/');

        let name_span = if is_dir {
            StyledSpan::colored(
                format!("{:<50}", name),
                160, 190, 140, // green for dirs
            )
        } else {
            StyledSpan::plain(format!("{:<50}", name))
        };

        let spans = vec![
            name_span,
            StyledSpan::dim(format!(" {:>10}", human_size(size))),
            StyledSpan::dim(format!(" {:>10}", human_size(compressed))),
        ];
        lines.push(PreviewLine::styled(line_num, spans));
    }

    if file_count > MAX_ENTRIES {
        let line_num = lines.len() + 1;
        lines.push(PreviewLine::styled(
            line_num,
            vec![StyledSpan::dim(format!(
                "... and {} more entries",
                file_count - MAX_ENTRIES
            ))],
        ));
    }

    // Summary
    let line_num = lines.len() + 1;
    lines.push(PreviewLine::plain(line_num, ""));
    let line_num = lines.len() + 1;
    let summary_spans = vec![
        StyledSpan::dim("Total: "),
        StyledSpan::plain(human_size(total_uncompressed)),
        StyledSpan::dim(" -> "),
        StyledSpan::plain(human_size(total_compressed)),
        StyledSpan::dim(format!(
            " ({:.0}% compression)",
            if total_uncompressed > 0 {
                (1.0 - total_compressed as f64 / total_uncompressed as f64) * 100.0
            } else {
                0.0
            }
        )),
    ];
    lines.push(PreviewLine::styled(line_num, summary_spans));

    Ok(PreviewContent::StyledText(lines))
}

/// List contents of a tar (optionally gzipped) archive.
fn preview_tar_gz(path: &Path) -> anyhow::Result<PreviewContent> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let decoder = flate2::read::GzDecoder::new(reader);
    let mut archive = tar::Archive::new(decoder);

    preview_tar_entries(&mut archive, "tar.gz")
}

/// List contents of a plain tar archive.
fn preview_tar(path: &Path) -> anyhow::Result<PreviewContent> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut archive = tar::Archive::new(reader);

    preview_tar_entries(&mut archive, "tar")
}

/// Shared logic for listing tar archive entries.
fn preview_tar_entries<R: std::io::Read>(
    archive: &mut tar::Archive<R>,
    kind: &str,
) -> anyhow::Result<PreviewContent> {
    let mut lines: Vec<PreviewLine> = Vec::new();
    let mut total_size: u64 = 0;
    let mut file_count: usize = 0;

    // Header
    let header_spans = vec![
        StyledSpan::colored(
            format!("{} Archive", kind.to_uppercase()),
            129,
            162,
            190,
        )
        .with_bold(),
    ];
    lines.push(PreviewLine::styled(1, header_spans));
    lines.push(PreviewLine::plain(2, ""));

    // Column header
    let col_spans = vec![StyledSpan::dim(format!("{:<60} {:>10}", "Name", "Size"))];
    lines.push(PreviewLine::styled(3, col_spans));
    lines.push(PreviewLine::styled(
        4,
        vec![StyledSpan::dim("\u{2500}".repeat(72))],
    ));

    let entries = archive.entries()?;

    for entry_result in entries {
        if file_count >= MAX_ENTRIES {
            let line_num = lines.len() + 1;
            lines.push(PreviewLine::styled(
                line_num,
                vec![StyledSpan::dim("... more entries truncated".to_string())],
            ));
            break;
        }

        let entry = entry_result?;
        let name = entry
            .path()?
            .to_string_lossy()
            .to_string();
        let size = entry.size();
        total_size += size;
        file_count += 1;

        let line_num = lines.len() + 1;
        let is_dir = name.ends_with('/');

        let name_span = if is_dir {
            StyledSpan::colored(format!("{:<60}", name), 160, 190, 140)
        } else {
            StyledSpan::plain(format!("{:<60}", name))
        };

        let spans = vec![
            name_span,
            StyledSpan::dim(format!(" {:>10}", human_size(size))),
        ];
        lines.push(PreviewLine::styled(line_num, spans));
    }

    // Summary
    let line_num = lines.len() + 1;
    lines.push(PreviewLine::plain(line_num, ""));
    let line_num = lines.len() + 1;
    let summary_spans = vec![
        StyledSpan::dim(format!("{} entries, ", file_count)),
        StyledSpan::plain(format!("{} total", human_size(total_size))),
    ];
    lines.push(PreviewLine::styled(line_num, summary_spans));

    Ok(PreviewContent::StyledText(lines))
}

impl PreviewProvider for ArchivePreview {
    fn name(&self) -> &str {
        "archive"
    }

    fn can_preview(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ARCHIVE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
    }

    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        // Check compound extensions like .tar.gz
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_lowercase();

        if file_name.ends_with(".tar.gz") || ext == "tgz" {
            preview_tar_gz(path)
        } else if file_name.ends_with(".tar.bz2") {
            // bz2 support would need the bzip2 crate; show unsupported message
            Ok(PreviewContent::Binary(
                "tar.bz2 preview not supported (missing bzip2 crate)".to_string(),
            ))
        } else if ext == "tar" {
            preview_tar(path)
        } else if ext == "zip" {
            preview_zip(path)
        } else if ext == "gz" {
            // Standalone .gz — try as tar.gz
            match preview_tar_gz(path) {
                Ok(content) => Ok(content),
                Err(_) => Ok(PreviewContent::Binary(
                    "Gzip file (not a tar archive)".to_string(),
                )),
            }
        } else {
            Ok(PreviewContent::Binary(format!(
                "Unsupported archive format: .{}",
                ext
            )))
        }
    }
}
