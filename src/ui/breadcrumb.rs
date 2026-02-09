//! Path breadcrumb renderer.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::Renderable;
use crate::app::App;

#[derive(Debug, Default)]
pub struct Breadcrumb;

impl Renderable for Breadcrumb {
    fn render(&self, f: &mut Frame, area: Rect, app: &App) {
        let theme = &app.config.theme;

        let bg = theme.bg.to_color();
        let fg = theme.breadcrumb.fg.to_color();
        let sep_color = theme.breadcrumb.separator.to_color();
        let accent = theme.accent.to_color();

        let sections = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(10), Constraint::Length(10)])
            .split(area);

        // Build path segments
        let path = &app.current_dir;
        let components: Vec<&str> = path
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .collect();

        let mut spans = Vec::new();
        spans.push(Span::raw(" "));

        let last_idx = components.len().saturating_sub(1);
        for (i, component) in components.iter().enumerate() {
            if i == last_idx {
                spans.push(Span::styled(
                    *component,
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ));
            } else {
                spans.push(Span::styled(
                    *component,
                    Style::default().fg(fg),
                ));
                spans.push(Span::styled(
                    " > ",
                    Style::default().fg(sep_color),
                ));
            }
        }

        let breadcrumb = Paragraph::new(Line::from(spans))
            .style(Style::default().bg(bg));
        f.render_widget(breadcrumb, sections[0]);

        // Branding on the right
        let branding = Paragraph::new(
            Line::from(Span::styled(
                "vessel ",
                Style::default()
                    .fg(theme.accent_dim.to_color())
                    .add_modifier(Modifier::ITALIC),
            ))
        )
        .alignment(ratatui::layout::Alignment::Right)
        .style(Style::default().bg(bg));
        f.render_widget(branding, sections[1]);
    }
}
