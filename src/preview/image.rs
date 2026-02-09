//! Image preview — reads image bytes for the UI layer to render with ratatui-image.

use std::fs;
use std::path::Path;

use super::{PreviewContent, PreviewProvider};

/// Image preview provider.
#[derive(Debug, Default)]
pub struct ImagePreview;

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp", "ico", "svg"];

impl PreviewProvider for ImagePreview {
    fn name(&self) -> &str {
        "image"
    }

    fn can_preview(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
    }

    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent> {
        // Validate the image can be decoded before sending raw bytes.
        let bytes = fs::read(path)?;

        // Try to decode the image to verify it's valid.
        // For SVG files, we skip decoding since the `image` crate doesn't support SVG.
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        if ext != "svg" {
            // Attempt to guess the format and decode — this validates the image.
            image::load_from_memory(&bytes)?;
        }

        Ok(PreviewContent::Image(bytes))
    }
}
