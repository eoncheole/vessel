//! UI layout engine and component renderers.

pub mod breadcrumb;
pub mod file_list;
pub mod popup;
pub mod preview;
pub mod statusbar;
pub mod tab;
pub mod widgets;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::app::App;

/// Trait for renderable UI components.
pub trait Renderable: std::fmt::Debug + Send + Sync {
    fn render(&self, f: &mut Frame, area: Rect, app: &App);
}

/// Auto-hide preview threshold (columns).
const PREVIEW_HIDE_WIDTH: u16 = 80;

/// Main layout engine.
pub fn draw(f: &mut Frame, app: &App) {
    let size = f.area();

    let show_tabs = app.tabs.len() > 1;
    let show_preview = app.config.show_preview() && size.width >= PREVIEW_HIDE_WIDTH;

    // Build vertical constraints
    let mut constraints = Vec::new();
    if show_tabs {
        constraints.push(Constraint::Length(1)); // tab bar
    }
    constraints.push(Constraint::Length(1)); // breadcrumb
    constraints.push(Constraint::Min(3));    // main content
    constraints.push(Constraint::Length(1)); // status bar

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(size);

    let mut idx = 0;

    // Render tab bar (only if multiple tabs)
    if show_tabs {
        tab::TabBar.render(f, outer[idx], app);
        idx += 1;
    }

    // Render breadcrumb
    breadcrumb::Breadcrumb.render(f, outer[idx], app);
    idx += 1;

    let main_area = outer[idx];
    idx += 1;

    // Split main content
    if show_preview {
        let ratio = (app.panel_ratio * 100.0) as u16;
        let splits = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(ratio),
                Constraint::Percentage(100 - ratio),
            ])
            .split(main_area);

        file_list::FileListPanel.render(f, splits[0], app);
        preview::PreviewPanel.render(f, splits[1], app);
    } else {
        file_list::FileListPanel.render(f, main_area, app);
    }

    // Render status bar
    statusbar::StatusBar.render(f, outer[idx], app);

    // Render popup overlay if present
    if let Some(ref popup) = app.popup {
        popup.render(f, size, app);
    }
}
