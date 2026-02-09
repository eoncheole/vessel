//! Tab bar rendering and tab state.

use std::path::PathBuf;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::Renderable;
use crate::app::App;

#[derive(Debug, Clone)]
pub struct Tab {
    pub label: String,
    pub path: PathBuf,
    pub cursor: usize,
    pub scroll_offset: usize,
}

impl Tab {
    pub fn new(path: PathBuf) -> Self {
        let label = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("/")
            .to_string();
        Self {
            label,
            path,
            cursor: 0,
            scroll_offset: 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct TabBar;

impl Renderable for TabBar {
    fn render(&self, f: &mut Frame, area: Rect, app: &App) {
        let theme = &app.config.theme;

        // Only show tab bar when there are multiple tabs
        if app.tabs.len() <= 1 {
            let bg_block = ratatui::widgets::Block::default()
                .style(Style::default().bg(theme.bg.to_color()));
            f.render_widget(bg_block, area);
            return;
        }

        let mut spans = Vec::new();
        for (i, tab) in app.tabs.iter().enumerate() {
            let is_active = i == app.active_tab;

            if is_active {
                spans.push(Span::styled(
                    format!(" {} ", tab.label),
                    Style::default()
                        .fg(theme.bg.to_color())
                        .bg(theme.accent.to_color())
                        .add_modifier(Modifier::BOLD),
                ));
            } else {
                spans.push(Span::styled(
                    format!(" {} ", tab.label),
                    Style::default()
                        .fg(theme.fg.to_color())
                        .bg(theme.accent_dim.to_color()),
                ));
            }

            if i < app.tabs.len() - 1 {
                spans.push(Span::styled(
                    " ",
                    Style::default().bg(theme.bg.to_color()),
                ));
            }
        }

        let tabs = Paragraph::new(Line::from(spans))
            .style(Style::default().bg(theme.bg.to_color()));
        f.render_widget(tabs, area);
    }
}
