//! Command mode input handler — command palette.
//!
//! Entered via `:` in Normal mode. Provides a command-line interface
//! with autocomplete, history navigation, and command parsing.
//!
//! Supported commands:
//!   :q / :quit       — quit vessel
//!   :open            — open file with default app
//!   :term            — open terminal in current directory
//!   :finder          — reveal in Finder (macOS)
//!   :git add         — stage current file
//!   :git diff        — show git diff for current file
//!   :sort <method>   — sort by name/size/date/ext
//!   :filter <pat>    — filter files by pattern
//!   :cd <path>       — change directory
//!   :help            — show help
//!   :theme <name>    — switch theme

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::InputHandler;
use crate::app::App;
use crate::config::keymap::Action;

/// Known commands for autocomplete.
const COMMANDS: &[&str] = &[
    "q", "quit", "open", "term", "finder",
    "git add", "git diff",
    "sort", "filter", "cd", "help", "theme",
];

/// Command mode handler.
#[derive(Debug, Default)]
pub struct CommandModeHandler;

impl InputHandler for CommandModeHandler {
    fn name(&self) -> &str {
        "COMMAND"
    }

    fn handle_key(&self, key: KeyEvent, app: &mut App) -> anyhow::Result<Option<Action>> {
        let _ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match key.code {
            // Cancel command
            KeyCode::Esc => {
                app.command_input.clear();
                Ok(Some(Action::ExitMode))
            }

            // Execute command
            KeyCode::Enter => Ok(Some(Action::CommandConfirm)),

            // Delete character
            KeyCode::Backspace => {
                if app.command_input.is_empty() {
                    // If empty, exit command mode
                    Ok(Some(Action::ExitMode))
                } else {
                    Ok(Some(Action::CommandBackspace))
                }
            }

            // Autocomplete
            KeyCode::Tab => {
                autocomplete(app);
                Ok(Some(Action::Noop))
            }

            // History navigation
            KeyCode::Up => Ok(Some(Action::CommandHistoryUp)),
            KeyCode::Down => Ok(Some(Action::CommandHistoryDown)),

            // Type character into command input
            KeyCode::Char(c) => Ok(Some(Action::CommandInput(c))),

            _ => Ok(Some(Action::Noop)),
        }
    }
}

/// Autocomplete the current command input from known commands.
fn autocomplete(app: &mut App) {
    let input = app.command_input.as_str();
    if input.is_empty() {
        return;
    }

    // Find the first command that starts with the current input.
    if let Some(cmd) = COMMANDS.iter().find(|c| c.starts_with(input) && **c != input) {
        app.command_input = cmd.to_string();
    }
}
