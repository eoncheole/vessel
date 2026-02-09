//! Integration tests for file system operations.
//!
//! These tests use tempdir to create real files and test the full
//! copy/move/rename/delete workflows end-to-end.

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper to create a temp directory with a standard set of test files.
fn setup_test_dir() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("file1.txt"), "content one").unwrap();
    fs::write(dir.path().join("file2.txt"), "content two").unwrap();
    fs::write(dir.path().join("file3.rs"), "fn main() {}").unwrap();
    fs::create_dir(dir.path().join("subdir")).unwrap();
    fs::write(dir.path().join("subdir/nested.txt"), "nested content").unwrap();
    fs::write(dir.path().join(".hidden"), "hidden file").unwrap();
    dir
}

// === File creation tests ===

#[test]
fn test_create_file_on_disk() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("new_file.txt");
    fs::write(&path, "hello").unwrap();
    assert!(path.exists());
    assert_eq!(fs::read_to_string(&path).unwrap(), "hello");
}

#[test]
fn test_create_directory_on_disk() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("new_dir");
    fs::create_dir(&path).unwrap();
    assert!(path.is_dir());
}

#[test]
fn test_create_nested_directories() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a/b/c");
    fs::create_dir_all(&path).unwrap();
    assert!(path.is_dir());
}

// === File copy tests ===

#[test]
fn test_copy_file() {
    let dir = setup_test_dir();
    let src = dir.path().join("file1.txt");
    let dest = dir.path().join("file1_copy.txt");
    fs::copy(&src, &dest).unwrap();
    assert!(src.exists());
    assert!(dest.exists());
    assert_eq!(
        fs::read_to_string(&src).unwrap(),
        fs::read_to_string(&dest).unwrap()
    );
}

#[test]
fn test_copy_preserves_original() {
    let dir = setup_test_dir();
    let src = dir.path().join("file1.txt");
    let dest = dir.path().join("copy.txt");
    let original_content = fs::read_to_string(&src).unwrap();
    fs::copy(&src, &dest).unwrap();
    assert_eq!(fs::read_to_string(&src).unwrap(), original_content);
}

#[test]
fn test_copy_directory_recursive() {
    let dir = setup_test_dir();
    let src = dir.path().join("subdir");
    let dest = dir.path().join("subdir_copy");

    // Recursive copy helper
    fn copy_dir_recursive(src: &std::path::Path, dest: &std::path::Path) {
        fs::create_dir_all(dest).unwrap();
        for entry in fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let src_path = entry.path();
            let dest_path = dest.join(entry.file_name());
            if src_path.is_dir() {
                copy_dir_recursive(&src_path, &dest_path);
            } else {
                fs::copy(&src_path, &dest_path).unwrap();
            }
        }
    }

    copy_dir_recursive(&src, &dest);
    assert!(dest.join("nested.txt").exists());
    assert_eq!(
        fs::read_to_string(dest.join("nested.txt")).unwrap(),
        "nested content"
    );
}

// === File move/rename tests ===

#[test]
fn test_move_file() {
    let dir = setup_test_dir();
    let src = dir.path().join("file1.txt");
    let dest = dir.path().join("moved.txt");
    fs::rename(&src, &dest).unwrap();
    assert!(!src.exists());
    assert!(dest.exists());
    assert_eq!(fs::read_to_string(&dest).unwrap(), "content one");
}

#[test]
fn test_rename_file() {
    let dir = setup_test_dir();
    let src = dir.path().join("file1.txt");
    let dest = dir.path().join("renamed.txt");
    fs::rename(&src, &dest).unwrap();
    assert!(!src.exists());
    assert!(dest.exists());
}

#[test]
fn test_move_file_to_subdirectory() {
    let dir = setup_test_dir();
    let src = dir.path().join("file1.txt");
    let dest = dir.path().join("subdir/file1.txt");
    fs::rename(&src, &dest).unwrap();
    assert!(!src.exists());
    assert!(dest.exists());
}

#[test]
fn test_rename_directory() {
    let dir = setup_test_dir();
    let src = dir.path().join("subdir");
    let dest = dir.path().join("renamed_dir");
    fs::rename(&src, &dest).unwrap();
    assert!(!src.exists());
    assert!(dest.is_dir());
    assert!(dest.join("nested.txt").exists());
}

// === File delete tests ===

#[test]
fn test_delete_file() {
    let dir = setup_test_dir();
    let path = dir.path().join("file1.txt");
    assert!(path.exists());
    fs::remove_file(&path).unwrap();
    assert!(!path.exists());
}

#[test]
fn test_delete_empty_directory() {
    let dir = TempDir::new().unwrap();
    let empty = dir.path().join("empty");
    fs::create_dir(&empty).unwrap();
    fs::remove_dir(&empty).unwrap();
    assert!(!empty.exists());
}

#[test]
fn test_delete_directory_recursive() {
    let dir = setup_test_dir();
    let subdir = dir.path().join("subdir");
    assert!(subdir.exists());
    fs::remove_dir_all(&subdir).unwrap();
    assert!(!subdir.exists());
}

#[test]
fn test_delete_nonexistent_file_errors() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("nonexistent.txt");
    let result = fs::remove_file(&path);
    assert!(result.is_err());
}

// === Directory listing tests ===

#[test]
fn test_list_directory_contents() {
    let dir = setup_test_dir();
    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    // file1.txt, file2.txt, file3.rs, subdir, .hidden = 5 entries
    assert_eq!(entries.len(), 5);
}

#[test]
fn test_list_directory_includes_hidden() {
    let dir = setup_test_dir();
    let names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(names.contains(&".hidden".to_string()));
}

#[test]
fn test_list_empty_directory() {
    let dir = TempDir::new().unwrap();
    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(entries.is_empty());
}

// === Metadata tests ===

#[test]
fn test_file_metadata_size() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sized.txt");
    fs::write(&path, "12345").unwrap();
    let meta = fs::metadata(&path).unwrap();
    assert_eq!(meta.len(), 5);
}

#[test]
fn test_directory_metadata_is_dir() {
    let dir = TempDir::new().unwrap();
    let subdir = dir.path().join("sub");
    fs::create_dir(&subdir).unwrap();
    let meta = fs::metadata(&subdir).unwrap();
    assert!(meta.is_dir());
}

#[test]
fn test_file_metadata_is_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("regular.txt");
    fs::write(&path, "content").unwrap();
    let meta = fs::metadata(&path).unwrap();
    assert!(meta.is_file());
}

// === Overwrite behavior ===

#[test]
fn test_copy_overwrites_existing() {
    let dir = TempDir::new().unwrap();
    let src = dir.path().join("src.txt");
    let dest = dir.path().join("dest.txt");
    fs::write(&src, "new content").unwrap();
    fs::write(&dest, "old content").unwrap();
    fs::copy(&src, &dest).unwrap();
    assert_eq!(fs::read_to_string(&dest).unwrap(), "new content");
}

#[test]
fn test_large_file_copy() {
    let dir = TempDir::new().unwrap();
    let src = dir.path().join("large.bin");
    let dest = dir.path().join("large_copy.bin");
    // 1MB file
    let data = vec![0xABu8; 1024 * 1024];
    fs::write(&src, &data).unwrap();
    fs::copy(&src, &dest).unwrap();
    assert_eq!(fs::read(&dest).unwrap().len(), 1024 * 1024);
}
