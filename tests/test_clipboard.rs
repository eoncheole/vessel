use std::path::PathBuf;
use vessel::core::clipboard::{Clipboard, ClipboardEntry, ClipboardOperation};

#[test]
fn test_new_clipboard_is_empty() {
    let clip = Clipboard::new();
    assert!(clip.is_empty());
    assert!(clip.current().is_none());
}

#[test]
fn test_yank_single_file() {
    let mut clip = Clipboard::new();
    clip.yank(vec![PathBuf::from("/tmp/a.txt")], ClipboardOperation::Copy);
    assert!(!clip.is_empty());
    let entry = clip.current().unwrap();
    assert_eq!(entry.paths.len(), 1);
    assert_eq!(entry.paths[0], PathBuf::from("/tmp/a.txt"));
    assert_eq!(entry.operation, ClipboardOperation::Copy);
}

#[test]
fn test_yank_multiple_files() {
    let mut clip = Clipboard::new();
    let paths = vec![
        PathBuf::from("/tmp/a.txt"),
        PathBuf::from("/tmp/b.txt"),
        PathBuf::from("/tmp/c.txt"),
    ];
    clip.yank(paths, ClipboardOperation::Copy);
    let entry = clip.current().unwrap();
    assert_eq!(entry.paths.len(), 3);
}

#[test]
fn test_cut_operation() {
    let mut clip = Clipboard::new();
    clip.yank(vec![PathBuf::from("/tmp/a.txt")], ClipboardOperation::Cut);
    let entry = clip.current().unwrap();
    assert_eq!(entry.operation, ClipboardOperation::Cut);
}

#[test]
fn test_current_returns_most_recent() {
    let mut clip = Clipboard::new();
    clip.yank(
        vec![PathBuf::from("/tmp/first.txt")],
        ClipboardOperation::Copy,
    );
    clip.yank(
        vec![PathBuf::from("/tmp/second.txt")],
        ClipboardOperation::Cut,
    );
    let entry = clip.current().unwrap();
    assert_eq!(entry.paths[0], PathBuf::from("/tmp/second.txt"));
    assert_eq!(entry.operation, ClipboardOperation::Cut);
}

#[test]
fn test_clear() {
    let mut clip = Clipboard::new();
    clip.yank(vec![PathBuf::from("/tmp/a.txt")], ClipboardOperation::Copy);
    assert!(!clip.is_empty());
    clip.clear();
    assert!(clip.is_empty());
    assert!(clip.current().is_none());
}

#[test]
fn test_yank_ring_max_size() {
    let mut clip = Clipboard::new();
    // max_size is 10, push 12 entries
    for i in 0..12 {
        clip.yank(
            vec![PathBuf::from(format!("/tmp/file{i}.txt"))],
            ClipboardOperation::Copy,
        );
    }
    // Most recent should be file11
    let entry = clip.current().unwrap();
    assert_eq!(entry.paths[0], PathBuf::from("/tmp/file11.txt"));
}

#[test]
fn test_default_is_empty() {
    let clip = Clipboard::default();
    assert!(clip.is_empty());
}

#[test]
fn test_mixed_copy_cut_operations() {
    let mut clip = Clipboard::new();
    clip.yank(vec![PathBuf::from("/a")], ClipboardOperation::Copy);
    clip.yank(vec![PathBuf::from("/b")], ClipboardOperation::Cut);
    clip.yank(vec![PathBuf::from("/c")], ClipboardOperation::Copy);
    let entry = clip.current().unwrap();
    assert_eq!(entry.paths[0], PathBuf::from("/c"));
    assert_eq!(entry.operation, ClipboardOperation::Copy);
}
