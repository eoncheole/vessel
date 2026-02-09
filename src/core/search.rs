//! Search engine integration using nucleo fuzzy matcher.
//!
//! Provides fuzzy file name matching (current dir and recursive),
//! and regex-based content search using grep-searcher.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

use super::entry::FileEntry;

/// A single fuzzy match result for a file name.
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// Index into the source entries slice.
    pub index: usize,
    /// Match score (higher is better).
    pub score: u32,
    /// Character positions that matched (sorted, deduplicated).
    /// Used for highlighting matched characters in the UI.
    pub match_indices: Vec<u32>,
}

/// A single content match (line in a file).
#[derive(Debug, Clone)]
pub struct ContentMatch {
    /// Path to the file containing the match.
    pub path: PathBuf,
    /// 1-based line number.
    pub line_number: u64,
    /// The full text of the matching line (trimmed of trailing newline).
    pub line_content: String,
    /// Byte range within `line_content` that matched.
    pub match_range: Range<usize>,
}

/// Fuzzy search engine backed by nucleo-matcher.
pub struct SearchEngine {
    /// The nucleo matcher instance (reused across searches to avoid re-allocation).
    matcher: Matcher,
    /// Current query string.
    pub query: String,
    /// Whether a search is currently active.
    pub active: bool,
}

impl std::fmt::Debug for SearchEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchEngine")
            .field("query", &self.query)
            .field("active", &self.active)
            .finish()
    }
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SearchEngine {
    /// Create a new search engine with path-matching configuration.
    pub fn new() -> Self {
        Self {
            matcher: Matcher::new(Config::DEFAULT.match_paths()),
            query: String::new(),
            active: false,
        }
    }

    /// Search file names within the given entries list.
    ///
    /// Returns results sorted by score (highest first). Each result contains
    /// the index into `entries`, the match score, and character indices for
    /// highlighting.
    ///
    /// If `query` is empty, returns an empty vec.
    pub fn search_entries(&mut self, query: &str, entries: &[FileEntry]) -> Vec<SearchResult> {
        if query.is_empty() {
            return Vec::new();
        }

        let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
        let mut buf = Vec::new();
        let mut indices = Vec::new();
        let mut results = Vec::new();

        for (i, entry) in entries.iter().enumerate() {
            let haystack = Utf32Str::new(&entry.name, &mut buf);
            indices.clear();
            if let Some(score) = pattern.indices(haystack, &mut self.matcher, &mut indices) {
                indices.sort_unstable();
                indices.dedup();
                results.push(SearchResult {
                    index: i,
                    score,
                    match_indices: indices.clone(),
                });
            }
        }

        results.sort_by(|a, b| b.score.cmp(&a.score));
        results
    }

    /// Search file names recursively from `root`, respecting .gitignore.
    ///
    /// Uses the `ignore` crate's WalkBuilder for efficient traversal.
    /// The `cancel` flag can be set to `true` to abort the search early.
    ///
    /// Returns results sorted by score (highest first). The `index` field in
    /// each result corresponds to the order files were discovered (not an index
    /// into any external slice). The `path` can be recovered from `discovered_paths`.
    pub fn search_recursive(
        &mut self,
        query: &str,
        root: &Path,
        cancel: &Arc<AtomicBool>,
    ) -> Vec<(PathBuf, u32, Vec<u32>)> {
        if query.is_empty() {
            return Vec::new();
        }

        let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
        let mut buf = Vec::new();
        let mut indices = Vec::new();
        let mut results: Vec<(PathBuf, u32, Vec<u32>)> = Vec::new();

        let walker = ignore::WalkBuilder::new(root)
            .hidden(false) // include hidden files in search
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .build();

        for entry in walker {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            // Skip directories themselves; we only match file names.
            if entry.file_type().is_some_and(|ft| ft.is_dir()) {
                continue;
            }
            let path = entry.into_path();
            // Match against the path relative to root for better results.
            let display = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy();

            let haystack = Utf32Str::new(&display, &mut buf);
            indices.clear();
            if let Some(score) = pattern.indices(haystack, &mut self.matcher, &mut indices) {
                indices.sort_unstable();
                indices.dedup();
                results.push((path, score, indices.clone()));
            }
        }

        results.sort_by(|a, b| b.1.cmp(&a.1));
        results
    }

    /// Search file contents recursively using regex (grep-style).
    ///
    /// Uses `grep-searcher` and `grep-regex` for fast line-oriented search,
    /// and `ignore` crate walker for .gitignore-aware traversal.
    ///
    /// The `cancel` flag can be set to `true` to abort the search early.
    /// Returns up to `max_results` content matches.
    pub fn search_contents(
        query: &str,
        root: &Path,
        cancel: &Arc<AtomicBool>,
        max_results: usize,
    ) -> Result<Vec<ContentMatch>, anyhow::Error> {
        use grep_regex::RegexMatcher;
        use grep_searcher::Searcher;
        use grep_searcher::sinks::UTF8;

        if query.is_empty() {
            return Ok(Vec::new());
        }

        let regex_matcher = RegexMatcher::new(query)?;
        let mut searcher = Searcher::new();
        let mut results = Vec::new();

        let walker = ignore::WalkBuilder::new(root)
            .hidden(false)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .build();

        for entry in walker {
            if cancel.load(Ordering::Relaxed) || results.len() >= max_results {
                break;
            }
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            if entry.file_type().is_some_and(|ft| ft.is_dir()) {
                continue;
            }
            let path = entry.into_path();

            let path_clone = path.clone();
            let _ = searcher.search_path(
                &regex_matcher,
                &path,
                UTF8(|line_number, line_content| {
                    if results.len() >= max_results {
                        return Ok(false); // stop searching this file
                    }
                    // Find the match range within the line.
                    let match_range = find_match_range(line_content, query);
                    results.push(ContentMatch {
                        path: path_clone.clone(),
                        line_number,
                        line_content: line_content.trim_end_matches('\n').to_string(),
                        match_range,
                    });
                    Ok(true)
                }),
            );
        }

        Ok(results)
    }

    /// Clear the current search state.
    pub fn clear(&mut self) {
        self.query.clear();
        self.active = false;
    }
}

