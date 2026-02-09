//! Preview engine that routes files to the appropriate preview provider.

pub mod archive;
pub mod directory;
pub mod image;
pub mod markdown;
pub mod syntax;
pub mod text;

use std::path::Path;

/// Maximum file size to preview (1 MB).
const MAX_PREVIEW_SIZE: u64 = 1_048_576;

/// Maximum number of lines to show in a text preview.
pub const MAX_PREVIEW_LINES: usize = 1000;

/// A styled span within a preview line, carrying color and formatting
/// so the UI layer can convert to ratatui `Span` objects.
#[derive(Debug, Clone)]
pub struct StyledSpan {
    pub text: String,
    pub fg: Option<(u8, u8, u8)>,
    pub bg: Option<(u8, u8, u8)>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub dim: bool,
}

impl StyledSpan {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            fg: None,
            bg: None,
            bold: false,
            italic: false,
            underline: false,
            dim: false,
        }
    }

    pub fn dim(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            fg: None,
            bg: None,
            bold: false,
            italic: false,
            underline: false,
            dim: true,
        }
    }

    pub fn colored(text: impl Into<String>, r: u8, g: u8, b: u8) -> Self {
        Self {
            text: text.into(),
            fg: Some((r, g, b)),
            bg: None,
            bold: false,
            italic: false,
            underline: false,
            dim: false,
        }
    }

    pub fn with_bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn with_italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn with_underline(mut self) -> Self {
        self.underline = true;
        self
    }
}

/// Content produced by a preview provider.
#[derive(Debug, Clone)]
pub enum PreviewContent {
    /// Styled text content (plain or syntax highlighted).
    StyledText(Vec<PreviewLine>),
    /// Image data for ratatui-image rendering.
    Image(Vec<u8>),
    /// Directory listing.
    DirectoryListing(Vec<String>),
    /// Binary / unsupported file message.
    Binary(String),
    /// Loading placeholder.
    Loading,
    /// Error message.
    Error(String),
    /// Empty / no preview available.
    Empty,
}

/// A single line in a text preview with optional styling.
#[derive(Debug, Clone)]
pub struct PreviewLine {
    /// Plain text content of the line.
    pub content: String,
    /// Line number (1-indexed).
    pub line_number: usize,
    /// Rich styled spans. When non-empty, the UI should render these
    /// instead of `content` for full color support.
    pub spans: Vec<StyledSpan>,
}

impl PreviewLine {
    /// Create a simple plain-text line.
    pub fn plain(line_number: usize, content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            line_number,
            spans: Vec::new(),
        }
    }

    /// Create a line with styled spans.
    pub fn styled(line_number: usize, spans: Vec<StyledSpan>) -> Self {
        let content = spans.iter().map(|s| s.text.as_str()).collect();
        Self {
            content,
            line_number,
            spans,
        }
    }
}

/// Trait for preview content providers.
pub trait PreviewProvider: std::fmt::Debug + Send + Sync {
    /// Name of this provider (for logging/debugging).
    fn name(&self) -> &str;

    /// Whether this provider can handle the given file path.
    fn can_preview(&self, path: &Path) -> bool;

    /// Load preview content for the given file.
    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent>;
}

/// Routes files to the appropriate preview provider.
#[derive(Debug)]
pub struct PreviewDispatcher {
    providers: Vec<Box<dyn PreviewProvider>>,
}

impl PreviewDispatcher {
    /// Create a new dispatcher with all built-in preview providers.
    pub fn new() -> Self {
        let providers: Vec<Box<dyn PreviewProvider>> = vec![
            Box::new(directory::DirectoryPreview),
            Box::new(image::ImagePreview),
            Box::new(archive::ArchivePreview),
            Box::new(markdown::MarkdownPreview),
            Box::new(syntax::SyntaxPreview::new()),
            Box::new(text::TextPreview),
        ];
        Self { providers }
    }

    /// Get preview content for a file, trying providers in priority order.
    pub fn preview(&self, path: &Path) -> PreviewContent {
        // Guard: check file size before dispatching (skip for directories).
        if path.is_file() {
            if let Ok(metadata) = path.metadata() {
                if metadata.len() > MAX_PREVIEW_SIZE {
                    let size_mb = metadata.len() as f64 / 1_048_576.0;
                    return PreviewContent::Binary(format!(
                        "File too large to preview ({:.1} MB)",
                        size_mb
                    ));
                }
            }
        }

        for provider in &self.providers {
            if provider.can_preview(path) {
                return match provider.load_preview(path) {
                    Ok(content) => content,
                    Err(e) => PreviewContent::Error(format!("{}: {}", provider.name(), e)),
                };
            }
        }
        PreviewContent::Empty
    }
}

impl Default for PreviewDispatcher {
    fn default() -> Self {
        Self::new()
    }
}
