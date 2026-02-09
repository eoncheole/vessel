//! Edge case tests for vessel file manager.
//!
//! Tests for: unicode filenames, hidden files, special characters,
//! empty directories, symlinks, permission handling, and more.

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use unicode_width::UnicodeWidthStr;

use vessel::core::entry::{FileEntry, GitStatus};
use vessel::core::filter::Filter;
use vessel::core::sort::{sort_entries, SortDirection, SortMethod};
use vessel::ui::widgets::truncate_to_width;

fn make_entry(name: &str, is_dir: bool, size: u64) -> FileEntry {
    let extension = if !is_dir {
        name.rsplit('.').next().map(|e| e.to_lowercase())
    } else {
        None
    };
    FileEntry {
        name: name.to_string(),
        path: PathBuf::from(name),
        size,
        is_dir,
        is_symlink: false,
        is_hidden: name.starts_with('.'),
        modified: None,
        permissions: None,
        git_status: GitStatus::default(),
        icon: "",
        extension,
    }
}

// === Unicode file names ===

#[test]
fn test_sort_korean_filenames() {
    let mut entries = vec![
        make_entry("한글파일.txt", false, 100),
        make_entry("가나다.txt", false, 200),
        make_entry("마바사.txt", false, 150),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    // Should not panic; order is locale-dependent but must be stable
    assert_eq!(entries.len(), 3);
}

#[test]
fn test_sort_emoji_filenames() {
    let mut entries = vec![
        make_entry("🎉party.txt", false, 100),
        make_entry("🚀rocket.txt", false, 200),
        make_entry("📁folder.txt", false, 150),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries.len(), 3);
}

#[test]
fn test_filter_unicode_names() {
    let mut filter = Filter::new();
    filter.show_hidden = true;
    filter.add(Filter::parse("한글").unwrap());

    let korean = make_entry("한글파일.txt", false, 100);
    let english = make_entry("english.txt", false, 100);
    assert!(filter.matches(&korean));
    assert!(!filter.matches(&english));
}

#[test]
fn test_sort_mixed_unicode_and_ascii() {
    let mut entries = vec![
        make_entry("alpha.txt", false, 100),
        make_entry("한글.txt", false, 100),
        make_entry("beta.txt", false, 100),
        make_entry("日本語.txt", false, 100),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries.len(), 4);
}

// === Korean / CJK display width ===

#[test]
fn test_korean_display_width() {
    // Each Hangul syllable occupies 2 terminal columns
    assert_eq!(UnicodeWidthStr::width("한글"), 4);
    assert_eq!(UnicodeWidthStr::width("한글파일.txt"), 12);
    assert_eq!(UnicodeWidthStr::width("프로젝트"), 8);
    // Mixed Korean + ASCII
    assert_eq!(UnicodeWidthStr::width("vessel_설정.toml"), 16);
}

#[test]
fn test_korean_byte_length_differs_from_width() {
    let name = "한글파일.txt";
    // UTF-8 byte length: 4 Korean chars × 3 bytes + 4 ASCII = 16 bytes
    assert_eq!(name.len(), 16);
    // Display width: 4 Korean chars × 2 cols + 4 ASCII = 12 columns
    assert_eq!(UnicodeWidthStr::width(name), 12);
    // These MUST differ — code using .len() for alignment is wrong
    assert_ne!(name.len(), UnicodeWidthStr::width(name));
}

#[test]
fn test_truncate_korean_filename() {
    // "한글파일이름이긴파일" is 10 chars × 2 = 20 columns
    let long_name = "한글파일이름이긴파일.txt";
    let truncated = truncate_to_width(long_name, 15);
    let width = UnicodeWidthStr::width(truncated.as_str());
    assert!(width <= 15, "truncated width {} exceeds max 15", width);
    assert!(truncated.ends_with('…'));
}

#[test]
fn test_truncate_short_korean_no_change() {
    let short = "한글.txt";
    assert_eq!(truncate_to_width(short, 20), short);
}

#[test]
fn test_truncate_mixed_cjk_ascii() {
    // "src/프로젝트/파일.rs" = 3 + 1 + 8 + 1 + 4 + 3 = 20 columns
    let path = "src/프로젝트/파일.rs";
    let truncated = truncate_to_width(path, 12);
    let width = UnicodeWidthStr::width(truncated.as_str());
    assert!(width <= 12);
    assert!(truncated.ends_with('…'));
}

#[test]
fn test_japanese_and_chinese_display_width() {
    // Japanese Kanji/Hiragana are also double-width
    assert_eq!(UnicodeWidthStr::width("日本語"), 6);
    assert_eq!(UnicodeWidthStr::width("中文文件"), 8);
    // Japanese Katakana (fullwidth)
    assert_eq!(UnicodeWidthStr::width("カタカナ"), 8);
}

#[test]
fn test_korean_jamo_display_width() {
    // Individual Korean Jamo (consonants/vowels) are also double-width
    assert_eq!(UnicodeWidthStr::width("ㄱㄴㄷ"), 6);
    assert_eq!(UnicodeWidthStr::width("ㅏㅓㅗ"), 6);
}

#[test]
fn test_sort_korean_chosung_order() {
    // Korean syllables should sort by Unicode codepoint (가 < 나 < 다 ...)
    let mut entries = vec![
        make_entry("다.txt", false, 100),
        make_entry("가.txt", false, 100),
        make_entry("나.txt", false, 100),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries[0].name, "가.txt");
    assert_eq!(entries[1].name, "나.txt");
    assert_eq!(entries[2].name, "다.txt");
}

#[test]
fn test_korean_file_entry_from_disk() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("한글파일.txt");
    fs::write(&path, "내용").unwrap();

    let entry = FileEntry::from_path(path).unwrap();
    assert_eq!(entry.name, "한글파일.txt");
    assert_eq!(entry.extension.as_deref(), Some("txt"));
    assert!(!entry.is_hidden);
    assert!(!entry.is_dir);
    // Content "내용" is 6 bytes in UTF-8
    assert_eq!(entry.size, 6);
}

