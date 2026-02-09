//! Customizable keybinding configuration.
//!
//! Supports parsing key strings like "Ctrl+p", "g", "Esc" from TOML config,
//! and mapping them to actions.

use std::collections::HashMap;

use crossterm::event::KeyCode;
use serde::{Deserialize, Serialize};

/// An action that can be triggered by a keybinding.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Action {
    // Navigation
    MoveUp,
    MoveDown,
    MoveToTop,
    MoveToBottom,
    PageDown,
    PageUp,
    EnterDir,
    ParentDir,
    GoHome,
    GoPrevDir,
    GoBack,
    GoForward,

    // File operations
    Yank,
    Cut,
    Paste,
    Delete,
    Rename,
    CreateFile,
    CreateDir,
    OpenFile,
    YankPath,
    OpenInFinder,
    ToggleSelect,

    // Mode switching
    EnterSearch,
    EnterCommand,
    EnterVisual,
    EnterVisualRange,
    ExitMode,

    // View
    ToggleHidden,
    TogglePreview,
    ToggleFocus,
    CycleViewForward,
    CycleViewBackward,
    CycleSort,
    OpenSortMenu,
    ShrinkPanel,
    GrowPanel,
    Refresh,

    // Tabs
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,

    // Marks
    SetMark,
    GotoMark,

    // Search
    QuickJump,
    SearchContents,

    // Command palette
    ExecuteCommand(String),

    // Search input actions
    SearchInput(char),
    SearchBackspace,
    SearchDeleteWord,
    SearchClear,
    SearchConfirm,
    SearchNextResult,
    SearchPrevResult,
    SearchTab,

    // Command input actions
    CommandInput(char),
    CommandBackspace,
    CommandConfirm,
    CommandTab,
    CommandHistoryUp,
    CommandHistoryDown,

    // Rename input actions
    RenameInput(char),
    RenameBackspace,
    RenameDelete,
    RenameCursorLeft,
    RenameCursorRight,
    RenameCursorHome,
    RenameCursorEnd,
    RenameDeleteWord,
    RenameClear,
    RenameConfirm,

    // System
    Quit,
    Help,
    Noop,

    // Shell integration
    SpawnShell,
    Suspend,
}

/// A key combination (simplified).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyBind {
    pub code: KeyCode,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// Keybinding map for a specific mode.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct KeyMap {
    #[serde(skip)]
    pub bindings: HashMap<KeyBind, Action>,
}

impl KeyMap {
    /// Create default Normal mode keybindings.
    pub fn default_normal() -> Self {
        let mut bindings = HashMap::new();
        let b = |code: KeyCode| KeyBind { code, ctrl: false, alt: false, shift: false };
        let ctrl = |code: KeyCode| KeyBind { code, ctrl: true, alt: false, shift: false };

        // Navigation
        bindings.insert(b(KeyCode::Char('j')), Action::MoveDown);
        bindings.insert(b(KeyCode::Down), Action::MoveDown);
        bindings.insert(b(KeyCode::Char('k')), Action::MoveUp);
        bindings.insert(b(KeyCode::Up), Action::MoveUp);
        bindings.insert(b(KeyCode::Char('h')), Action::ParentDir);
        bindings.insert(b(KeyCode::Left), Action::ParentDir);
        bindings.insert(b(KeyCode::Char('l')), Action::EnterDir);
        bindings.insert(b(KeyCode::Right), Action::EnterDir);
        bindings.insert(b(KeyCode::Enter), Action::EnterDir);
        bindings.insert(b(KeyCode::Char('G')), Action::MoveToBottom);
        bindings.insert(ctrl(KeyCode::Char('d')), Action::PageDown);
        bindings.insert(ctrl(KeyCode::Char('u')), Action::PageUp);
        bindings.insert(b(KeyCode::Char('~')), Action::GoHome);
        bindings.insert(b(KeyCode::Char('-')), Action::GoPrevDir);
        bindings.insert(ctrl(KeyCode::Char('o')), Action::GoBack);
        bindings.insert(ctrl(KeyCode::Char('i')), Action::GoForward);

        // File operations
        bindings.insert(b(KeyCode::Char('a')), Action::CreateFile);
        bindings.insert(b(KeyCode::Char('A')), Action::CreateDir);
        bindings.insert(b(KeyCode::Char(' ')), Action::ToggleSelect);
        bindings.insert(b(KeyCode::Char('.')), Action::ToggleHidden);
        bindings.insert(b(KeyCode::Char('o')), Action::OpenFile);

        // Mode switching
        bindings.insert(b(KeyCode::Char('v')), Action::EnterVisual);
        bindings.insert(b(KeyCode::Char('V')), Action::EnterVisualRange);
        bindings.insert(b(KeyCode::Char('/')), Action::EnterSearch);
        bindings.insert(b(KeyCode::Char(':')), Action::EnterCommand);

        // View
        bindings.insert(b(KeyCode::Char('s')), Action::OpenSortMenu);
        bindings.insert(b(KeyCode::Char('?')), Action::Help);
        bindings.insert(b(KeyCode::Tab), Action::ToggleFocus);
        bindings.insert(b(KeyCode::Char('[')), Action::ShrinkPanel);
        bindings.insert(b(KeyCode::Char(']')), Action::GrowPanel);

        // Search power features
        bindings.insert(ctrl(KeyCode::Char('p')), Action::QuickJump);
        bindings.insert(ctrl(KeyCode::Char('f')), Action::SearchContents);

        // Shell integration
        bindings.insert(ctrl(KeyCode::Char('z')), Action::Suspend);

        // System
        bindings.insert(b(KeyCode::Char('q')), Action::Quit);

        Self { bindings }
    }

