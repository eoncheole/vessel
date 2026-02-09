//! Preview panel renderer.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};

use super::Renderable;
use super::widgets::SPINNER_FRAMES;
use crate::app::{App, PanelFocus};
use crate::preview::PreviewContent;

#[derive(Debug, Default)]
pub struct PreviewPanel;

impl Renderable for PreviewPanel {
    fn render(&self, f: &mut Frame, area: Rect, app: &App) {
        let theme = &app.config.theme;
        let is_focused = app.panel_focus == PanelFocus::Preview;

        let border_color = if is_focused {
            theme.border_focused.to_color()
        } else {
            theme.border_unfocused.to_color()
        };

        let title = app
            .current_entry()
            .map(|e| format!(" {} ", e.name))
            .unwrap_or_else(|| " Preview ".to_string());

        let block = Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .style(Style::default().bg(theme.preview.bg.to_color()));

        let inner = block.inner(area);
        f.render_widget(block, area);

        match &app.preview_content {
            Some(PreviewContent::StyledText(lines)) => {
                let line_num_width = lines.len().to_string().len().max(3);
                let text_lines: Vec<Line> = lines
                    .iter()
                    .map(|pl| {
                        Line::from(vec![
                            Span::styled(
                                format!("{:>width$} ", pl.line_number, width = line_num_width),
                                Style::default().fg(theme.preview.line_number.to_color()),
                            ),
                            Span::styled(
                                &pl.content,
                                Style::default().fg(theme.fg.to_color()),
                            ),
                        ])
                    })
                    .collect();
                let p = Paragraph::new(text_lines);
                f.render_widget(p, inner);
            }
            Some(PreviewContent::DirectoryListing(entries)) => {
                let lines: Vec<Line> = entries
                    .iter()
                    .map(|e| Line::from(Span::styled(e, Style::default().fg(theme.fg.to_color()))))
                    .collect();
                let p = Paragraph::new(lines);
                f.render_widget(p, inner);
            }
            Some(PreviewContent::Binary(msg)) => {
                let p = Paragraph::new(msg.as_str())
                    .style(Style::default().fg(theme.file_colors.hidden.to_color()))
                    .wrap(Wrap { trim: false });
                f.render_widget(p, inner);
            }
            Some(PreviewContent::Loading) => {
                let p = Paragraph::new(format!("{} Loading...", SPINNER_FRAMES[0]))
                    .style(Style::default().fg(theme.accent.to_color()));
                f.render_widget(p, inner);
            }
            Some(PreviewContent::Error(msg)) => {
                let p = Paragraph::new(msg.as_str())
                    .style(Style::default().fg(theme.messages.error.to_color()))
                    .wrap(Wrap { trim: false });
                f.render_widget(p, inner);
            }
            Some(PreviewContent::Empty) | None => {
                let p = Paragraph::new("  No preview available")
                    .style(Style::default().fg(theme.file_colors.hidden.to_color()));
                f.render_widget(p, inner);
            }
            Some(PreviewContent::Image(_)) => {
                let p = Paragraph::new("  [Image preview]")
                    .style(Style::default().fg(theme.accent.to_color()));
                f.render_widget(p, inner);
            }
        }
    }
}