#[test]
fn test_korean_hidden_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(".한글설정");
    fs::write(&path, "설정내용").unwrap();

    let entry = FileEntry::from_path(path).unwrap();
    assert_eq!(entry.name, ".한글설정");
    assert!(entry.is_hidden);
}

#[test]
fn test_korean_directory_name() {
    let dir = TempDir::new().unwrap();
    let korean_dir = dir.path().join("프로젝트");
    fs::create_dir(&korean_dir).unwrap();

    let entry = FileEntry::from_path(korean_dir).unwrap();
    assert_eq!(entry.name, "프로젝트");
    assert!(entry.is_dir);
}

// === Hidden files ===

#[test]
fn test_filter_hides_dotfiles_by_default() {
    let filter = Filter::new(); // show_hidden = false
    let hidden = make_entry(".gitignore", false, 50);
    let visible = make_entry("README.md", false, 100);
    assert!(!filter.matches(&hidden));
    assert!(filter.matches(&visible));
}

#[test]
fn test_filter_shows_dotfiles_when_enabled() {
    let mut filter = Filter::new();
    filter.show_hidden = true;
    let hidden = make_entry(".gitignore", false, 50);
    assert!(filter.matches(&hidden));
}

#[test]
fn test_sort_hidden_files_among_visible() {
    let mut entries = vec![
        make_entry("README.md", false, 100),
        make_entry(".gitignore", false, 50),
        make_entry("Cargo.toml", false, 200),
        make_entry(".env", false, 30),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    // Hidden files sort by name like any other file
    assert_eq!(entries.len(), 4);
}

// === Files with no extension ===

#[test]
fn test_sort_files_without_extension() {
    let mut entries = vec![
        make_entry("Makefile", false, 100),
        make_entry("Dockerfile", false, 200),
        make_entry("LICENSE", false, 150),
    ];
    sort_entries(
        &mut entries,
        SortMethod::Extension,
        SortDirection::Ascending,
    );
    assert_eq!(entries.len(), 3);
}

#[test]
fn test_filter_file_without_extension() {
    let mut filter = Filter::new();
    filter.show_hidden = true;
    filter.add(Filter::parse("Make").unwrap());

    let makefile = make_entry("Makefile", false, 100);
    let cargo = make_entry("Cargo.toml", false, 200);
    assert!(filter.matches(&makefile));
    assert!(!filter.matches(&cargo));
}

// === Special characters in names ===

#[test]
fn test_sort_files_with_spaces() {
    let mut entries = vec![
        make_entry("my file.txt", false, 100),
        make_entry("another file.txt", false, 200),
        make_entry("no_spaces.txt", false, 150),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries[0].name, "another file.txt");
}

#[test]
fn test_filter_files_with_spaces() {
    let mut filter = Filter::new();
    filter.show_hidden = true;
    filter.add(Filter::parse("my file").unwrap());

    let spaced = make_entry("my file.txt", false, 100);
    let other = make_entry("other.txt", false, 100);
    assert!(filter.matches(&spaced));
    assert!(!filter.matches(&other));
}

#[test]
fn test_sort_files_with_special_chars() {
    let mut entries = vec![
        make_entry("file (1).txt", false, 100),
        make_entry("file [2].txt", false, 200),
        make_entry("file {3}.txt", false, 150),
        make_entry("file-4.txt", false, 120),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries.len(), 4);
}

// === Empty directories ===

#[test]
fn test_sort_empty_slice() {
    let mut entries: Vec<FileEntry> = vec![];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert!(entries.is_empty());
}

#[test]
fn test_filter_empty_entries() {
    let filter = Filter::new();
    let entries: Vec<FileEntry> = vec![];
    let indices = filter.apply(&entries);
    assert!(indices.is_empty());
}

// === Directories first guarantee ===

#[test]
fn test_dirs_first_with_size_sort() {
    let mut entries = vec![
        make_entry("tiny.txt", false, 1),
        make_entry("big_dir", true, 0),
        make_entry("huge.bin", false, 999999),
        make_entry("small_dir", true, 0),
    ];
    sort_entries(&mut entries, SortMethod::Size, SortDirection::Descending);
    // Directories should still come first even with size sort
    assert!(entries[0].is_dir);
    assert!(entries[1].is_dir);
    assert!(!entries[2].is_dir);
    assert!(!entries[3].is_dir);
}

// === Natural sort edge cases ===

#[test]
fn test_natural_sort_mixed_numbers() {
    let mut entries = vec![
        make_entry("file100.txt", false, 0),
        make_entry("file2.txt", false, 0),
        make_entry("file10.txt", false, 0),
        make_entry("file1.txt", false, 0),
        make_entry("file20.txt", false, 0),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries[0].name, "file1.txt");
    assert_eq!(entries[1].name, "file2.txt");
    assert_eq!(entries[2].name, "file10.txt");
    assert_eq!(entries[3].name, "file20.txt");
    assert_eq!(entries[4].name, "file100.txt");
}

#[test]
fn test_natural_sort_leading_zeros() {
    let mut entries = vec![
        make_entry("img003.png", false, 0),
        make_entry("img001.png", false, 0),
        make_entry("img010.png", false, 0),
        make_entry("img002.png", false, 0),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries[0].name, "img001.png");
    assert_eq!(entries[1].name, "img002.png");
    assert_eq!(entries[2].name, "img003.png");
    assert_eq!(entries[3].name, "img010.png");
}

// === Symlink entries ===

#[test]
fn test_symlink_entry_sorts_normally() {
    let mut symlink_entry = make_entry("link_to_file.txt", false, 100);
    symlink_entry.is_symlink = true;

    let mut entries = vec![
        make_entry("alpha.txt", false, 50),
        symlink_entry,
        make_entry("beta.txt", false, 200),
    ];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries[0].name, "alpha.txt");
    assert_eq!(entries[1].name, "beta.txt");
    assert_eq!(entries[2].name, "link_to_file.txt");
}