    /// Create default Search mode keybindings.
    pub fn default_search() -> Self {
        let mut bindings = HashMap::new();
        let b = |code: KeyCode| KeyBind { code, ctrl: false, alt: false, shift: false };
        let ctrl = |code: KeyCode| KeyBind { code, ctrl: true, alt: false, shift: false };

        bindings.insert(b(KeyCode::Esc), Action::ExitMode);
        bindings.insert(b(KeyCode::Enter), Action::SearchConfirm);
        bindings.insert(b(KeyCode::Backspace), Action::SearchBackspace);
        bindings.insert(ctrl(KeyCode::Char('w')), Action::SearchDeleteWord);
        bindings.insert(ctrl(KeyCode::Char('u')), Action::SearchClear);
        bindings.insert(ctrl(KeyCode::Char('n')), Action::SearchNextResult);
        bindings.insert(b(KeyCode::Down), Action::SearchNextResult);
        bindings.insert(ctrl(KeyCode::Char('p')), Action::SearchPrevResult);
        bindings.insert(b(KeyCode::Up), Action::SearchPrevResult);
        bindings.insert(b(KeyCode::Tab), Action::SearchTab);

        Self { bindings }
    }

    /// Create default Visual mode keybindings.
    pub fn default_visual() -> Self {
        let mut bindings = HashMap::new();
        let b = |code: KeyCode| KeyBind { code, ctrl: false, alt: false, shift: false };

        bindings.insert(b(KeyCode::Esc), Action::ExitMode);
        bindings.insert(b(KeyCode::Char('j')), Action::MoveDown);
        bindings.insert(b(KeyCode::Down), Action::MoveDown);
        bindings.insert(b(KeyCode::Char('k')), Action::MoveUp);
        bindings.insert(b(KeyCode::Up), Action::MoveUp);
        bindings.insert(b(KeyCode::Char('v')), Action::ExitMode);
        bindings.insert(b(KeyCode::Char(' ')), Action::ToggleSelect);
        bindings.insert(b(KeyCode::Char('G')), Action::MoveToBottom);

        Self { bindings }
    }

    /// Create default Command mode keybindings.
    pub fn default_command() -> Self {
        let mut bindings = HashMap::new();
        let b = |code: KeyCode| KeyBind { code, ctrl: false, alt: false, shift: false };

        bindings.insert(b(KeyCode::Esc), Action::ExitMode);
        bindings.insert(b(KeyCode::Enter), Action::CommandConfirm);
        bindings.insert(b(KeyCode::Backspace), Action::CommandBackspace);
        bindings.insert(b(KeyCode::Tab), Action::CommandTab);
        bindings.insert(b(KeyCode::Up), Action::CommandHistoryUp);
        bindings.insert(b(KeyCode::Down), Action::CommandHistoryDown);

        Self { bindings }
    }

    /// Apply user keybinding overrides from the config file.
    /// Format: key string -> action name (e.g., "Ctrl+p" -> "QuickJump").
    pub fn apply_overrides(&mut self, overrides: &HashMap<String, String>) {
        for (key_str, action_str) in overrides {
            if let (Some(keybind), Some(action)) = (parse_key(key_str), parse_action(action_str)) {
                self.bindings.insert(keybind, action);
            }
        }
    }
}

/// Parse a key string like "Ctrl+p", "Alt+j", "Esc", "Enter", "q" into a KeyBind.
pub fn parse_key(s: &str) -> Option<KeyBind> {
    let s = s.trim();
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;

    // Split on '+' to extract modifiers.
    let parts: Vec<&str> = s.split('+').collect();
    let key_part = parts.last()?;

    for &part in &parts[..parts.len() - 1] {
        match part.to_lowercase().as_str() {
            "ctrl" | "c" => ctrl = true,
            "alt" | "meta" | "m" => alt = true,
            "shift" | "s" => shift = true,
            _ => return None,
        }
    }

    let code = parse_key_code(key_part)?;

    Some(KeyBind {
        code,
        ctrl,
        alt,
        shift,
    })
}

