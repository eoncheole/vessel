//! Sort comparators for file entries.
//!
//! Supports multiple sort methods with natural ordering, case-insensitive
//! name comparison, and directories-first guarantee.

use std::cmp::Ordering;

use super::entry::FileEntry;

/// Available sort methods for directory listings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMethod {
    #[default]
    Name,
    Size,
    Modified,
    Extension,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

/// Sorter configuration combining method and direction.
#[derive(Debug, Clone)]
pub struct Sorter {
    pub method: SortMethod,
    pub direction: SortDirection,
    pub dirs_first: bool,
}

impl Default for Sorter {
    fn default() -> Self {
        Self {
            method: SortMethod::Name,
            direction: SortDirection::Ascending,
            dirs_first: true,
        }
    }
}

impl Sorter {
    pub fn new(method: SortMethod, direction: SortDirection) -> Self {
        Self {
            method,
            direction,
            dirs_first: true,
        }
    }

    /// Sort entries in place using stable sort.
    pub fn sort(&self, entries: &mut [FileEntry]) {
        entries.sort_by(|a, b| self.compare(a, b));
    }

    /// Compare two entries according to the current sort configuration.
    fn compare(&self, a: &FileEntry, b: &FileEntry) -> Ordering {
        // Directories always come first when dirs_first is enabled.
        if self.dirs_first {
            match (a.is_dir, b.is_dir) {
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                _ => {}
            }
        }

        let ordering = compare_by_method(a, b, self.method);
        match self.direction {
            SortDirection::Ascending => ordering,
            SortDirection::Descending => ordering.reverse(),
        }
    }

    /// Cycle to the next sort method.
    pub fn cycle_method(&mut self) {
        self.method = match self.method {
            SortMethod::Name => SortMethod::Size,
            SortMethod::Size => SortMethod::Modified,
            SortMethod::Modified => SortMethod::Extension,
            SortMethod::Extension => SortMethod::Name,
        };
    }

    /// Toggle between ascending and descending.
    pub fn toggle_direction(&mut self) {
        self.direction = match self.direction {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        };
    }
}

/// Sort entries by the given method and direction (convenience function).
/// Directories are always sorted before files.
pub fn sort_entries(entries: &mut [FileEntry], method: SortMethod, direction: SortDirection) {
    let sorter = Sorter::new(method, direction);
    sorter.sort(entries);
}

fn compare_by_method(a: &FileEntry, b: &FileEntry, method: SortMethod) -> Ordering {
    match method {
        SortMethod::Name => natural_cmp_ignore_case(&a.name, &b.name),
        SortMethod::Size => a.size.cmp(&b.size),
        SortMethod::Modified => a.modified.cmp(&b.modified),
        SortMethod::Extension => {
            let ext_a = a.extension.as_deref().unwrap_or("");
            let ext_b = b.extension.as_deref().unwrap_or("");
            let ext_ord = natural_cmp_ignore_case(ext_a, ext_b);
            if ext_ord == Ordering::Equal {
                natural_cmp_ignore_case(&a.name, &b.name)
            } else {
                ext_ord
            }
        }
    }
}

/// Natural sort comparison that handles embedded numbers correctly.
/// "file1" < "file2" < "file10" (not lexicographic "file1" < "file10" < "file2").
/// Case-insensitive.
fn natural_cmp_ignore_case(a: &str, b: &str) -> Ordering {
    natord::compare_ignore_case(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::entry::{FileEntry, GitStatus};
    use std::path::PathBuf;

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

    #[test]
    fn test_natural_sort_order() {
        let mut entries = vec![
            make_entry("file10.txt", false, 0),
            make_entry("file2.txt", false, 0),
            make_entry("file1.txt", false, 0),
        ];
        sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
        assert_eq!(entries[0].name, "file1.txt");
        assert_eq!(entries[1].name, "file2.txt");
        assert_eq!(entries[2].name, "file10.txt");
    }

    #[test]
    fn test_dirs_first() {
        let mut entries = vec![
            make_entry("zebra.txt", false, 0),
            make_entry("alpha", true, 0),
            make_entry("beta.txt", false, 0),
            make_entry("docs", true, 0),
        ];
        sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
        assert!(entries[0].is_dir);
        assert!(entries[1].is_dir);
        assert!(!entries[2].is_dir);
        assert!(!entries[3].is_dir);
    }

    #[test]
    fn test_case_insensitive() {
        let mut entries = vec![
            make_entry("README", false, 0),
            make_entry("alpha.txt", false, 0),
            make_entry("Beta.txt", false, 0),
        ];
        sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
        assert_eq!(entries[0].name, "alpha.txt");
        assert_eq!(entries[1].name, "Beta.txt");
        assert_eq!(entries[2].name, "README");
    }

    #[test]
    fn test_descending() {
        let mut entries = vec![
            make_entry("a.txt", false, 10),
            make_entry("b.txt", false, 20),
            make_entry("c.txt", false, 5),
        ];
        sort_entries(&mut entries, SortMethod::Size, SortDirection::Descending);
        assert_eq!(entries[0].name, "b.txt");
        assert_eq!(entries[1].name, "a.txt");
        assert_eq!(entries[2].name, "c.txt");
    }

    #[test]
    fn test_sort_by_extension() {
        let mut entries = vec![
            make_entry("main.rs", false, 0),
            make_entry("readme.md", false, 0),
            make_entry("config.toml", false, 0),
        ];
        sort_entries(&mut entries, SortMethod::Extension, SortDirection::Ascending);
        assert_eq!(entries[0].name, "readme.md");
        assert_eq!(entries[1].name, "main.rs");
        assert_eq!(entries[2].name, "config.toml");
    }

    #[test]
    fn test_cycle_method() {
        let mut sorter = Sorter::default();
        assert_eq!(sorter.method, SortMethod::Name);
        sorter.cycle_method();
        assert_eq!(sorter.method, SortMethod::Size);
        sorter.cycle_method();
        assert_eq!(sorter.method, SortMethod::Modified);
        sorter.cycle_method();
        assert_eq!(sorter.method, SortMethod::Extension);
        sorter.cycle_method();
        assert_eq!(sorter.method, SortMethod::Name);
    }

    #[test]
    fn test_toggle_direction() {
        let mut sorter = Sorter::default();
        assert_eq!(sorter.direction, SortDirection::Ascending);
        sorter.toggle_direction();
        assert_eq!(sorter.direction, SortDirection::Descending);
        sorter.toggle_direction();
        assert_eq!(sorter.direction, SortDirection::Ascending);
    }
}
