//! Filter predicates for file entries.
//!
//! Supports filtering by extension, size, modification date, hidden status,
//! and glob patterns. Predicates are combined with AND logic.

use std::time::Duration;

use chrono::Local;

use super::entry::FileEntry;

/// Individual filter predicate.
#[derive(Debug, Clone)]
pub enum FilterPredicate {
    /// Match files with a given extension (case-insensitive).
    Extension(String),
    /// Match files larger than N bytes.
    SizeGreaterThan(u64),
    /// Match files smaller than N bytes.
    SizeLessThan(u64),
    /// Match files modified within the given duration from now.
    ModifiedWithin(Duration),
    /// Match files modified longer ago than the given duration.
    ModifiedBefore(Duration),
    /// Glob pattern matched against the file name.
    GlobPattern(glob::Pattern),
    /// Simple substring match against the file name (case-insensitive).
    NameContains(String),
}

/// Error returned when parsing a filter string fails.
#[derive(Debug, Clone)]
pub struct FilterError {
    pub message: String,
}

impl std::fmt::Display for FilterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "filter error: {}", self.message)
    }
}

impl std::error::Error for FilterError {}

/// A collection of filter predicates applied to file entries.
#[derive(Debug, Clone)]
pub struct Filter {
    /// Active filter predicates (combined with AND).
    pub predicates: Vec<FilterPredicate>,
    /// Whether to show hidden files.
    pub show_hidden: bool,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            predicates: Vec::new(),
            show_hidden: false,
        }
    }
}

impl Filter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse a filter string into a predicate.
    ///
    /// Supported formats:
    /// - `"fe .rs"` or `"fe rs"` — filter by extension
    /// - `"fs >1MB"` — files larger than 1MB
    /// - `"fs <1KB"` — files smaller than 1KB
    /// - `"fd <7d"` — modified within 7 days
    /// - `"fd >30d"` — modified more than 30 days ago
    /// - `"*.rs"` — glob pattern
    /// - anything else — substring match
    pub fn parse(input: &str) -> Result<FilterPredicate, FilterError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(FilterError {
                message: "empty filter".to_string(),
            });
        }

        // Extension filter: "fe .rs" or "fe rs"
        if let Some(ext) = input.strip_prefix("fe ") {
            let ext = ext.trim().trim_start_matches('.');
            if ext.is_empty() {
                return Err(FilterError {
                    message: "empty extension".to_string(),
                });
            }
            return Ok(FilterPredicate::Extension(ext.to_lowercase()));
        }

        // Size filter: "fs >1MB" or "fs <1KB"
        if let Some(size_expr) = input.strip_prefix("fs ") {
            let size_expr = size_expr.trim();
            if let Some(gt) = size_expr.strip_prefix('>') {
                let bytes = parse_size(gt.trim())?;
                return Ok(FilterPredicate::SizeGreaterThan(bytes));
            }
            if let Some(lt) = size_expr.strip_prefix('<') {
                let bytes = parse_size(lt.trim())?;
                return Ok(FilterPredicate::SizeLessThan(bytes));
            }
            return Err(FilterError {
                message: "size filter requires > or < prefix (e.g. 'fs >1MB')".to_string(),
            });
        }

        // Date filter: "fd <7d" or "fd >30d"
        if let Some(date_expr) = input.strip_prefix("fd ") {
            let date_expr = date_expr.trim();
            if let Some(within) = date_expr.strip_prefix('<') {
                let dur = parse_duration(within.trim())?;
                return Ok(FilterPredicate::ModifiedWithin(dur));
            }
            if let Some(before) = date_expr.strip_prefix('>') {
                let dur = parse_duration(before.trim())?;
                return Ok(FilterPredicate::ModifiedBefore(dur));
            }
            return Err(FilterError {
                message: "date filter requires > or < prefix (e.g. 'fd <7d')".to_string(),
            });
        }

        // Glob pattern (contains * or ?)
        if input.contains('*') || input.contains('?') {
            let pattern = glob::Pattern::new(input).map_err(|e| FilterError {
                message: format!("invalid glob: {e}"),
            })?;
            return Ok(FilterPredicate::GlobPattern(pattern));
        }

        // Fallback: substring match
        Ok(FilterPredicate::NameContains(input.to_lowercase()))
    }

    /// Add a predicate to the filter.
    pub fn add(&mut self, predicate: FilterPredicate) {
        self.predicates.push(predicate);
    }

    /// Remove a predicate by index.
    pub fn remove(&mut self, index: usize) {
        if index < self.predicates.len() {
            self.predicates.remove(index);
        }
    }

    /// Clear all predicates.
    pub fn clear(&mut self) {
        self.predicates.clear();
    }

    /// Test if a file entry matches all active predicates.
    pub fn matches(&self, entry: &FileEntry) -> bool {
        // Hidden file check.
        if !self.show_hidden && entry.is_hidden {
            return false;
        }

        // All predicates must match (AND logic).
        self.predicates.iter().all(|p| predicate_matches(p, entry))
    }

    /// Filter a slice of entries, returning indices of matching entries.
    pub fn apply(&self, entries: &[FileEntry]) -> Vec<usize> {
        entries
            .iter()
            .enumerate()
            .filter(|(_, e)| self.matches(e))
            .map(|(i, _)| i)
            .collect()
    }
}

