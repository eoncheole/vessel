use std::path::PathBuf;
use vessel::app::{App, MessageLevel, Mode, PanelFocus};

#[test]
fn test_app_new_default_state() {
    let app = App::new(PathBuf::from("/tmp")).unwrap();
    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(app.cursor, 0);
    assert!(app.entries.is_empty());
    assert!(app.selected.is_empty());
    assert_eq!(app.tabs.len(), 1);
    assert_eq!(app.active_tab, 0);
    assert!(!app.should_quit);
    assert!(app.message.is_none());
    assert!(app.popup.is_none());
    assert_eq!(app.panel_focus, PanelFocus::FileList);
    assert!(app.search_query.is_empty());
    assert!(app.command_input.is_empty());
}

#[test]
fn test_app_quit() {
    let mut app = App::new(PathBuf::from("/tmp")).unwrap();
    assert!(!app.should_quit);
    app.quit();
    assert!(app.should_quit);
}

#[test]
fn test_app_set_message() {
    let mut app = App::new(PathBuf::from("/tmp")).unwrap();
    app.set_message("hello", MessageLevel::Info);
    let (msg, level) = app.message.as_ref().unwrap();
    assert_eq!(msg, "hello");
    assert_eq!(*level, MessageLevel::Info);
}

#[test]
fn test_app_set_warning_message() {
    let mut app = App::new(PathBuf::from("/tmp")).unwrap();
    app.set_message("careful", MessageLevel::Warning);
    let (msg, level) = app.message.as_ref().unwrap();
    assert_eq!(msg, "careful");
    assert_eq!(*level, MessageLevel::Warning);
}

#[test]
fn test_app_set_error_message() {
    let mut app = App::new(PathBuf::from("/tmp")).unwrap();
    app.set_message("oops", MessageLevel::Error);
    let (msg, level) = app.message.as_ref().unwrap();
    assert_eq!(msg, "oops");
    assert_eq!(*level, MessageLevel::Error);
}

#[test]
fn test_app_clear_message() {
    let mut app = App::new(PathBuf::from("/tmp")).unwrap();
    app.set_message("test", MessageLevel::Info);
    assert!(app.message.is_some());
    app.clear_message();
    assert!(app.message.is_none());
}

#[test]
fn test_app_current_entry_empty_list() {
    let app = App::new(PathBuf::from("/tmp")).unwrap();
    assert!(app.current_entry().is_none());
}

#[test]
fn test_app_current_dir() {
    let app = App::new(PathBuf::from("/tmp")).unwrap();
    assert_eq!(app.current_dir, PathBuf::from("/tmp"));
}

// === Mode display ===

#[test]
fn test_mode_display_normal() {
    assert_eq!(format!("{}", Mode::Normal), "NORMAL");
}

#[test]
fn test_mode_display_visual() {
    assert_eq!(format!("{}", Mode::Visual), "VISUAL");
}

#[test]
fn test_mode_display_search() {
    assert_eq!(format!("{}", Mode::Search), "SEARCH");
}

#[test]
fn test_mode_display_command() {
    assert_eq!(format!("{}", Mode::Command), "COMMAND");
}

#[test]
fn test_mode_display_rename() {
    assert_eq!(format!("{}", Mode::Rename), "RENAME");
}

#[test]
fn test_mode_default_is_normal() {
    assert_eq!(Mode::default(), Mode::Normal);
}

#[test]
fn test_panel_focus_default_is_file_list() {
    assert_eq!(PanelFocus::default(), PanelFocus::FileList);
}

// === Message level equality ===

#[test]
fn test_message_levels_distinct() {
    assert_ne!(MessageLevel::Info, MessageLevel::Warning);
    assert_ne!(MessageLevel::Warning, MessageLevel::Error);
    assert_ne!(MessageLevel::Info, MessageLevel::Error);
}

#[test]
fn test_app_message_overwrite() {
    let mut app = App::new(PathBuf::from("/tmp")).unwrap();
    app.set_message("first", MessageLevel::Info);
    app.set_message("second", MessageLevel::Error);
    let (msg, level) = app.message.as_ref().unwrap();
    assert_eq!(msg, "second");
    assert_eq!(*level, MessageLevel::Error);
}

// === Panel ratio ===

#[test]
fn test_app_panel_ratio_default() {
    let app = App::new(PathBuf::from("/tmp")).unwrap();
    assert!(app.panel_ratio > 0.0 && app.panel_ratio <= 1.0);
}
