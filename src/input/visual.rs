//! Visual mode input handler — multi-select operations.
//!
//! Supports two sub-modes:
//! - Toggle select (entered via `v`): cursor movement toggles individual items.
//! - Range select (entered via `V`): all items between anchor and cursor are selected.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::InputHandler;
use crate::app::App;
use crate::config::keymap::Action;

/// Visual mode handler.
#[derive(Debug, Default)]
pub struct VisualModeHandler;

impl InputHandler for VisualModeHandler {
    fn name(&self) -> &str {
        "VISUAL"
    }

    fn handle_key(&self, key: KeyEvent, app: &mut App) -> anyhow::Result<Option<Action>> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        // Check for pending d/y sequences for bulk operations.
        static PENDING: std::sync::Mutex<Option<char>> = std::sync::Mutex::new(None);
        let mut pending = PENDING.lock().unwrap();

        if let Some(p) = pending.take() {
            return Ok(Some(match (p, key.code) {
                ('d', KeyCode::Char('d')) => Action::Cut,    // dd on selection
                ('d', KeyCode::Char('D')) => Action::Delete, // dD on selection
                ('y', KeyCode::Char('y')) => Action::Yank,   // yy on selection
                _ => Action::Noop,
            }));
        }
        drop(pending);

        match key.code {
            // Exit visual mode
            KeyCode::Esc => {
                app.selected.clear();
                Ok(Some(Action::ExitMode))
            }
            KeyCode::Char('v') => {
                // Toggle current and exit
                Ok(Some(Action::ExitMode))
            }

            // Navigation — move cursor and update selection
            KeyCode::Char('j') | KeyCode::Down => Ok(Some(Action::MoveDown)),
            KeyCode::Char('k') | KeyCode::Up => Ok(Some(Action::MoveUp)),
            KeyCode::Char('G') => Ok(Some(Action::MoveToBottom)),
            KeyCode::Char('d') if ctrl => Ok(Some(Action::PageDown)),
            KeyCode::Char('u') if ctrl => Ok(Some(Action::PageUp)),

            // Toggle individual selection
            KeyCode::Char(' ') => Ok(Some(Action::ToggleSelect)),

            // Multi-key bulk operation starters
            KeyCode::Char('d') => {
                *PENDING.lock().unwrap() = Some('d');
                Ok(Some(Action::Noop))
            }
            KeyCode::Char('y') => {
                *PENDING.lock().unwrap() = Some('y');
                Ok(Some(Action::Noop))
            }

            _ => Ok(Some(Action::Noop)),
        }
    }
}