/// Parse a key code string into a crossterm KeyCode.
fn parse_key_code(s: &str) -> Option<KeyCode> {
    match s.to_lowercase().as_str() {
        "esc" | "escape" => Some(KeyCode::Esc),
        "enter" | "return" | "cr" => Some(KeyCode::Enter),
        "tab" => Some(KeyCode::Tab),
        "backtab" => Some(KeyCode::BackTab),
        "backspace" | "bs" => Some(KeyCode::Backspace),
        "delete" | "del" => Some(KeyCode::Delete),
        "insert" | "ins" => Some(KeyCode::Insert),
        "up" => Some(KeyCode::Up),
        "down" => Some(KeyCode::Down),
        "left" => Some(KeyCode::Left),
        "right" => Some(KeyCode::Right),
        "home" => Some(KeyCode::Home),
        "end" => Some(KeyCode::End),
        "pageup" | "pgup" => Some(KeyCode::PageUp),
        "pagedown" | "pgdn" => Some(KeyCode::PageDown),
        "space" => Some(KeyCode::Char(' ')),
        "f1" => Some(KeyCode::F(1)),
        "f2" => Some(KeyCode::F(2)),
        "f3" => Some(KeyCode::F(3)),
        "f4" => Some(KeyCode::F(4)),
        "f5" => Some(KeyCode::F(5)),
        "f6" => Some(KeyCode::F(6)),
        "f7" => Some(KeyCode::F(7)),
        "f8" => Some(KeyCode::F(8)),
        "f9" => Some(KeyCode::F(9)),
        "f10" => Some(KeyCode::F(10)),
        "f11" => Some(KeyCode::F(11)),
        "f12" => Some(KeyCode::F(12)),
        _ => {
            // Single character key.
            let chars: Vec<char> = s.chars().collect();
            if chars.len() == 1 {
                Some(KeyCode::Char(chars[0]))
            } else {
                None
            }
        }
    }
}

/// Parse a key sequence string like "g g" into a vector of KeyBinds.
/// Key sequences are space-separated chord components.
pub fn parse_key_sequence(s: &str) -> Vec<KeyBind> {
    s.split_whitespace()
        .filter_map(parse_key)
        .collect()
}

/// Parse an action name string into an Action enum variant.
fn parse_action(s: &str) -> Option<Action> {
    match s {
        "MoveUp" => Some(Action::MoveUp),
        "MoveDown" => Some(Action::MoveDown),
        "MoveToTop" => Some(Action::MoveToTop),
        "MoveToBottom" => Some(Action::MoveToBottom),
        "PageDown" => Some(Action::PageDown),
        "PageUp" => Some(Action::PageUp),
        "EnterDir" => Some(Action::EnterDir),
        "ParentDir" => Some(Action::ParentDir),
        "GoHome" => Some(Action::GoHome),
        "GoPrevDir" => Some(Action::GoPrevDir),
        "GoBack" => Some(Action::GoBack),
        "GoForward" => Some(Action::GoForward),
        "Yank" => Some(Action::Yank),
        "Cut" => Some(Action::Cut),
        "Paste" => Some(Action::Paste),
        "Delete" => Some(Action::Delete),
        "Rename" => Some(Action::Rename),
        "CreateFile" => Some(Action::CreateFile),
        "CreateDir" => Some(Action::CreateDir),
        "OpenFile" => Some(Action::OpenFile),
        "YankPath" => Some(Action::YankPath),
        "OpenInFinder" => Some(Action::OpenInFinder),
        "ToggleSelect" => Some(Action::ToggleSelect),
        "EnterSearch" => Some(Action::EnterSearch),
        "EnterCommand" => Some(Action::EnterCommand),
        "EnterVisual" => Some(Action::EnterVisual),
        "EnterVisualRange" => Some(Action::EnterVisualRange),
        "ExitMode" => Some(Action::ExitMode),
        "ToggleHidden" => Some(Action::ToggleHidden),
        "TogglePreview" => Some(Action::TogglePreview),
        "ToggleFocus" => Some(Action::ToggleFocus),
        "CycleViewForward" => Some(Action::CycleViewForward),
        "CycleViewBackward" => Some(Action::CycleViewBackward),
        "CycleSort" => Some(Action::CycleSort),
        "OpenSortMenu" => Some(Action::OpenSortMenu),
        "ShrinkPanel" => Some(Action::ShrinkPanel),
        "GrowPanel" => Some(Action::GrowPanel),
        "Refresh" => Some(Action::Refresh),
        "NewTab" => Some(Action::NewTab),
        "CloseTab" => Some(Action::CloseTab),
        "NextTab" => Some(Action::NextTab),
        "PrevTab" => Some(Action::PrevTab),
        "SetMark" => Some(Action::SetMark),
        "GotoMark" => Some(Action::GotoMark),
        "QuickJump" => Some(Action::QuickJump),
        "SearchContents" => Some(Action::SearchContents),
        "Quit" => Some(Action::Quit),
        "Help" => Some(Action::Help),
        "SpawnShell" => Some(Action::SpawnShell),
        "Suspend" => Some(Action::Suspend),
        _ => None,
    }
}
