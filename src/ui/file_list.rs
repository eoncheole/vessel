//! File list panel renderer with icons and metadata.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, List, ListItem, ListState};
use unicode_width::UnicodeWidthStr;

use super::Renderable;
use super::widgets::{human_readable_size, relative_time};
use crate::app::{App, PanelFocus};
use crate::core::entry::GitStatus;

#[derive(Debug, Default)]
pub struct FileListPanel;

impl Renderable for FileListPanel {
    fn render(&self, f: &mut Frame, area: Rect, app: &App) {
        let theme = &app.config.theme;
        let is_focused = app.panel_focus == PanelFocus::FileList;

        let border_color = if is_focused {
            theme.border_focused.to_color()
        } else {
            theme.border_unfocused.to_color()
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .style(Style::default().bg(theme.bg.to_color()));

        let inner = block.inner(area);
        f.render_widget(block, area);

        if app.entries.is_empty() {
            let empty = ratatui::widgets::Paragraph::new("  (empty)")
                .style(Style::default().fg(theme.file_colors.hidden.to_color()));
            f.render_widget(empty, inner);
            return;
        }

        let items: Vec<ListItem> = app
            .entries
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let is_cursor = i == app.cursor;
                let is_selected = app.selected.contains(&i);

                // Git status gutter
                let git_indicator = match entry.git_status {
                    GitStatus::Modified => Span::styled("M ", Style::default().fg(theme.git.modified.to_color())),
                    GitStatus::Added => Span::styled("A ", Style::default().fg(theme.git.staged.to_color())),
                    GitStatus::Untracked => Span::styled("? ", Style::default().fg(theme.git.untracked.to_color())),
                    GitStatus::Ignored => Span::styled("! ", Style::default().fg(theme.git.ignored.to_color())),
                    GitStatus::Deleted => Span::styled("D ", Style::default().fg(theme.messages.error.to_color())),
                    GitStatus::Renamed => Span::styled("R ", Style::default().fg(theme.git.staged.to_color())),
                    GitStatus::Clean => Span::raw("  "),
                };

                // Icon
                let icon_color = if entry.is_dir {
                    theme.file_colors.directory.to_color()
                } else if entry.is_symlink {
                    theme.file_colors.symlink.to_color()
                } else if entry.is_hidden {
                    theme.file_colors.hidden.to_color()
                } else {
                    theme.fg.to_color()
                };
                let icon_span = Span::styled(
                    format!("{} ", entry.icon),
                    Style::default().fg(icon_color),
                );

                // Name
                let name_style = if entry.is_dir {
                    Style::default()
                        .fg(theme.file_colors.directory.to_color())
                        .add_modifier(Modifier::BOLD)
                } else if entry.is_symlink {
                    Style::default().fg(theme.file_colors.symlink.to_color())
                } else if entry.is_hidden {
                    Style::default().fg(theme.file_colors.hidden.to_color())
                } else {
                    Style::default().fg(theme.fg.to_color())
                };
                let name_span = Span::styled(&entry.name, name_style);

                // Size and date for detail mode
                let size_str = if entry.is_dir {
                    String::new()
                } else {
                    human_readable_size(entry.size)
                };

                let date_str = entry
                    .modified
                    .as_ref()
                    .map(|dt| relative_time(dt))
                    .unwrap_or_default();

                // Calculate padding for alignment using display width.
                // Korean/CJK characters occupy 2 terminal columns each,
                // so we must use UnicodeWidthStr instead of byte length.
                let available = inner.width as usize;
                let name_width = UnicodeWidthStr::width(entry.name.as_str());
                let icon_width = UnicodeWidthStr::width(entry.icon);
                let used = 2 + icon_width + 1 + name_width; // git(2) + icon + space + name
                let right_info = format!("  {}  {}", size_str, date_str);
                let right_width = UnicodeWidthStr::width(right_info.as_str());
                let padding = if available > used + right_width {
                    available - used - right_width
                } else {
                    1
                };

                let line = Line::from(vec![
                    git_indicator,
                    icon_span,
                    name_span,
                    Span::raw(" ".repeat(padding)),
                    Span::styled(
                        right_info,
                        Style::default().fg(theme.accent_dim.to_color()),
                    ),
                ]);

                let mut item_style = Style::default().bg(theme.bg.to_color());
                if is_cursor {
                    item_style = item_style
                        .bg(theme.cursor_bg.to_color())
                        .fg(theme.cursor_fg.to_color());
                }
                if is_selected {
                    item_style = item_style
                        .bg(theme.selected_bg.to_color())
                        .fg(theme.selected_fg.to_color())
                        .add_modifier(Modifier::BOLD);
                }

                ListItem::new(line).style(item_style)
            })
            .collect();

        let list = List::new(items);
        let mut state = ListState::default();
        state.select(Some(app.cursor));
        f.render_stateful_widget(list, inner, &mut state);
    }
}
