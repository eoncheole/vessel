//! Tests for input handling — normal mode key dispatch and multi-key sequences.

use std::path::PathBuf;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use vessel::app::App;
use vessel::config::keymap::Action;
use vessel::input::dispatch_key;

fn make_key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn make_ctrl_key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::CONTROL)
}

fn make_shift_key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::SHIFT)
}

fn new_app() -> App {
    App::new(PathBuf::from("/tmp")).unwrap()
}

// === Single-key navigation ===

#[test]
fn test_j_moves_down() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('j')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::MoveDown);
}

#[test]
fn test_k_moves_up() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('k')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::MoveUp);
}

#[test]
fn test_h_goes_parent() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('h')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::ParentDir);
}

#[test]
fn test_l_enters_dir() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('l')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::EnterDir);
}

#[test]
fn test_arrow_down() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Down), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::MoveDown);
}

#[test]
fn test_arrow_up() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Up), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::MoveUp);
}

#[test]
fn test_enter_enters_dir() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Enter), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::EnterDir);
}

#[test]
fn test_capital_g_moves_to_bottom() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('G')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::MoveToBottom);
}

// === Ctrl keys ===

#[test]
fn test_ctrl_d_page_down() {
    let mut app = new_app();
    let action = dispatch_key(make_ctrl_key(KeyCode::Char('d')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::PageDown);
}

#[test]
fn test_ctrl_u_page_up() {
    let mut app = new_app();
    let action = dispatch_key(make_ctrl_key(KeyCode::Char('u')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::PageUp);
}

// === Mode switching ===

#[test]
fn test_slash_enters_search() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('/')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::EnterSearch);
}

#[test]
fn test_colon_enters_command() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char(':')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::EnterCommand);
}

#[test]
fn test_v_enters_visual() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('v')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::EnterVisual);
}

#[test]
fn test_q_quits() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('q')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Quit);
}

#[test]
fn test_esc_exits_mode() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Esc), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::ExitMode);
}

// === File operations ===

#[test]
fn test_a_creates_file() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('a')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::CreateFile);
}

#[test]
fn test_capital_a_creates_dir() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('A')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::CreateDir);
}

#[test]
fn test_space_toggles_select() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char(' ')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::ToggleSelect);
}

#[test]
fn test_dot_toggles_hidden() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('.')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::ToggleHidden);
}

#[test]
fn test_question_mark_help() {
    let mut app = new_app();
    let action = dispatch_key(make_key(KeyCode::Char('?')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Help);
}

// === Multi-key sequences ===

#[test]
fn test_gg_moves_to_top() {
    let mut app = new_app();
    // First g sets pending
    let a1 = dispatch_key(make_key(KeyCode::Char('g')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(a1, Action::Noop);
    // Second g resolves to MoveToTop
    let a2 = dispatch_key(make_key(KeyCode::Char('g')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(a2, Action::MoveToTop);
}

#[test]
fn test_dd_cuts() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('d')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('d')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Cut);
}

#[test]
fn test_d_capital_d_deletes() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('d')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('D')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Delete);
}

#[test]
fn test_yy_yanks() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('y')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('y')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Yank);
}

#[test]
fn test_yp_yanks_path() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('y')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('p')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::YankPath);
}

#[test]
fn test_pp_pastes() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('p')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('p')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Paste);
}

#[test]
fn test_cw_renames() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('c')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('w')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Rename);
}

#[test]
fn test_gt_next_tab() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('g')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('t')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::NextTab);
}

#[test]
fn test_g_capital_t_prev_tab() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('g')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('T')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::PrevTab);
}

#[test]
fn test_gx_open_in_finder() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('g')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('x')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::OpenInFinder);
}

// === Invalid multi-key sequences ===

#[test]
fn test_invalid_second_key_is_noop() {
    let mut app = new_app();
    dispatch_key(make_key(KeyCode::Char('g')), &mut app).unwrap();
    let action = dispatch_key(make_key(KeyCode::Char('z')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::Noop);
}

#[test]
fn test_pending_resets_after_invalid() {
    let mut app = new_app();
    // g + invalid key
    dispatch_key(make_key(KeyCode::Char('g')), &mut app).unwrap();
    dispatch_key(make_key(KeyCode::Char('z')), &mut app).unwrap();
    // Next j should work normally (no pending state)
    let action = dispatch_key(make_key(KeyCode::Char('j')), &mut app)
        .unwrap()
        .unwrap();
    assert_eq!(action, Action::MoveDown);
}
