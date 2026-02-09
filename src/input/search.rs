//! Search mode input handler — fuzzy search with real-time filtering.
//!
//! Entered via `/` in Normal mode. Typed characters are appended to the
//! search query, which is used for fuzzy matching against filenames in
//! the current directory. Results update in real-time.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::InputHandler;
use crate::app::App;
use crate::config::keymap::Action;

/// Search mode handler.
#[derive(Debug, Default)]
pub struct SearchModeHandler;

impl InputHandler for SearchModeHandler {
    fn name(&self) -> &str {
        "SEARCH"
    }

    fn handle_key(&self, key: KeyEvent, _app: &mut App) -> anyhow::Result<Option<Action>> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match key.code {
            // Cancel search
            KeyCode::Esc => Ok(Some(Action::ExitMode)),

            // Confirm selection
            KeyCode::Enter => Ok(Some(Action::SearchConfirm)),

            // Delete character
            KeyCode::Backspace if ctrl => Ok(Some(Action::SearchDeleteWord)),
            KeyCode::Backspace => Ok(Some(Action::SearchBackspace)),

            // Clear entire query
            KeyCode::Char('u') if ctrl => Ok(Some(Action::SearchClear)),

            // Delete last word
            KeyCode::Char('w') if ctrl => Ok(Some(Action::SearchDeleteWord)),

            // Navigate results
            KeyCode::Char('n') if ctrl => Ok(Some(Action::SearchNextResult)),
            KeyCode::Down => Ok(Some(Action::SearchNextResult)),
            KeyCode::Char('p') if ctrl => Ok(Some(Action::SearchPrevResult)),
            KeyCode::Up => Ok(Some(Action::SearchPrevResult)),

            // Autocomplete from top result
            KeyCode::Tab => Ok(Some(Action::SearchTab)),

            // Type character into search query
            KeyCode::Char(c) => Ok(Some(Action::SearchInput(c))),

            _ => Ok(Some(Action::Noop)),
        }
    }
}