/// Find the byte range of the first occurrence of `query` in `line` (case-insensitive).
/// Falls back to 0..0 if not found (regex match might differ from literal).
fn find_match_range(line: &str, query: &str) -> Range<usize> {
    let line_lower = line.to_lowercase();
    let query_lower = query.to_lowercase();
    if let Some(start) = line_lower.find(&query_lower) {
        start..start + query.len()
    } else {
        0..0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::entry::{FileEntry, GitStatus};

    fn make_entry(name: &str) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            path: PathBuf::from(name),
            size: 0,
            is_dir: false,
            is_symlink: false,
            is_hidden: name.starts_with('.'),
            modified: None,
            permissions: None,
            git_status: GitStatus::default(),
            icon: "",
            extension: name.rsplit('.').next().map(|e| e.to_lowercase()),
        }
    }

    #[test]
    fn test_search_entries_basic() {
        let mut engine = SearchEngine::new();
        let entries = vec![
            make_entry("main.rs"),
            make_entry("lib.rs"),
            make_entry("Cargo.toml"),
            make_entry("README.md"),
        ];

        let results = engine.search_entries("main", &entries);
        assert!(!results.is_empty());
        assert_eq!(results[0].index, 0); // "main.rs" should be the top match
    }

    #[test]
    fn test_search_entries_fuzzy() {
        let mut engine = SearchEngine::new();
        let entries = vec![
            make_entry("file_manager.rs"),
            make_entry("filter.rs"),
            make_entry("README.md"),
        ];

        let results = engine.search_entries("fmr", &entries);
        // "file_manager.rs" should match "f...m...r" fuzzily
        assert!(!results.is_empty());
    }

    #[test]
    fn test_search_entries_empty_query() {
        let mut engine = SearchEngine::new();
        let entries = vec![make_entry("main.rs")];
        let results = engine.search_entries("", &entries);
        assert!(results.is_empty());
    }

    #[test]
    fn test_search_entries_no_match() {
        let mut engine = SearchEngine::new();
        let entries = vec![make_entry("main.rs"), make_entry("lib.rs")];
        let results = engine.search_entries("zzzzzzz", &entries);
        assert!(results.is_empty());
    }

    #[test]
    fn test_search_entries_match_indices() {
        let mut engine = SearchEngine::new();
        let entries = vec![make_entry("main.rs")];
        let results = engine.search_entries("mn", &entries);
        if !results.is_empty() {
            // Indices should be sorted and deduplicated
            let indices = &results[0].match_indices;
            for window in indices.windows(2) {
                assert!(window[0] < window[1], "indices should be sorted");
            }
        }
    }

    #[test]
    fn test_search_results_sorted_by_score() {
        let mut engine = SearchEngine::new();
        let entries = vec![
            make_entry("xmainx.rs"),
            make_entry("main.rs"),
            make_entry("my_main_file.rs"),
        ];
        let results = engine.search_entries("main", &entries);
        // Results should be sorted by score descending.
        for window in results.windows(2) {
            assert!(window[0].score >= window[1].score);
        }
    }

    #[test]
    fn test_find_match_range() {
        let range = find_match_range("Hello World", "world");
        assert_eq!(range, 6..11);

        let range = find_match_range("no match here", "xyz");
        assert_eq!(range, 0..0);
    }
}