fn predicate_matches(predicate: &FilterPredicate, entry: &FileEntry) -> bool {
    match predicate {
        FilterPredicate::Extension(ext) => entry
            .extension
            .as_ref()
            .is_some_and(|e| e.eq_ignore_ascii_case(ext)),
        FilterPredicate::SizeGreaterThan(size) => entry.size > *size,
        FilterPredicate::SizeLessThan(size) => entry.size < *size,
        FilterPredicate::ModifiedWithin(dur) => {
            if let Some(modified) = entry.modified {
                let now = Local::now();
                let elapsed = now.signed_duration_since(modified);
                elapsed.num_seconds() >= 0
                    && elapsed.num_seconds() < dur.as_secs() as i64
            } else {
                false
            }
        }
        FilterPredicate::ModifiedBefore(dur) => {
            if let Some(modified) = entry.modified {
                let now = Local::now();
                let elapsed = now.signed_duration_since(modified);
                elapsed.num_seconds() >= dur.as_secs() as i64
            } else {
                false
            }
        }
        FilterPredicate::GlobPattern(pattern) => pattern.matches(&entry.name),
        FilterPredicate::NameContains(substr) => entry.name.to_lowercase().contains(substr),
    }
}

/// Parse a size string like "1MB", "500KB", "2GB", "1024B".
fn parse_size(s: &str) -> Result<u64, FilterError> {
    let s = s.trim();
    let (num_str, unit) = split_number_unit(s)?;
    let num: f64 = num_str.parse().map_err(|_| FilterError {
        message: format!("invalid number: {num_str}"),
    })?;

    let multiplier: u64 = match unit.to_uppercase().as_str() {
        "B" | "" => 1,
        "KB" | "K" => 1024,
        "MB" | "M" => 1024 * 1024,
        "GB" | "G" => 1024 * 1024 * 1024,
        "TB" | "T" => 1024 * 1024 * 1024 * 1024,
        _ => {
            return Err(FilterError {
                message: format!("unknown size unit: {unit}"),
            })
        }
    };

    Ok((num * multiplier as f64) as u64)
}

/// Parse a duration string like "7d", "2w", "24h", "30m".
fn parse_duration(s: &str) -> Result<Duration, FilterError> {
    let s = s.trim();
    let (num_str, unit) = split_number_unit(s)?;
    let num: u64 = num_str.parse().map_err(|_| FilterError {
        message: format!("invalid number: {num_str}"),
    })?;

    let secs = match unit {
        "m" => num * 60,
        "h" => num * 3600,
        "d" | "" => num * 86400,
        "w" => num * 7 * 86400,
        _ => {
            return Err(FilterError {
                message: format!("unknown duration unit: {unit} (use m/h/d/w)"),
            })
        }
    };

    Ok(Duration::from_secs(secs))
}

