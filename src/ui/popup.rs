//! Modal dialog system -- confirm, input, select popups.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph, Wrap};

use crate::app::App;

#[derive(Debug, Clone)]
pub enum PopupKind {
    Confirm { title: String, message: String },
    Input { title: String, prompt: String, value: String },
    Select { title: String, items: Vec<String>, selected: usize },
}

#[derive(Debug, Clone)]
pub struct Popup {
    pub kind: PopupKind,
    pub visible: bool,
}

impl Popup {
    pub fn confirm(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind: PopupKind::Confirm {
                title: title.into(),
                message: message.into(),
            },
            visible: true,
        }
    }

    pub fn input(title: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            kind: PopupKind::Input {
                title: title.into(),
                prompt: prompt.into(),
                value: String::new(),
            },
            visible: true,
        }
    }

    pub fn select(title: impl Into<String>, items: Vec<String>) -> Self {
        Self {
            kind: PopupKind::Select {
                title: title.into(),
                items,
                selected: 0,
            },
            visible: true,
        }
    }

    pub fn render(&self, f: &mut Frame, area: Rect, app: &App) {
        if !self.visible {
            return;
        }

        let theme = &app.config.theme;

        // Calculate centered popup area (~60% width, variable height)
        let popup_width = (area.width * 60 / 100).max(30).min(area.width - 4);
        let popup_height = match &self.kind {
            PopupKind::Confirm { .. } => 7,
            PopupKind::Input { .. } => 7,
            PopupKind::Select { items, .. } => (items.len() as u16 + 4).min(area.height - 4),
        };

        let x = (area.width.saturating_sub(popup_width)) / 2;
        let y = (area.height.saturating_sub(popup_height)) / 2;
        let popup_area = Rect::new(x, y, popup_width, popup_height);

        // Dim background
        let _dim_block = Block::default()
            .style(Style::default().bg(ratatui::style::Color::Rgb(0, 0, 0)));
        f.render_widget(Clear, area);

        let border_color = theme.accent.to_color();

        match &self.kind {
            PopupKind::Confirm { title, message } => {
                let block = Block::default()
                    .title(format!(" {} ", title))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(border_color))
                    .style(Style::default().bg(theme.bg.to_color()));

                let inner = block.inner(popup_area);
                f.render_widget(block, popup_area);

                let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Min(1), Constraint::Length(1)])
                    .split(inner);

                let msg = Paragraph::new(message.as_str())
                    .style(Style::default().fg(theme.fg.to_color()))
                    .alignment(Alignment::Center)
                    .wrap(Wrap { trim: false });
                f.render_widget(msg, layout[0]);

                let buttons = Line::from(vec![
                    Span::styled(
                        " [Y]es ",
                        Style::default()
                            .fg(theme.messages.success.to_color())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("  "),
                    Span::styled(
                        " [N]o ",
                        Style::default()
                            .fg(theme.messages.error.to_color())
                            .add_modifier(Modifier::BOLD),
                    ),
                ]);
                let btn = Paragraph::new(buttons).alignment(Alignment::Center);
                f.render_widget(btn, layout[1]);
            }

            PopupKind::Input { title, prompt, value } => {
                let block = Block::default()
                    .title(format!(" {} ", title))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(border_color))
                    .style(Style::default().bg(theme.bg.to_color()));

                let inner = block.inner(popup_area);
                f.render_widget(block, popup_area);

                let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Min(0)])
                    .split(inner);

                let prompt_p = Paragraph::new(format!(" {}", prompt))
                    .style(Style::default().fg(theme.fg.to_color()));
                f.render_widget(prompt_p, layout[0]);

                let input_text = format!(" > {}_", value);
                let input_p = Paragraph::new(input_text)
                    .style(Style::default().fg(theme.accent.to_color()));
                f.render_widget(input_p, layout[1]);
            }

            PopupKind::Select { title, items, selected } => {
                let block = Block::default()
                    .title(format!(" {} ", title))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(border_color))
                    .style(Style::default().bg(theme.bg.to_color()));

                let inner = block.inner(popup_area);
                f.render_widget(block, popup_area);

                let list_items: Vec<ListItem> = items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let style = if i == *selected {
                            Style::default()
                                .fg(theme.cursor_fg.to_color())
                                .bg(theme.cursor_bg.to_color())
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(theme.fg.to_color())
                        };
                        ListItem::new(format!("  {}", item)).style(style)
                    })
                    .collect();

                let list = List::new(list_items);
                f.render_widget(list, inner);
            }
        }
    }
}