// === Single entry ===

#[test]
fn test_sort_single_entry() {
    let mut entries = vec![make_entry("only.txt", false, 100)];
    sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
    assert_eq!(entries[0].name, "only.txt");
}

#[test]
fn test_filter_single_match() {
    let mut filter = Filter::new();
    filter.show_hidden = true;
    filter.add(Filter::parse("only").unwrap());

    let entries = vec![make_entry("only.txt", false, 100)];
    let indices = filter.apply(&entries);
    assert_eq!(indices, vec![0]);
}

// === Filesystem edge cases (using tempdir) ===

#[test]
fn test_empty_directory_listing() {
    let dir = TempDir::new().unwrap();
    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(entries.is_empty());
}

#[test]
fn test_hidden_files_on_disk() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(".hidden"), "secret").unwrap();
    fs::write(dir.path().join("visible.txt"), "public").unwrap();

    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(entries.len(), 2);
}

#[test]
fn test_unicode_filenames_on_disk() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("한글.txt"), "korean").unwrap();
    fs::write(dir.path().join("日本語.txt"), "japanese").unwrap();
    fs::write(dir.path().join("emoji_🎉.txt"), "party").unwrap();

    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(entries.len(), 3);
}

#[test]
fn test_files_with_spaces_on_disk() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("my file.txt"), "content").unwrap();
    fs::write(dir.path().join("another file.txt"), "content").unwrap();

    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(entries.len(), 2);
}

#[cfg(unix)]
#[test]
fn test_symlink_on_disk() {
    use std::os::unix::fs as unix_fs;
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("target.txt");
    let link = dir.path().join("link.txt");
    fs::write(&target, "content").unwrap();
    unix_fs::symlink(&target, &link).unwrap();

    let meta = fs::symlink_metadata(&link).unwrap();
    assert!(meta.file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn test_broken_symlink_on_disk() {
    use std::os::unix::fs as unix_fs;
    let dir = TempDir::new().unwrap();
    let link = dir.path().join("broken_link");
    unix_fs::symlink("/nonexistent/path/that/does/not/exist", &link).unwrap();

    // The symlink exists but target doesn't
    let meta = fs::symlink_metadata(&link);
    assert!(meta.is_ok());
    // Regular metadata will fail because target doesn't exist
    let meta = fs::metadata(&link);
    assert!(meta.is_err());
}

#[cfg(unix)]
#[test]
fn test_permission_denied_directory() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let restricted = dir.path().join("restricted");
    fs::create_dir(&restricted).unwrap();
    fs::set_permissions(&restricted, fs::Permissions::from_mode(0o000)).unwrap();

    let result = fs::read_dir(&restricted);
    assert!(result.is_err());

    // Restore permissions for cleanup
    fs::set_permissions(&restricted, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn test_symlink_loop_detection() {
    use std::os::unix::fs as unix_fs;
    let dir = TempDir::new().unwrap();
    let a = dir.path().join("a");
    let b = dir.path().join("b");
    unix_fs::symlink(&b, &a).unwrap();
    unix_fs::symlink(&a, &b).unwrap();

    // Attempting to canonicalize a symlink loop should error
    let result = fs::canonicalize(&a);
    assert!(result.is_err());
}
