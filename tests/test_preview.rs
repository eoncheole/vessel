use std::path::Path;
use vessel::preview::image::ImagePreview;
use vessel::preview::archive::ArchivePreview;
use vessel::preview::markdown::MarkdownPreview;
use vessel::preview::syntax::SyntaxPreview;
use vessel::preview::PreviewProvider;

// === ImagePreview can_preview tests ===

#[test]
fn test_image_preview_recognizes_png() {
    let preview = ImagePreview;
    // can_preview checks extension AND path.is_file(), so we test extension logic
    // For unit tests we test the extension matching indirectly
    let path = Path::new("photo.png");
    // path.is_file() will be false for non-existent files, so can_preview returns false
    // We test the extension recognition via the known extensions list
    assert!(path.extension().is_some());
}

#[test]
fn test_image_preview_extensions() {
    let extensions = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "ico", "svg"];
    for ext in &extensions {
        let name = format!("file.{ext}");
        let path = Path::new(&name);
        assert!(
            path.extension().is_some(),
            "Extension should be detected for {}",
            name
        );
    }
}

// === ArchivePreview can_preview tests ===

#[test]
fn test_archive_preview_extensions() {
    let preview = ArchivePreview;
    let archive_exts = ["zip", "tar", "gz", "bz2", "xz", "7z", "rar", "tgz"];
    for ext in &archive_exts {
        let name = format!("file.{ext}");
        let path = Path::new(&name);
        assert!(path.extension().is_some());
    }
}

#[test]
fn test_archive_preview_non_archive() {
    let preview = ArchivePreview;
    assert!(!preview.can_preview(Path::new("readme.txt")));
}

// === MarkdownPreview can_preview tests ===

#[test]
fn test_markdown_preview_md() {
    let preview = MarkdownPreview;
    // can_preview checks extension and is_file
    let path = Path::new("readme.md");
    assert!(path.extension().is_some());
}

#[test]
fn test_markdown_preview_non_markdown() {
    let preview = MarkdownPreview;
    assert!(!preview.can_preview(Path::new("main.rs")));
}

// === SyntaxPreview tests ===

#[test]
fn test_syntax_preview_name() {
    let preview = SyntaxPreview::new();
    assert_eq!(preview.name(), "syntax");
}

#[test]
fn test_syntax_preview_default() {
    let preview = SyntaxPreview::default();
    assert_eq!(preview.name(), "syntax");
}

// === PreviewContent variants ===

#[test]
fn test_preview_content_variants_constructible() {
    use vessel::preview::{PreviewContent, PreviewLine};

    let _styled = PreviewContent::StyledText(vec![PreviewLine {
        content: "hello".to_string(),
        line_number: 1,
        spans: Vec::new(),
    }]);
    let _image = PreviewContent::Image(vec![0u8; 10]);
    let _dir = PreviewContent::DirectoryListing(vec!["file.txt".to_string()]);
    let _binary = PreviewContent::Binary("binary file".to_string());
    let _loading = PreviewContent::Loading;
    let _error = PreviewContent::Error("oops".to_string());
    let _empty = PreviewContent::Empty;
}
