//! Syntax-highlighted text preview using syntect.

use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use super::{MAX_PREVIEW_LINES, PreviewContent, PreviewLine, PreviewProvider, StyledSpan};

/// Lazily-initialized syntax definitions (expensive to load).
static SYNTAX_SET: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);

/// Lazily-initialized color themes.
static THEME_SET: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);

/// The default theme name to use for syntax highlighting.
const DEFAULT_THEME: &str = "base16-eighties.dark";

/// Syntax-highlighted preview provider.
#[derive(Debug)]
pub struct SyntaxPreview;

impl SyntaxPreview {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SyntaxPreview {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert a syntect `Style` to a `StyledSpan`.
fn style_to_span(style: Style, text: &str) -> StyledSpan {
    let fg = style.foreground;
    StyledSpan {
        text: text.to_string(),
        fg: Some((fg.r, fg.g, fg.b)),
        bg: None,
        bold: false,
        italic: false,
        underline: false,
        dim: false,
    }
}

impl PreviewProvider for SyntaxPreview {
    fn name(&self) -> &str {
        "syntax"
    }

    fn can_preview(&self, path: &Path) -> bool {
        if !path.is_file() {
            return false;
        }
        // Only claim we can preview if syntect actually has a syntax for this extension.
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e,
            None => return false,
        };
        SYNTAX_SET.find_syntax_by_extension(ext).is_some()
    }

    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent> {
        let bytes = fs::read(path)?;

        // Binary check — delegate to text provider if binary
        if super::text::is_binary(&bytes) {
            let lines = super::text::hex_dump(&bytes, MAX_PREVIEW_LINES);
            return Ok(PreviewContent::StyledText(lines));
        }

        let source = String::from_utf8_lossy(&bytes);

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("txt");

        let syntax = SYNTAX_SET
            .find_syntax_by_extension(ext)
            .unwrap_or_else(|| SYNTAX_SET.find_syntax_plain_text());

        let theme = THEME_SET
            .themes
            .get(DEFAULT_THEME)
            .or_else(|| THEME_SET.themes.values().next())
            .ok_or_else(|| anyhow::anyhow!("No themes available"))?;

        let mut highlighter = HighlightLines::new(syntax, theme);
        let mut lines = Vec::new();

        for (i, line_text) in LinesWithEndings::from(&source).enumerate() {
            if lines.len() >= MAX_PREVIEW_LINES {
                break;
            }

            let line_num = i + 1;
            let num_str = format!("{:>4} ", line_num);

            let highlighted = highlighter.highlight_line(line_text, &SYNTAX_SET)?;

            let mut spans = vec![StyledSpan::dim(&num_str)];
            for (style, fragment) in highlighted {
                // Strip trailing newline from the fragment for display
                let text = fragment.trim_end_matches('\n').trim_end_matches('\r');
                if !text.is_empty() {
                    spans.push(style_to_span(style, text));
                }
            }

            let content: String = spans.iter().map(|s| s.text.as_str()).collect();
            lines.push(PreviewLine {
                content,
                line_number: line_num,
                spans,
            });
        }

        Ok(PreviewContent::StyledText(lines))
    }
}