/// Split "123MB" into ("123", "MB").
fn split_number_unit(s: &str) -> Result<(&str, &str), FilterError> {
    let boundary = s
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let num = &s[..boundary];
    let unit = &s[boundary..];
    if num.is_empty() {
        return Err(FilterError {
            message: format!("expected a number in: {s}"),
        });
    }
    Ok((num, unit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::entry::{FileEntry, GitStatus};
    use std::path::PathBuf;

    fn make_entry(name: &str, size: u64, is_hidden: bool) -> FileEntry {
        let extension = name.rsplit('.').next().map(|e| e.to_lowercase());
        FileEntry {
            name: name.to_string(),
            path: PathBuf::from(name),
            size,
            is_dir: false,
            is_symlink: false,
            is_hidden,
            modified: None,
            permissions: None,
            git_status: GitStatus::default(),
            icon: "",
            extension,
        }
    }

    #[test]
    fn test_parse_extension() {
        let pred = Filter::parse("fe .rs").unwrap();
        assert!(matches!(pred, FilterPredicate::Extension(e) if e == "rs"));

        let pred = Filter::parse("fe rs").unwrap();
        assert!(matches!(pred, FilterPredicate::Extension(e) if e == "rs"));
    }

    #[test]
    fn test_parse_size() {
        let pred = Filter::parse("fs >1MB").unwrap();
        assert!(matches!(pred, FilterPredicate::SizeGreaterThan(s) if s == 1024 * 1024));

        let pred = Filter::parse("fs <1KB").unwrap();
        assert!(matches!(pred, FilterPredicate::SizeLessThan(s) if s == 1024));
    }

    #[test]
    fn test_parse_duration() {
        let pred = Filter::parse("fd <7d").unwrap();
        assert!(
            matches!(pred, FilterPredicate::ModifiedWithin(d) if d == Duration::from_secs(7 * 86400))
        );

        let pred = Filter::parse("fd >30d").unwrap();
        assert!(
            matches!(pred, FilterPredicate::ModifiedBefore(d) if d == Duration::from_secs(30 * 86400))
        );
    }

    #[test]
    fn test_parse_glob() {
        let pred = Filter::parse("*.rs").unwrap();
        assert!(matches!(pred, FilterPredicate::GlobPattern(_)));
    }

    #[test]
    fn test_parse_substring() {
        let pred = Filter::parse("main").unwrap();
        assert!(matches!(pred, FilterPredicate::NameContains(s) if s == "main"));
    }

    #[test]
    fn test_filter_extension() {
        let mut filter = Filter::new();
        filter.show_hidden = true;
        filter.add(Filter::parse("fe rs").unwrap());

        let rs = make_entry("main.rs", 100, false);
        let txt = make_entry("readme.txt", 100, false);
        assert!(filter.matches(&rs));
        assert!(!filter.matches(&txt));
    }

    #[test]
    fn test_filter_hidden() {
        let filter = Filter::new(); // show_hidden = false

        let visible = make_entry("file.txt", 100, false);
        let hidden = make_entry(".config", 100, true);
        assert!(filter.matches(&visible));
        assert!(!filter.matches(&hidden));
    }

    #[test]
    fn test_filter_size() {
        let mut filter = Filter::new();
        filter.show_hidden = true;
        filter.add(Filter::parse("fs >1KB").unwrap());

        let big = make_entry("big.bin", 2048, false);
        let small = make_entry("small.txt", 512, false);
        assert!(filter.matches(&big));
        assert!(!filter.matches(&small));
    }

    #[test]
    fn test_filter_glob() {
        let mut filter = Filter::new();
        filter.show_hidden = true;
        filter.add(Filter::parse("*.rs").unwrap());

        let rs = make_entry("main.rs", 100, false);
        let txt = make_entry("readme.txt", 100, false);
        assert!(filter.matches(&rs));
        assert!(!filter.matches(&txt));
    }

    #[test]
    fn test_filter_apply() {
        let mut filter = Filter::new();
        filter.show_hidden = true;
        filter.add(Filter::parse("fe rs").unwrap());

        let entries = vec![
            make_entry("main.rs", 100, false),
            make_entry("readme.txt", 100, false),
            make_entry("lib.rs", 100, false),
        ];
        let indices = filter.apply(&entries);
        assert_eq!(indices, vec![0, 2]);
    }

    #[test]
    fn test_multiple_predicates_and() {
        let mut filter = Filter::new();
        filter.show_hidden = true;
        filter.add(Filter::parse("fe rs").unwrap());
        filter.add(Filter::parse("fs >500").unwrap());

        let big_rs = make_entry("main.rs", 1000, false);
        let small_rs = make_entry("lib.rs", 100, false);
        let big_txt = make_entry("readme.txt", 1000, false);
        assert!(filter.matches(&big_rs));
        assert!(!filter.matches(&small_rs));
        assert!(!filter.matches(&big_txt));
    }
}
