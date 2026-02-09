//! Nerd Font icon mapping for file types.

/// Get the Nerd Font icon for a file entry.
pub fn icon_for_file(
    name: &str,
    extension: Option<&str>,
    is_dir: bool,
    is_symlink: bool,
    is_executable: bool,
) -> &'static str {
    if is_dir {
        return "\u{f07b}"; // 
    }
    if is_symlink {
        return "\u{f0c1}"; // 
    }

    // Exact filename matches
    let lower_name = name.to_ascii_lowercase();
    match lower_name.as_str() {
        "dockerfile" | "containerfile" => return "\u{f308}",  // 
        "makefile" | "justfile" => return "\u{f085}",          // 
        ".gitignore" | ".gitconfig" | ".gitmodules" => return "\u{e702}", // 
        "cargo.toml" | "cargo.lock" => return "\u{e7a8}",     // 
        "license" | "licence" | "license.md" | "licence.md" => return "\u{f0219}", // 󰈙
        "readme" | "readme.md" | "readme.txt" => return "\u{f48a}", // 
        ".env" | ".env.local" | ".env.example" => return "\u{f462}", // 
        "package.json" => return "\u{e718}",                    // 
        "tsconfig.json" => return "\u{e628}",                   // 
        "go.mod" | "go.sum" => return "\u{e626}",              // 
        _ => {}
    }

    // Extension-based matching
    if let Some(ext) = extension {
        match ext {
            // Rust
            "rs" => "\u{e7a8}",    // 
            // Python
            "py" | "pyi" | "pyw" => "\u{e73c}", // 
            // JavaScript
            "js" | "mjs" | "cjs" => "\u{e74e}", // 
            // TypeScript
            "ts" | "mts" | "cts" => "\u{e628}", // 
            // JSX / TSX
            "jsx" | "tsx" => "\u{e7ba}", // 
            // Go
            "go" => "\u{e626}",    // 
            // C
            "c" | "h" => "\u{e61e}", // 
            // C++
            "cpp" | "cc" | "cxx" | "hpp" | "hxx" => "\u{e61d}", // 
            // Java
            "java" | "jar" | "class" => "\u{e738}", // 
            // Ruby
            "rb" | "erb" | "gemspec" => "\u{e791}", // 
            // PHP
            "php" => "\u{e73d}",   // 
            // Swift
            "swift" => "\u{e755}", // 
            // Kotlin
            "kt" | "kts" => "\u{e634}", // 
            // Scala
            "scala" | "sbt" => "\u{e737}", // 
            // Lua
            "lua" => "\u{e620}",   // 
            // Shell
            "sh" | "bash" | "zsh" | "fish" => "\u{e795}", // 
            // Markdown
            "md" | "mdx" | "markdown" => "\u{e73e}", // 
            // JSON
            "json" | "jsonc" | "json5" => "\u{e60b}", // 
            // TOML
            "toml" => "\u{e6b2}",  // 
            // YAML
            "yml" | "yaml" => "\u{e6a8}", // 
            // XML
            "xml" | "xsl" | "xslt" => "\u{f05c0}", // 󰗀
            // HTML
            "html" | "htm" | "xhtml" => "\u{e736}", // 
            // CSS / SCSS / LESS
            "css" => "\u{e749}",   // 
            "scss" | "sass" | "less" => "\u{e74b}", // 
            // SQL
            "sql" => "\u{e706}",   // 
            // Vim
            "vim" => "\u{e62b}",   // 
            // Nix
            "nix" => "\u{f313}",   // 
            // Docker
            "dockerfile" => "\u{f308}", // 
            // Config files
            "conf" | "cfg" | "ini" | "env" => "\u{e615}", // 
            // Images
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "webp" | "ico" | "tiff" => "\u{f03e}", // 
            // Video
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" => "\u{f03d}", // 
            // Audio
            "mp3" | "flac" | "wav" | "ogg" | "aac" | "wma" | "m4a" => "\u{f001}", // 
            // Archives
            "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" | "rar" | "zst" => "\u{f410}", // 
            // PDF
            "pdf" => "\u{f1c1}",   // 
            // Documents
            "doc" | "docx" | "odt" => "\u{f1c2}", // 
            "xls" | "xlsx" | "ods" | "csv" => "\u{f1c3}", // 
            "ppt" | "pptx" | "odp" => "\u{f1c4}", // 
            // Lock files
            "lock" => "\u{f023}",  // 
            // Log files
            "log" => "\u{f18d}",   // 
            // Binary / object files
            "o" | "so" | "dylib" | "dll" | "exe" => "\u{eae8}", // 
            // Diff / patch
            "diff" | "patch" => "\u{f440}", // 
            _ => {
                if is_executable {
                    "\u{f489}" // 
                } else {
                    "\u{f15b}" // 
                }
            }
        }
    } else if is_executable {
        "\u{f489}" // 
    } else {
        "\u{f15b}" // 
    }
}

/// Icon for an open directory.
pub fn icon_dir_open() -> &'static str {
    "\u{f07c}" // 
}

/// Icon for a closed directory.
pub fn icon_dir_closed() -> &'static str {
    "\u{f07b}" // 
}
