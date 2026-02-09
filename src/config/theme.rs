//! Theme definitions with color palettes.

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Theme {
    pub name: String,
    pub bg: ThemeColor,
    pub fg: ThemeColor,
    pub accent: ThemeColor,
    pub accent_dim: ThemeColor,
    pub border_focused: ThemeColor,
    pub border_unfocused: ThemeColor,
    pub cursor_bg: ThemeColor,
    pub cursor_fg: ThemeColor,
    pub selected_bg: ThemeColor,
    pub selected_fg: ThemeColor,
    pub status_bar: StatusBarTheme,
    pub file_colors: FileColorTheme,
    pub git: GitTheme,
    pub preview: PreviewTheme,
    pub search: SearchTheme,
    pub breadcrumb: BreadcrumbTheme,
    pub messages: MessageTheme,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum ThemeColor {
    Hex(String),
    Rgb { r: u8, g: u8, b: u8 },
}

impl ThemeColor {
    pub const fn hex(r: u8, g: u8, b: u8) -> Self {
        ThemeColor::Rgb { r, g, b }
    }

    pub fn to_color(&self) -> Color {
        match self {
            ThemeColor::Hex(s) => {
                let s = s.trim_start_matches('#');
                if s.len() == 6 {
                    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
                    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
                    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
                    Color::Rgb(r, g, b)
                } else {
                    Color::Reset
                }
            }
            ThemeColor::Rgb { r, g, b } => Color::Rgb(*r, *g, *b),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StatusBarTheme {
    pub bg: ThemeColor,
    pub fg: ThemeColor,
    pub mode_normal: ThemeColor,
    pub mode_visual: ThemeColor,
    pub mode_search: ThemeColor,
    pub mode_command: ThemeColor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FileColorTheme {
    pub directory: ThemeColor,
    pub symlink: ThemeColor,
    pub executable: ThemeColor,
    pub hidden: ThemeColor,
    pub media: ThemeColor,
    pub archive: ThemeColor,
    pub document: ThemeColor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitTheme {
    pub modified: ThemeColor,
    pub staged: ThemeColor,
    pub untracked: ThemeColor,
    pub ignored: ThemeColor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PreviewTheme {
    pub line_number: ThemeColor,
    pub bg: ThemeColor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchTheme {
    pub match_fg: ThemeColor,
    pub highlight_bg: ThemeColor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BreadcrumbTheme {
    pub fg: ThemeColor,
    pub separator: ThemeColor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessageTheme {
    pub error: ThemeColor,
    pub warning: ThemeColor,
    pub info: ThemeColor,
    pub success: ThemeColor,
}

pub const THEME_NAMES: &[&str] = &[
    "catppuccin-mocha", "tokyo-night", "gruvbox-dark", "nord",
    "dracula", "one-dark", "rose-pine", "kanagawa",
];

impl Theme {
    pub fn by_name(name: &str) -> Self {
        match name {
            "catppuccin-mocha" => Self::catppuccin_mocha(),
            "tokyo-night" => Self::tokyo_night(),
            "gruvbox-dark" => Self::gruvbox_dark(),
            "nord" => Self::nord(),
            "dracula" => Self::dracula(),
            "one-dark" => Self::one_dark(),
            "rose-pine" => Self::rose_pine(),
            "kanagawa" => Self::kanagawa(),
            _ => Self::catppuccin_mocha(),
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            name: "catppuccin-mocha".into(),
            bg: ThemeColor::hex(0x1E, 0x1E, 0x2E),
            fg: ThemeColor::hex(0xCD, 0xD6, 0xF4),
            accent: ThemeColor::hex(0x89, 0xB4, 0xFA),
            accent_dim: ThemeColor::hex(0x45, 0x47, 0x5A),
            border_focused: ThemeColor::hex(0x89, 0xB4, 0xFA),
            border_unfocused: ThemeColor::hex(0x31, 0x32, 0x44),
            cursor_bg: ThemeColor::hex(0x58, 0x5B, 0x70),
            cursor_fg: ThemeColor::hex(0xCD, 0xD6, 0xF4),
            selected_bg: ThemeColor::hex(0x45, 0x47, 0x5A),
            selected_fg: ThemeColor::hex(0xCD, 0xD6, 0xF4),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x18, 0x18, 0x25),
                fg: ThemeColor::hex(0xBA, 0xC2, 0xDE),
                mode_normal: ThemeColor::hex(0x89, 0xB4, 0xFA),
                mode_visual: ThemeColor::hex(0xCB, 0xA6, 0xF7),
                mode_search: ThemeColor::hex(0xF9, 0xE2, 0xAF),
                mode_command: ThemeColor::hex(0xA6, 0xE3, 0xA1),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x89, 0xB4, 0xFA),
                symlink: ThemeColor::hex(0xF5, 0xC2, 0xE7),
                executable: ThemeColor::hex(0xA6, 0xE3, 0xA1),
                hidden: ThemeColor::hex(0x6C, 0x70, 0x86),
                media: ThemeColor::hex(0xF5, 0xC2, 0xE7),
                archive: ThemeColor::hex(0xFA, 0xB3, 0x87),
                document: ThemeColor::hex(0x94, 0xE2, 0xD5),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xFA, 0xB3, 0x87),
                staged: ThemeColor::hex(0xA6, 0xE3, 0xA1),
                untracked: ThemeColor::hex(0xF9, 0xE2, 0xAF),
                ignored: ThemeColor::hex(0x6C, 0x70, 0x86),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x6C, 0x70, 0x86),
                bg: ThemeColor::hex(0x1E, 0x1E, 0x2E),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x1E, 0x1E, 0x2E),
                highlight_bg: ThemeColor::hex(0xF9, 0xE2, 0xAF),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xBA, 0xC2, 0xDE),
                separator: ThemeColor::hex(0x6C, 0x70, 0x86),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xF3, 0x8B, 0xA8),
                warning: ThemeColor::hex(0xF9, 0xE2, 0xAF),
                info: ThemeColor::hex(0x89, 0xDC, 0xEB),
                success: ThemeColor::hex(0xA6, 0xE3, 0xA1),
            },
        }
    }

    pub fn tokyo_night() -> Self {
        Self {
            name: "tokyo-night".into(),
            bg: ThemeColor::hex(0x1A, 0x1B, 0x26),
            fg: ThemeColor::hex(0xC0, 0xCA, 0xF5),
            accent: ThemeColor::hex(0x7A, 0xA2, 0xF7),
            accent_dim: ThemeColor::hex(0x3D, 0x59, 0xA1),
            border_focused: ThemeColor::hex(0x7A, 0xA2, 0xF7),
            border_unfocused: ThemeColor::hex(0x29, 0x2E, 0x42),
            cursor_bg: ThemeColor::hex(0x29, 0x2E, 0x42),
            cursor_fg: ThemeColor::hex(0xC0, 0xCA, 0xF5),
            selected_bg: ThemeColor::hex(0x28, 0x34, 0x57),
            selected_fg: ThemeColor::hex(0xC0, 0xCA, 0xF5),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x16, 0x16, 0x1E),
                fg: ThemeColor::hex(0xA9, 0xB1, 0xD6),
                mode_normal: ThemeColor::hex(0x7A, 0xA2, 0xF7),
                mode_visual: ThemeColor::hex(0xBB, 0x9A, 0xF7),
                mode_search: ThemeColor::hex(0xE0, 0xAF, 0x68),
                mode_command: ThemeColor::hex(0x9E, 0xCE, 0x6A),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x7A, 0xA2, 0xF7),
                symlink: ThemeColor::hex(0xBB, 0x9A, 0xF7),
                executable: ThemeColor::hex(0x9E, 0xCE, 0x6A),
                hidden: ThemeColor::hex(0x56, 0x5F, 0x89),
                media: ThemeColor::hex(0xFF, 0x79, 0xC6),
                archive: ThemeColor::hex(0xFF, 0x9E, 0x64),
                document: ThemeColor::hex(0x7D, 0xCF, 0xFF),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xFF, 0x9E, 0x64),
                staged: ThemeColor::hex(0x9E, 0xCE, 0x6A),
                untracked: ThemeColor::hex(0xE0, 0xAF, 0x68),
                ignored: ThemeColor::hex(0x56, 0x5F, 0x89),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x3B, 0x42, 0x61),
                bg: ThemeColor::hex(0x1A, 0x1B, 0x26),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x1A, 0x1B, 0x26),
                highlight_bg: ThemeColor::hex(0xE0, 0xAF, 0x68),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xA9, 0xB1, 0xD6),
                separator: ThemeColor::hex(0x56, 0x5F, 0x89),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xF7, 0x76, 0x8E),
                warning: ThemeColor::hex(0xE0, 0xAF, 0x68),
                info: ThemeColor::hex(0x7D, 0xCF, 0xFF),
                success: ThemeColor::hex(0x9E, 0xCE, 0x6A),
            },
        }
    }

    pub fn gruvbox_dark() -> Self {
        Self {
            name: "gruvbox-dark".into(),
            bg: ThemeColor::hex(0x28, 0x28, 0x28),
            fg: ThemeColor::hex(0xEB, 0xDB, 0xB2),
            accent: ThemeColor::hex(0xFA, 0xBD, 0x2F),
            accent_dim: ThemeColor::hex(0x50, 0x49, 0x45),
            border_focused: ThemeColor::hex(0xFA, 0xBD, 0x2F),
            border_unfocused: ThemeColor::hex(0x3C, 0x38, 0x36),
            cursor_bg: ThemeColor::hex(0x50, 0x49, 0x45),
            cursor_fg: ThemeColor::hex(0xEB, 0xDB, 0xB2),
            selected_bg: ThemeColor::hex(0x3C, 0x38, 0x36),
            selected_fg: ThemeColor::hex(0xEB, 0xDB, 0xB2),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x1D, 0x20, 0x21),
                fg: ThemeColor::hex(0xD5, 0xC4, 0xA1),
                mode_normal: ThemeColor::hex(0xFA, 0xBD, 0x2F),
                mode_visual: ThemeColor::hex(0xD3, 0x86, 0x9B),
                mode_search: ThemeColor::hex(0xFE, 0x80, 0x19),
                mode_command: ThemeColor::hex(0xB8, 0xBB, 0x26),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x83, 0xA5, 0x98),
                symlink: ThemeColor::hex(0xD3, 0x86, 0x9B),
                executable: ThemeColor::hex(0xB8, 0xBB, 0x26),
                hidden: ThemeColor::hex(0x92, 0x83, 0x74),
                media: ThemeColor::hex(0xD3, 0x86, 0x9B),
                archive: ThemeColor::hex(0xFE, 0x80, 0x19),
                document: ThemeColor::hex(0x83, 0xA5, 0x98),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xFE, 0x80, 0x19),
                staged: ThemeColor::hex(0xB8, 0xBB, 0x26),
                untracked: ThemeColor::hex(0xFA, 0xBD, 0x2F),
                ignored: ThemeColor::hex(0x92, 0x83, 0x74),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x66, 0x5C, 0x54),
                bg: ThemeColor::hex(0x28, 0x28, 0x28),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x28, 0x28, 0x28),
                highlight_bg: ThemeColor::hex(0xFA, 0xBD, 0x2F),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xD5, 0xC4, 0xA1),
                separator: ThemeColor::hex(0x92, 0x83, 0x74),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xFB, 0x49, 0x34),
                warning: ThemeColor::hex(0xFA, 0xBD, 0x2F),
                info: ThemeColor::hex(0x83, 0xA5, 0x98),
                success: ThemeColor::hex(0xB8, 0xBB, 0x26),
            },
        }
    }

    pub fn nord() -> Self {
        Self {
            name: "nord".into(),
            bg: ThemeColor::hex(0x2E, 0x34, 0x40),
            fg: ThemeColor::hex(0xEC, 0xEF, 0xF4),
            accent: ThemeColor::hex(0x88, 0xC0, 0xD0),
            accent_dim: ThemeColor::hex(0x4C, 0x56, 0x6A),
            border_focused: ThemeColor::hex(0x88, 0xC0, 0xD0),
            border_unfocused: ThemeColor::hex(0x3B, 0x42, 0x52),
            cursor_bg: ThemeColor::hex(0x43, 0x4C, 0x5E),
            cursor_fg: ThemeColor::hex(0xEC, 0xEF, 0xF4),
            selected_bg: ThemeColor::hex(0x3B, 0x42, 0x52),
            selected_fg: ThemeColor::hex(0xEC, 0xEF, 0xF4),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x3B, 0x42, 0x52),
                fg: ThemeColor::hex(0xD8, 0xDE, 0xE9),
                mode_normal: ThemeColor::hex(0x88, 0xC0, 0xD0),
                mode_visual: ThemeColor::hex(0xB4, 0x8E, 0xAD),
                mode_search: ThemeColor::hex(0xEB, 0xCB, 0x8B),
                mode_command: ThemeColor::hex(0xA3, 0xBE, 0x8C),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x81, 0xA1, 0xC1),
                symlink: ThemeColor::hex(0xB4, 0x8E, 0xAD),
                executable: ThemeColor::hex(0xA3, 0xBE, 0x8C),
                hidden: ThemeColor::hex(0x4C, 0x56, 0x6A),
                media: ThemeColor::hex(0xB4, 0x8E, 0xAD),
                archive: ThemeColor::hex(0xD0, 0x87, 0x70),
                document: ThemeColor::hex(0x8F, 0xBC, 0xBB),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xD0, 0x87, 0x70),
                staged: ThemeColor::hex(0xA3, 0xBE, 0x8C),
                untracked: ThemeColor::hex(0xEB, 0xCB, 0x8B),
                ignored: ThemeColor::hex(0x4C, 0x56, 0x6A),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x4C, 0x56, 0x6A),
                bg: ThemeColor::hex(0x2E, 0x34, 0x40),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x2E, 0x34, 0x40),
                highlight_bg: ThemeColor::hex(0xEB, 0xCB, 0x8B),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xD8, 0xDE, 0xE9),
                separator: ThemeColor::hex(0x4C, 0x56, 0x6A),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xBF, 0x61, 0x6A),
                warning: ThemeColor::hex(0xEB, 0xCB, 0x8B),
                info: ThemeColor::hex(0x88, 0xC0, 0xD0),
                success: ThemeColor::hex(0xA3, 0xBE, 0x8C),
            },
        }
    }

    pub fn dracula() -> Self {
        Self {
            name: "dracula".into(),
            bg: ThemeColor::hex(0x28, 0x2A, 0x36),
            fg: ThemeColor::hex(0xF8, 0xF8, 0xF2),
            accent: ThemeColor::hex(0xBD, 0x93, 0xF9),
            accent_dim: ThemeColor::hex(0x44, 0x47, 0x5A),
            border_focused: ThemeColor::hex(0xBD, 0x93, 0xF9),
            border_unfocused: ThemeColor::hex(0x44, 0x47, 0x5A),
            cursor_bg: ThemeColor::hex(0x44, 0x47, 0x5A),
            cursor_fg: ThemeColor::hex(0xF8, 0xF8, 0xF2),
            selected_bg: ThemeColor::hex(0x44, 0x47, 0x5A),
            selected_fg: ThemeColor::hex(0xF8, 0xF8, 0xF2),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x21, 0x22, 0x2C),
                fg: ThemeColor::hex(0xF8, 0xF8, 0xF2),
                mode_normal: ThemeColor::hex(0xBD, 0x93, 0xF9),
                mode_visual: ThemeColor::hex(0xFF, 0x79, 0xC6),
                mode_search: ThemeColor::hex(0xF1, 0xFA, 0x8C),
                mode_command: ThemeColor::hex(0x50, 0xFA, 0x7B),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0xBD, 0x93, 0xF9),
                symlink: ThemeColor::hex(0x8B, 0xE9, 0xFD),
                executable: ThemeColor::hex(0x50, 0xFA, 0x7B),
                hidden: ThemeColor::hex(0x62, 0x72, 0xA4),
                media: ThemeColor::hex(0xFF, 0x79, 0xC6),
                archive: ThemeColor::hex(0xFF, 0xB8, 0x6C),
                document: ThemeColor::hex(0x8B, 0xE9, 0xFD),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xFF, 0xB8, 0x6C),
                staged: ThemeColor::hex(0x50, 0xFA, 0x7B),
                untracked: ThemeColor::hex(0xF1, 0xFA, 0x8C),
                ignored: ThemeColor::hex(0x62, 0x72, 0xA4),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x62, 0x72, 0xA4),
                bg: ThemeColor::hex(0x28, 0x2A, 0x36),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x28, 0x2A, 0x36),
                highlight_bg: ThemeColor::hex(0xF1, 0xFA, 0x8C),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xF8, 0xF8, 0xF2),
                separator: ThemeColor::hex(0x62, 0x72, 0xA4),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xFF, 0x55, 0x55),
                warning: ThemeColor::hex(0xF1, 0xFA, 0x8C),
                info: ThemeColor::hex(0x8B, 0xE9, 0xFD),
                success: ThemeColor::hex(0x50, 0xFA, 0x7B),
            },
        }
    }

    pub fn one_dark() -> Self {
        Self {
            name: "one-dark".into(),
            bg: ThemeColor::hex(0x28, 0x2C, 0x34),
            fg: ThemeColor::hex(0xAB, 0xB2, 0xBF),
            accent: ThemeColor::hex(0x61, 0xAF, 0xEF),
            accent_dim: ThemeColor::hex(0x3E, 0x44, 0x52),
            border_focused: ThemeColor::hex(0x61, 0xAF, 0xEF),
            border_unfocused: ThemeColor::hex(0x3E, 0x44, 0x52),
            cursor_bg: ThemeColor::hex(0x3E, 0x44, 0x52),
            cursor_fg: ThemeColor::hex(0xAB, 0xB2, 0xBF),
            selected_bg: ThemeColor::hex(0x3E, 0x44, 0x52),
            selected_fg: ThemeColor::hex(0xAB, 0xB2, 0xBF),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x21, 0x25, 0x2B),
                fg: ThemeColor::hex(0xAB, 0xB2, 0xBF),
                mode_normal: ThemeColor::hex(0x61, 0xAF, 0xEF),
                mode_visual: ThemeColor::hex(0xC6, 0x78, 0xDD),
                mode_search: ThemeColor::hex(0xE5, 0xC0, 0x7B),
                mode_command: ThemeColor::hex(0x98, 0xC3, 0x79),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x61, 0xAF, 0xEF),
                symlink: ThemeColor::hex(0xC6, 0x78, 0xDD),
                executable: ThemeColor::hex(0x98, 0xC3, 0x79),
                hidden: ThemeColor::hex(0x5C, 0x63, 0x70),
                media: ThemeColor::hex(0xC6, 0x78, 0xDD),
                archive: ThemeColor::hex(0xE5, 0xC0, 0x7B),
                document: ThemeColor::hex(0x56, 0xB6, 0xC2),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xE5, 0xC0, 0x7B),
                staged: ThemeColor::hex(0x98, 0xC3, 0x79),
                untracked: ThemeColor::hex(0xE5, 0xC0, 0x7B),
                ignored: ThemeColor::hex(0x5C, 0x63, 0x70),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x5C, 0x63, 0x70),
                bg: ThemeColor::hex(0x28, 0x2C, 0x34),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x28, 0x2C, 0x34),
                highlight_bg: ThemeColor::hex(0xE5, 0xC0, 0x7B),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xAB, 0xB2, 0xBF),
                separator: ThemeColor::hex(0x5C, 0x63, 0x70),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xE0, 0x6C, 0x75),
                warning: ThemeColor::hex(0xE5, 0xC0, 0x7B),
                info: ThemeColor::hex(0x56, 0xB6, 0xC2),
                success: ThemeColor::hex(0x98, 0xC3, 0x79),
            },
        }
    }

    pub fn rose_pine() -> Self {
        Self {
            name: "rose-pine".into(),
            bg: ThemeColor::hex(0x19, 0x17, 0x24),
            fg: ThemeColor::hex(0xE0, 0xDE, 0xF4),
            accent: ThemeColor::hex(0xC4, 0xA7, 0xE7),
            accent_dim: ThemeColor::hex(0x26, 0x23, 0x3A),
            border_focused: ThemeColor::hex(0xC4, 0xA7, 0xE7),
            border_unfocused: ThemeColor::hex(0x1F, 0x1D, 0x2E),
            cursor_bg: ThemeColor::hex(0x40, 0x3D, 0x52),
            cursor_fg: ThemeColor::hex(0xE0, 0xDE, 0xF4),
            selected_bg: ThemeColor::hex(0x26, 0x23, 0x3A),
            selected_fg: ThemeColor::hex(0xE0, 0xDE, 0xF4),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x1F, 0x1D, 0x2E),
                fg: ThemeColor::hex(0x90, 0x8C, 0xAA),
                mode_normal: ThemeColor::hex(0xC4, 0xA7, 0xE7),
                mode_visual: ThemeColor::hex(0xEB, 0x6F, 0x92),
                mode_search: ThemeColor::hex(0xF6, 0xC1, 0x77),
                mode_command: ThemeColor::hex(0x9C, 0xCF, 0xD8),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x31, 0x74, 0x8F),
                symlink: ThemeColor::hex(0xC4, 0xA7, 0xE7),
                executable: ThemeColor::hex(0x9C, 0xCF, 0xD8),
                hidden: ThemeColor::hex(0x6E, 0x6A, 0x86),
                media: ThemeColor::hex(0xEB, 0xBC, 0xBA),
                archive: ThemeColor::hex(0xF6, 0xC1, 0x77),
                document: ThemeColor::hex(0x9C, 0xCF, 0xD8),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xF6, 0xC1, 0x77),
                staged: ThemeColor::hex(0x9C, 0xCF, 0xD8),
                untracked: ThemeColor::hex(0xF6, 0xC1, 0x77),
                ignored: ThemeColor::hex(0x6E, 0x6A, 0x86),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x6E, 0x6A, 0x86),
                bg: ThemeColor::hex(0x19, 0x17, 0x24),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x19, 0x17, 0x24),
                highlight_bg: ThemeColor::hex(0xF6, 0xC1, 0x77),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0x90, 0x8C, 0xAA),
                separator: ThemeColor::hex(0x6E, 0x6A, 0x86),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xEB, 0x6F, 0x92),
                warning: ThemeColor::hex(0xF6, 0xC1, 0x77),
                info: ThemeColor::hex(0x9C, 0xCF, 0xD8),
                success: ThemeColor::hex(0x9C, 0xCF, 0xD8),
            },
        }
    }

    pub fn kanagawa() -> Self {
        Self {
            name: "kanagawa".into(),
            bg: ThemeColor::hex(0x1F, 0x1F, 0x28),
            fg: ThemeColor::hex(0xDC, 0xD7, 0xBA),
            accent: ThemeColor::hex(0x7E, 0x9C, 0xD8),
            accent_dim: ThemeColor::hex(0x2A, 0x2A, 0x37),
            border_focused: ThemeColor::hex(0x7E, 0x9C, 0xD8),
            border_unfocused: ThemeColor::hex(0x2A, 0x2A, 0x37),
            cursor_bg: ThemeColor::hex(0x2A, 0x2A, 0x37),
            cursor_fg: ThemeColor::hex(0xDC, 0xD7, 0xBA),
            selected_bg: ThemeColor::hex(0x2A, 0x2A, 0x37),
            selected_fg: ThemeColor::hex(0xDC, 0xD7, 0xBA),
            status_bar: StatusBarTheme {
                bg: ThemeColor::hex(0x16, 0x16, 0x1D),
                fg: ThemeColor::hex(0xC8, 0xC0, 0x93),
                mode_normal: ThemeColor::hex(0x7E, 0x9C, 0xD8),
                mode_visual: ThemeColor::hex(0x95, 0x7F, 0xB8),
                mode_search: ThemeColor::hex(0xE6, 0xC3, 0x84),
                mode_command: ThemeColor::hex(0x98, 0xBB, 0x6C),
            },
            file_colors: FileColorTheme {
                directory: ThemeColor::hex(0x7E, 0x9C, 0xD8),
                symlink: ThemeColor::hex(0x95, 0x7F, 0xB8),
                executable: ThemeColor::hex(0x98, 0xBB, 0x6C),
                hidden: ThemeColor::hex(0x72, 0x71, 0x69),
                media: ThemeColor::hex(0xD2, 0x7E, 0x99),
                archive: ThemeColor::hex(0xFF, 0xA0, 0x66),
                document: ThemeColor::hex(0x7F, 0xB4, 0xCA),
            },
            git: GitTheme {
                modified: ThemeColor::hex(0xFF, 0xA0, 0x66),
                staged: ThemeColor::hex(0x98, 0xBB, 0x6C),
                untracked: ThemeColor::hex(0xE6, 0xC3, 0x84),
                ignored: ThemeColor::hex(0x72, 0x71, 0x69),
            },
            preview: PreviewTheme {
                line_number: ThemeColor::hex(0x72, 0x71, 0x69),
                bg: ThemeColor::hex(0x1F, 0x1F, 0x28),
            },
            search: SearchTheme {
                match_fg: ThemeColor::hex(0x1F, 0x1F, 0x28),
                highlight_bg: ThemeColor::hex(0xE6, 0xC3, 0x84),
            },
            breadcrumb: BreadcrumbTheme {
                fg: ThemeColor::hex(0xC8, 0xC0, 0x93),
                separator: ThemeColor::hex(0x72, 0x71, 0x69),
            },
            messages: MessageTheme {
                error: ThemeColor::hex(0xE8, 0x24, 0x24),
                warning: ThemeColor::hex(0xFF, 0x9E, 0x3B),
                info: ThemeColor::hex(0x7F, 0xB4, 0xCA),
                success: ThemeColor::hex(0x98, 0xBB, 0x6C),
            },
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::catppuccin_mocha()
    }
}
