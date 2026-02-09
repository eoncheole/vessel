//! Normal mode input handler — navigation, file ops, mode switching.
//!
//! Handles single-key bindings directly and multi-key sequences (gg, dd, yy, pp,
//! dD, cw, gt, gT, gx, yp, zm, zr) via a pending-key state machine.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::InputHandler;
use crate::app::App;
use crate::config::keymap::Action;

/// Pending key state for multi-key sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pending {
    G,  // g pressed, waiting for g/t/T/x
    D,  // d pressed, waiting for d/D
    Y,  // y pressed, waiting for y/p
    Z,  // z pressed, waiting for m/r
    C,  // c pressed, waiting for w
    P,  // p pressed, waiting for p
}

/// Normal mode handler with multi-key sequence support.
#[derive(Debug, Default)]
pub struct NormalModeHandler;

/// Thread-local pending key state. Reset on unrecognized second key.
static PENDING: std::sync::Mutex<Option<Pending>> = std::sync::Mutex::new(None);

impl InputHandler for NormalModeHandler {
    fn name(&self) -> &str {
        "NORMAL"
    }

    fn handle_key(&self, key: KeyEvent, _app: &mut App) -> anyhow::Result<Option<Action>> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        // Check for pending multi-key sequence first.
        let mut pending = PENDING.lock().unwrap();
        if let Some(p) = pending.take() {
            return Ok(Some(resolve_pending(p, key)));
        }
        drop(pending);

        // Single-key and ctrl bindings.
        match key.code {
            // Navigation
            KeyCode::Char('j') | KeyCode::Down => Ok(Some(Action::MoveDown)),
            KeyCode::Char('k') | KeyCode::Up => Ok(Some(Action::MoveUp)),
            KeyCode::Char('h') | KeyCode::Left => Ok(Some(Action::ParentDir)),
            KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => Ok(Some(Action::EnterDir)),
            KeyCode::Char('G') => Ok(Some(Action::MoveToBottom)),
            KeyCode::Char('d') if ctrl => Ok(Some(Action::PageDown)),
            KeyCode::Char('u') if ctrl => Ok(Some(Action::PageUp)),
            KeyCode::Char('~') => Ok(Some(Action::GoHome)),
            KeyCode::Char('-') => Ok(Some(Action::GoPrevDir)),
            KeyCode::Char('o') if ctrl => Ok(Some(Action::GoBack)),
            KeyCode::Char('i') if ctrl => Ok(Some(Action::GoForward)),

            // File operations (single-key)
            KeyCode::Char('a') => Ok(Some(Action::CreateFile)),
            KeyCode::Char('A') => Ok(Some(Action::CreateDir)),
            KeyCode::Char(' ') => Ok(Some(Action::ToggleSelect)),
            KeyCode::Char('.') => Ok(Some(Action::ToggleHidden)),
            KeyCode::Char('o') => Ok(Some(Action::OpenFile)),

            // Mode switching
            KeyCode::Char('v') => Ok(Some(Action::EnterVisual)),
            KeyCode::Char('V') => Ok(Some(Action::EnterVisualRange)),
            KeyCode::Char('/') => Ok(Some(Action::EnterSearch)),
            KeyCode::Char(':') => Ok(Some(Action::EnterCommand)),

            // View
            KeyCode::Char('s') => Ok(Some(Action::OpenSortMenu)),
            KeyCode::Char('?') => Ok(Some(Action::Help)),
            KeyCode::Tab => Ok(Some(Action::ToggleFocus)),
            KeyCode::Char('[') => Ok(Some(Action::ShrinkPanel)),
            KeyCode::Char(']') => Ok(Some(Action::GrowPanel)),

            // Power features
            KeyCode::Char('p') if ctrl => Ok(Some(Action::QuickJump)),
            KeyCode::Char('f') if ctrl => Ok(Some(Action::SearchContents)),

            // System
            KeyCode::Char('q') => Ok(Some(Action::Quit)),

            // Multi-key sequence starters
            KeyCode::Char('g') => {
                *PENDING.lock().unwrap() = Some(Pending::G);
                Ok(Some(Action::Noop))
            }
            KeyCode::Char('d') => {
                *PENDING.lock().unwrap() = Some(Pending::D);
                Ok(Some(Action::Noop))
            }
            KeyCode::Char('y') => {
                *PENDING.lock().unwrap() = Some(Pending::Y);
                Ok(Some(Action::Noop))
            }
            KeyCode::Char('z') => {
                *PENDING.lock().unwrap() = Some(Pending::Z);
                Ok(Some(Action::Noop))
            }
            KeyCode::Char('c') => {
                *PENDING.lock().unwrap() = Some(Pending::C);
                Ok(Some(Action::Noop))
            }
            KeyCode::Char('p') => {
                *PENDING.lock().unwrap() = Some(Pending::P);
                Ok(Some(Action::Noop))
            }

            // Escape clears any state
            KeyCode::Esc => Ok(Some(Action::ExitMode)),

            _ => Ok(Some(Action::Noop)),
        }
    }
}

/// Resolve a pending multi-key sequence given the second key.
fn resolve_pending(pending: Pending, key: KeyEvent) -> Action {
    match (pending, key.code) {
        // g sequences
        (Pending::G, KeyCode::Char('g')) => Action::MoveToTop,    // gg
        (Pending::G, KeyCode::Char('t')) => Action::NextTab,      // gt
        (Pending::G, KeyCode::Char('T')) => Action::PrevTab,      // gT
        (Pending::G, KeyCode::Char('x')) => Action::OpenInFinder, // gx

        // d sequences
        (Pending::D, KeyCode::Char('d')) => Action::Cut,    // dd
        (Pending::D, KeyCode::Char('D')) => Action::Delete, // dD

        // y sequences
        (Pending::Y, KeyCode::Char('y')) => Action::Yank,     // yy
        (Pending::Y, KeyCode::Char('p')) => Action::YankPath, // yp

        // z sequences
        (Pending::Z, KeyCode::Char('m')) => Action::CycleViewForward,  // zm
        (Pending::Z, KeyCode::Char('r')) => Action::CycleViewBackward, // zr

        // c sequences
        (Pending::C, KeyCode::Char('w')) => Action::Rename, // cw

        // p sequences
        (Pending::P, KeyCode::Char('p')) => Action::Paste, // pp

        // Unrecognized second key — ignore the sequence
        _ => Action::Noop,
    }
}
