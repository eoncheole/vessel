//! Input handling — mode-specific dispatchers and rename mode handler.

pub mod command;
pub mod normal;
pub mod search;
pub mod visual;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, Mode};
use crate::config::keymap::Action;

/// Trait for mode-specific input handlers.
pub trait InputHandler: std::fmt::Debug + Send + Sync {
    /// Display name of this mode.
    fn name(&self) -> &str;

    /// Handle a key event in this mode.
    /// Returns an optional action to execute.
    fn handle_key(&self, key: KeyEvent, app: &mut App) -> anyhow::Result<Option<Action>>;
}

/// Dispatch a key event to the appropriate mode handler.
pub fn dispatch_key(key: KeyEvent, app: &mut App) -> anyhow::Result<Option<Action>> {
    match app.mode {
        Mode::Normal => normal::NormalModeHandler.handle_key(key, app),
        Mode::Search => search::SearchModeHandler.handle_key(key, app),
        Mode::Command => command::CommandModeHandler.handle_key(key, app),
        Mode::Visual => visual::VisualModeHandler.handle_key(key, app),
        Mode::Rename => handle_rename_key(key, app),
    }
}

/// Handle key events in Rename mode (inline file rename).
fn handle_rename_key(key: KeyEvent, _app: &mut App) -> anyhow::Result<Option<Action>> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

    match key.code {
        KeyCode::Esc => Ok(Some(Action::ExitMode)),
        KeyCode::Enter => Ok(Some(Action::RenameConfirm)),
        KeyCode::Backspace if ctrl => Ok(Some(Action::RenameDeleteWord)),
        KeyCode::Backspace => Ok(Some(Action::RenameBackspace)),
        KeyCode::Delete => Ok(Some(Action::RenameDelete)),
        KeyCode::Left => Ok(Some(Action::RenameCursorLeft)),
        KeyCode::Right => Ok(Some(Action::RenameCursorRight)),
        KeyCode::Home => Ok(Some(Action::RenameCursorHome)),
        KeyCode::End => Ok(Some(Action::RenameCursorEnd)),
        KeyCode::Char('a') if ctrl => Ok(Some(Action::RenameCursorHome)),
        KeyCode::Char('e') if ctrl => Ok(Some(Action::RenameCursorEnd)),
        KeyCode::Char('w') if ctrl => Ok(Some(Action::RenameDeleteWord)),
        KeyCode::Char('u') if ctrl => Ok(Some(Action::RenameClear)),
        KeyCode::Char(c) => Ok(Some(Action::RenameInput(c))),
        _ => Ok(Some(Action::Noop)),
    }
}
