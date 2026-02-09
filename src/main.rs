//! Vessel — a premium TUI file manager.
//!
//! Entry point: sets up the terminal, runs the event loop, and restores terminal on exit.

mod app;
mod config;
mod core;
mod event;
mod input;
mod integrations;
mod preview;
mod ui;

use std::io;
use std::time::Duration;

use anyhow::Result;
use crossterm::execute;
use crossterm::event::KeyEventKind;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use crate::app::{App, TerminalAction};
use crate::event::{AppEvent, EventHandler};

#[tokio::main]
async fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run the app
    let result = run(&mut terminal).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    // Propagate any error from the app
    result
}

/// Main application loop.
async fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let start_dir = std::env::current_dir()?;
    let mut app = App::new(start_dir)?;

    // Load initial directory entries
    app.load_entries().await?;

    let mut events = EventHandler::new(Duration::from_millis(16)); // ~60fps tick rate

    loop {
        // Render
        terminal.draw(|f| ui::draw(f, &app))?;

        // Handle events
        match events.next().await? {
            AppEvent::Key(key) => {
                // Only handle key press events (not release/repeat)
                if key.kind == KeyEventKind::Press {
                    if let Some(action) = input::dispatch_key(key, &mut app)? {
                        let terminal_action = app.execute_action(action).await?;
                        match terminal_action {
                            TerminalAction::None => {}
                            TerminalAction::SpawnShell => {
                                let dir = app.current_dir.clone();
                                disable_raw_mode()?;
                                execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                                terminal.show_cursor()?;
                                let _ = integrations::shell::spawn_shell(&dir);
                                enable_raw_mode()?;
                                execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                                terminal.clear()?;
                            }
                            TerminalAction::Suspend => {
                                disable_raw_mode()?;
                                execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                                terminal.show_cursor()?;
                                integrations::shell::suspend_process();
                                enable_raw_mode()?;
                                execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                                terminal.clear()?;
                            }
                            TerminalAction::OpenInEditor(path) => {
                                disable_raw_mode()?;
                                execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                                terminal.show_cursor()?;
                                let _ =
                                    integrations::editor::EditorIntegration::open_file(&path);
                                enable_raw_mode()?;
                                execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                                terminal.clear()?;
                            }
                        }
                    }
                }
            }
            AppEvent::Mouse(_mouse) => {
                // Mouse handling will be implemented later
            }
            AppEvent::Resize(_w, _h) => {
                // Terminal handles resize automatically on next draw
            }
            AppEvent::FsChange(_events) => {
                // File system changes trigger a directory reload
                let _ = app.load_entries().await;
            }
            AppEvent::Tick => {
                // Periodic update
                app.tick()?;
            }
            AppEvent::TaskComplete(_result) => {
                // Background task results will be processed here
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}
