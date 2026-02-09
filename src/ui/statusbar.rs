//! Status bar renderer with file info, mode indicator, and git branch.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::Renderable;
use super::widgets::human_readable_size;
use crate::app::{App, MessageLevel, Mode};


#[derive(Debug, Default)]
pub struct StatusBar;

impl Renderable for StatusBar {
    fn render(&self, f: &mut Frame, area: Rect, app: &App) {
        let theme = &app.config.theme;

        let bg = theme.status_bar.bg.to_color();
        let fg = theme.status_bar.fg.to_color();

        // Full-width background
        let bg_block = ratatui::widgets::Block::default()
            .style(Style::default().bg(bg));
        f.render_widget(bg_block, area);

        let sections = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(30),
                Constraint::Percentage(40),
                Constraint::Percentage(30),
            ])
            .split(area);

        // Left: item count and selection
        let item_count = app.entries.len();
        let selected_count = app.selected.len();
        let left_text = if selected_count > 0 {
            format!(" {} items, {} selected", item_count, selected_count)
        } else {
            format!(" {} items", item_count)
        };
        let left = Paragraph::new(left_text)
            .style(Style::default().fg(fg).bg(bg));
        f.render_widget(left, sections[0]);

        // Center: mode input, message, or file info
        let center_line = if let Some((ref msg, level)) = app.message {
            let msg_color = match level {
                MessageLevel::Error => theme.messages.error.to_color(),
                MessageLevel::Warning => theme.messages.warning.to_color(),
                MessageLevel::Info => theme.messages.info.to_color(),
            };
            Line::from(Span::styled(msg, Style::default().fg(msg_color).bg(bg)))
        } else {
            match app.mode {
                Mode::Search => {
                    let text = format!("/{}", app.search_query);
                    Line::from(Span::styled(text, Style::default().fg(fg).bg(bg)))
                }
                Mode::Command => {
                    let text = format!(":{}", app.command_input);
                    Line::from(Span::styled(text, Style::default().fg(fg).bg(bg)))
                }
                Mode::Rename => {
                    let text = format!("rename: {}", app.rename_input);
                    Line::from(Span::styled(text, Style::default().fg(fg).bg(bg)))
                }
                _ => {
                    if let Some(entry) = app.current_entry() {
                        let size = human_readable_size(entry.size);
                        let perms = entry
                            .permissions
                            .map(|p| format!("{:o}", p & 0o777))
                            .unwrap_or_else(|| "---".to_string());
                        let info = format!("{}  {}", size, perms);
                        Line::from(Span::styled(info, Style::default().fg(fg).bg(bg)))
                    } else {
                        Line::from("")
                    }
                }
            }
        };
        let center = Paragraph::new(center_line)
            .alignment(ratatui::layout::Alignment::Center);
        f.render_widget(center, sections[1]);

        // Right: mode indicator
        let mode_color = match app.mode {
            Mode::Normal => theme.status_bar.mode_normal.to_color(),
            Mode::Visual => theme.status_bar.mode_visual.to_color(),
            Mode::Search => theme.status_bar.mode_search.to_color(),
            Mode::Command => theme.status_bar.mode_command.to_color(),
            Mode::Rename => theme.status_bar.mode_command.to_color(),
        };
        let mode_span = Span::styled(
            format!(" {} ", app.mode),
            Style::default()
                .fg(bg)
                .bg(mode_color)
                .add_modifier(Modifier::BOLD),
        );
        let right = Paragraph::new(Line::from(mode_span))
            .alignment(ratatui::layout::Alignment::Right);
        f.render_widget(right, sections[2]);
    }
}
