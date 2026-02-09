//! Reusable visual widgets: spinner, progress bar, formatting helpers.

use chrono::{DateTime, Local};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

use crate::config::theme::Theme;

/// Braille spinner animation frames.
pub const SPINNER_FRAMES: &[&str] = &[
    "\u{280b}", "\u{2819}", "\u{2839}", "\u{2838}",
    "\u{283c}", "\u{2834}", "\u{2826}", "\u{2827}",
    "\u{2807}", "\u{280f}",
];

/// Spinner state for animated loading indicators.
#[derive(Debug, Clone)]
pub struct Spinner {
    pub frame: usize,
}

impl Spinner {
    pub fn new() -> Self {
        Self { frame: 0 }
    }

    pub fn tick(&mut self) {
        self.frame = (self.frame + 1) % SPINNER_FRAMES.len();
    }

    pub fn current(&self) -> &'static str {
        SPINNER_FRAMES[self.frame]
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

/// Render a spinner with a label.
pub fn render_spinner(f: &mut Frame, area: Rect, spinner: &Spinner, label: &str, theme: &Theme) {
    let text = format!("{} {}", spinner.current(), label);
    let p = Paragraph::new(text).style(Style::default().fg(theme.accent.to_color()));
    f.render_widget(p, area);
}

/// Render a progress bar.
pub fn render_progress(f: &mut Frame, area: Rect, progress: f64, label: &str, theme: &Theme) {
    let width = area.width.saturating_sub(2) as usize;
    let filled = ((progress.clamp(0.0, 1.0)) * width as f64) as usize;
    let empty = width.saturating_sub(filled);
    let bar = format!(
        "{} [{}{}] {:.0}%",
        label,
        "\u{2588}".repeat(filled),
        "\u{2591}".repeat(empty),
        progress * 100.0,
    );
    let p = Paragraph::new(bar).style(Style::default().fg(theme.accent.to_color()));
    f.render_widget(p, area);
}

/// Format bytes into human-readable size.
pub fn human_readable_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_string();
    }
    let mut size = bytes as f64;
    for unit in UNITS {
        if size < 1024.0 {
            return if size.fract() < 0.05 || *unit == "B" {
                format!("{:.0} {}", size, unit)
            } else {
                format!("{:.1} {}", size, unit)
            };
        }
        size /= 1024.0;
    }
    format!("{:.1} PB", size)
}

/// Format a datetime as a relative time string.
pub fn relative_time(dt: &DateTime<Local>) -> String {
    let now = Local::now();
    let duration = now.signed_duration_since(dt);

    if duration.num_seconds() < 0 {
        return "future".to_string();
    }

    let secs = duration.num_seconds();
    if secs < 60 {
        return "just now".to_string();
    }

    let mins = duration.num_minutes();
    if mins < 60 {
        return format!("{}m ago", mins);
    }

    let hours = duration.num_hours();
    if hours < 24 {
        return format!("{}h ago", hours);
    }

    let days = duration.num_days();
    if days == 1 {
        return "yesterday".to_string();
    }
    if days < 7 {
        return format!("{}d ago", days);
    }
    if days < 30 {
        let weeks = days / 7;
        return format!("{}w ago", weeks);
    }

    // Show date for older entries
    dt.format("%b %d").to_string()
}

/// Truncate a string to fit within `max_width` terminal columns,
/// appending an ellipsis if truncated. Correctly handles CJK/Korean
/// double-width characters — a Korean character occupying 2 columns
/// will not be split in half.
pub fn truncate_to_width(s: &str, max_width: usize) -> String {
    let width = UnicodeWidthStr::width(s);
    if width <= max_width {
        return s.to_string();
    }

    let ellipsis = "…"; // 1 column wide
    let target = max_width.saturating_sub(1);
    let mut current_width = 0;
    let mut result = String::new();

    for ch in s.chars() {
        let ch_width = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if current_width + ch_width > target {
            break;
        }
        result.push(ch);
        current_width += ch_width;
    }

    result.push_str(ellipsis);
    result
}
