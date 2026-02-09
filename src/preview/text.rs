//! Plain text file preview with line numbers and binary detection.

use std::fs;
use std::path::Path;

use super::{MAX_PREVIEW_LINES, PreviewContent, PreviewLine, PreviewProvider, StyledSpan};

/// Plain text preview provider — fallback for any readable file.
#[derive(Debug, Default)]
pub struct TextPreview;

/// Fraction of non-text bytes in the sample that triggers binary mode.
const BINARY_THRESHOLD: f64 = 0.10;

/// Number of bytes to sample for binary detection.
const SAMPLE_SIZE: usize = 512;

/// Check if a byte buffer looks like binary content.
pub(crate) fn is_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(SAMPLE_SIZE)];
    if sample.is_empty() {
        return false;
    }
    let non_text = sample
        .iter()
        .filter(|&&b| {
            // Control chars that aren't common whitespace
            b < 0x08 || (b > 0x0D && b < 0x20) || b == 0x7F
        })
        .count();
    (non_text as f64 / sample.len() as f64) > BINARY_THRESHOLD
}

/// Format bytes as a hex dump with offset, hex, and ASCII columns.
pub(crate) fn hex_dump(bytes: &[u8], max_lines: usize) -> Vec<PreviewLine> {
    let mut lines = Vec::new();
    for (i, chunk) in bytes.chunks(16).enumerate() {
        if lines.len() >= max_lines {
            break;
        }

        let offset = format!("{:08x}  ", i * 16);

        let mut hex_part = String::with_capacity(50);
        for (j, b) in chunk.iter().enumerate() {
            if j == 8 {
                hex_part.push(' ');
            }
            if j > 0 {
                hex_part.push(' ');
            }
            hex_part.push_str(&format!("{:02x}", b));
        }

        let ascii_part: String = chunk
            .iter()
            .map(|&b| {
                if b.is_ascii_graphic() || b == b' ' {
                    b as char
                } else {
                    '.'
                }
            })
            .collect();

        let padded_hex = format!("{:<48}", hex_part);
        let content = format!("{}{}  |{}|", offset, padded_hex, ascii_part);

        let spans = vec![
            StyledSpan::dim(&offset),
            StyledSpan::plain(&padded_hex),
            StyledSpan::dim(format!("  |{}|", ascii_part)),
        ];

        lines.push(PreviewLine {
            content,
            line_number: i + 1,
            spans,
        });
    }
    lines
}

impl PreviewProvider for TextPreview {
    fn name(&self) -> &str {
        "text"
    }

    fn can_preview(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent> {
        let bytes = fs::read(path)?;

        if bytes.is_empty() {
            return Ok(PreviewContent::Binary("Empty file".to_string()));
        }

        // Binary detection — switch to hex dump
        if is_binary(&bytes) {
            let lines = hex_dump(&bytes, MAX_PREVIEW_LINES);
            return Ok(PreviewContent::StyledText(lines));
        }

        // Decode as UTF-8 (lossy for safety)
        let text = String::from_utf8_lossy(&bytes);

        let lines: Vec<PreviewLine> = text
            .lines()
            .take(MAX_PREVIEW_LINES)
            .enumerate()
            .map(|(i, line)| {
                let line_num = i + 1;
                let num_str = format!("{:>4} ", line_num);
                let spans = vec![StyledSpan::dim(&num_str), StyledSpan::plain(line)];
                PreviewLine {
                    content: format!("{}{}", num_str, line),
                    line_number: line_num,
                    spans,
                }
            })
            .collect();

        Ok(PreviewContent::StyledText(lines))
    }
}
