//! Application state machine — central state for the entire TUI.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::config::Config;
use crate::config::keymap::Action;
use crate::core::clipboard::{Clipboard, ClipboardOperation};
use crate::core::entry::FileEntry;
use crate::core::filter::Filter;
use crate::core::history::NavigationHistory;
use crate::core::marks::Marks;
use crate::core::sort::{SortDirection, SortMethod, sort_entries};
use crate::preview::{PreviewContent, PreviewDispatcher};
use crate::ui::popup::Popup;
use crate::ui::tab::Tab;

/// The current input mode of the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Normal,
    Visual,
    Search,
    Command,
    Rename,
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mode::Normal => write!(f, "NORMAL"),
            Mode::Visual => write!(f, "VISUAL"),
            Mode::Search => write!(f, "SEARCH"),
            Mode::Command => write!(f, "COMMAND"),
            Mode::Rename => write!(f, "RENAME"),
        }
    }
}

/// Which panel currently has focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelFocus {
    #[default]
    FileList,
    Preview,
}

/// Message severity level for the status bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLevel {
    Info,
    Warning,
    Error,
}

/// Actions that require terminal state changes, handled by the main loop.
#[derive(Debug)]
pub enum TerminalAction {
    None,
    SpawnShell,
    Suspend,
    OpenInEditor(PathBuf),
}

/// Central application state.
#[derive(Debug)]
pub struct App {
    /// Current input mode.
    pub mode: Mode,
    /// Current working directory.
    pub current_dir: PathBuf,
    /// File entries in the current directory.
    pub entries: Vec<FileEntry>,
    /// Cursor position in the entry list.
    pub cursor: usize,
    /// Set of selected entry indices (visual mode).
    pub selected: HashSet<usize>,
    /// Open tabs.
    pub tabs: Vec<Tab>,
    /// Index of the active tab.
    pub active_tab: usize,
    /// Cached preview content for the current file.
    pub preview_content: Option<PreviewContent>,
    /// Whether to show hidden files.
    pub show_hidden: bool,
    /// Current sort method.
    pub sort_method: SortMethod,
    /// Active filter, if any.
    pub filter: Option<Filter>,
    /// Navigation history (back/forward).
    pub history: NavigationHistory,
    /// File clipboard (yank ring).
    pub clipboard: Clipboard,
    /// Bookmark marks ('a'-'z').
    pub marks: Marks,
    /// Current search query string.
    pub search_query: String,
    /// Current command input string.
    pub command_input: String,
    /// Which panel has focus.
    pub panel_focus: PanelFocus,
    /// Ratio of file list panel width vs preview (0.0 - 1.0).
    pub panel_ratio: f32,
    /// Whether the app should quit.
    pub should_quit: bool,
    /// Status bar message with severity.
    pub message: Option<(String, MessageLevel)>,
    /// Active popup dialog, if any.
    pub popup: Option<Popup>,
    /// Application configuration.
    pub config: Config,
    /// Preview dispatcher (caches syntect data).
    preview_dispatcher: PreviewDispatcher,
    /// Rename input buffer.
    pub rename_input: String,
    /// Rename cursor position (byte offset).
    pub rename_cursor: usize,
    /// Visual mode anchor for range select.
    pub visual_anchor: Option<usize>,
    /// Previous directory for '-' navigation.
    pub previous_dir: Option<PathBuf>,
}

impl App {
    /// Create a new App with default state, starting in the given directory.
    pub fn new(start_dir: PathBuf) -> anyhow::Result<Self> {
        let config = Config::load().unwrap_or_default();
        let tab = Tab::new(start_dir.clone());

        Ok(Self {
            mode: Mode::Normal,
            current_dir: start_dir,
            entries: Vec::new(),
            cursor: 0,
            selected: HashSet::new(),
            tabs: vec![tab],
            active_tab: 0,
            preview_content: None,
            show_hidden: config.show_hidden(),
            sort_method: SortMethod::default(),
            filter: None,
            history: NavigationHistory::new(),
            clipboard: Clipboard::new(),
            marks: Marks::new(),
            search_query: String::new(),
            command_input: String::new(),
            panel_focus: PanelFocus::default(),
            panel_ratio: config.panel_ratio,
            should_quit: false,
            message: None,
            popup: None,
            config,
            preview_dispatcher: PreviewDispatcher::new(),
            rename_input: String::new(),
            rename_cursor: 0,
            visual_anchor: None,
            previous_dir: None,
        })
    }

    /// Process a tick — clear stale messages.
    pub fn tick(&mut self) -> anyhow::Result<()> {
        Ok(())
    }

    /// Signal the app to quit.
    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    /// Set a status bar message.
    pub fn set_message(&mut self, msg: impl Into<String>, level: MessageLevel) {
        self.message = Some((msg.into(), level));
    }

    /// Clear the status bar message.
    pub fn clear_message(&mut self) {
        self.message = None;
    }

    /// Load entries for the current directory.
    pub async fn load_entries(&mut self) -> anyhow::Result<()> {
        self.entries =
            crate::core::fs::read_directory(&self.current_dir, self.show_hidden).await?;
        if self.sort_method != SortMethod::Name {
            sort_entries(&mut self.entries, self.sort_method, SortDirection::Ascending);
        }
        self.clamp_cursor();
        self.selected.clear();
        self.update_preview();
        Ok(())
    }

    /// Navigate into a directory.
    pub async fn navigate_into(&mut self, path: PathBuf) -> anyhow::Result<()> {
        let old_dir = self.current_dir.clone();
        self.history.push(old_dir.clone());
        self.previous_dir = Some(old_dir);
        self.current_dir = path;
        self.cursor = 0;
        self.load_entries().await?;
        self.update_tab_label();
        Ok(())
    }

    /// Navigate to a directory without pushing history (for back/forward).
    async fn navigate_to(&mut self, path: PathBuf) -> anyhow::Result<()> {
        self.previous_dir = Some(self.current_dir.clone());
        self.current_dir = path;
        self.cursor = 0;
        self.load_entries().await?;
        self.update_tab_label();
        Ok(())
    }

    /// Navigate to the parent directory.
    pub async fn go_parent(&mut self) -> anyhow::Result<()> {
        if let Some(parent) = self.current_dir.parent().map(|p| p.to_path_buf()) {
            let old_name = self.current_dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string());
            self.navigate_into(parent).await?;
            // Position cursor on the directory we came from
            if let Some(name) = old_name {
                if let Some(pos) = self.entries.iter().position(|e| e.name == name) {
                    self.cursor = pos;
                    self.update_preview();
                }
            }
        }
        Ok(())
    }

    /// Get the currently focused entry, if any.
    pub fn current_entry(&self) -> Option<&FileEntry> {
        self.entries.get(self.cursor)
    }

    /// Execute an action and return any terminal-level action needed.
    pub async fn execute_action(&mut self, action: Action) -> anyhow::Result<TerminalAction> {
        if action != Action::Noop {
            self.clear_message();
        }

        match action {
            Action::Noop => {}

            // Navigation
            Action::MoveUp => self.move_cursor(-1),
            Action::MoveDown => self.move_cursor(1),
            Action::MoveToTop => {
                self.cursor = 0;
                self.update_preview();
            }
            Action::MoveToBottom => {
                if !self.entries.is_empty() {
                    self.cursor = self.entries.len() - 1;
                }
                self.update_preview();
            }
            Action::PageDown => self.move_cursor(20),
            Action::PageUp => self.move_cursor(-20),
            Action::EnterDir => {
                if let Some(entry) = self.current_entry().cloned() {
                    if entry.is_dir {
                        self.navigate_into(entry.path).await?;
                    } else {
                        return Ok(TerminalAction::OpenInEditor(entry.path));
                    }
                }
            }
            Action::ParentDir => self.go_parent().await?,
            Action::GoHome => {
                if let Some(home) = dirs::home_dir() {
                    self.navigate_into(home).await?;
                }
            }
            Action::GoPrevDir => {
                if let Some(prev) = self.previous_dir.clone() {
                    self.navigate_into(prev).await?;
                }
            }
            Action::GoBack => {
                let current = self.current_dir.clone();
                if let Some(prev) = self.history.go_back(current) {
                    self.navigate_to(prev).await?;
                }
            }
            Action::GoForward => {
                let current = self.current_dir.clone();
                if let Some(next) = self.history.go_forward(current) {
                    self.navigate_to(next).await?;
                }
            }

            // File operations
            Action::Yank => {
                let paths = self.get_selected_or_current_paths();
                if !paths.is_empty() {
                    let count = paths.len();
                    self.clipboard.yank(paths, ClipboardOperation::Copy);
                    self.selected.clear();
                    if self.mode == Mode::Visual {
                        self.mode = Mode::Normal;
                    }
                    self.set_message(format!("Yanked {} item(s)", count), MessageLevel::Info);
                }
            }
            Action::Cut => {
                let paths = self.get_selected_or_current_paths();
                if !paths.is_empty() {
                    let count = paths.len();
                    self.clipboard.yank(paths, ClipboardOperation::Cut);
                    self.selected.clear();
                    if self.mode == Mode::Visual {
                        self.mode = Mode::Normal;
                    }
                    self.set_message(format!("Cut {} item(s)", count), MessageLevel::Info);
                }
            }
            Action::Paste => self.paste_clipboard().await?,
            Action::Delete => self.delete_selected().await?,
            Action::Rename => {
                if let Some(entry) = self.current_entry() {
                    self.rename_input = entry.name.clone();
                    self.rename_cursor = self.rename_input.len();
                    self.mode = Mode::Rename;
                }
            }
            Action::CreateFile => {
                self.mode = Mode::Command;
                self.command_input = "touch ".to_string();
            }
            Action::CreateDir => {
                self.mode = Mode::Command;
                self.command_input = "mkdir ".to_string();
            }
            Action::OpenFile => {
                if let Some(entry) = self.current_entry() {
                    let path = entry.path.clone();
                    if let Err(e) = open::that(&path) {
                        self.set_message(format!("Failed to open: {}", e), MessageLevel::Error);
                    }
                }
            }
            Action::YankPath => {
                if let Some(entry) = self.current_entry() {
                    let path_str = entry.path.display().to_string();
                    match copypasta::ClipboardContext::new() {
                        Ok(mut ctx) => {
                            use copypasta::ClipboardProvider;
                            if let Err(e) = ctx.set_contents(path_str) {
                                self.set_message(
                                    format!("Clipboard error: {}", e),
                                    MessageLevel::Error,
                                );
                            } else {
                                self.set_message("Path copied to clipboard", MessageLevel::Info);
                            }
                        }
                        Err(e) => {
                            self.set_message(
                                format!("Clipboard error: {}", e),
                                MessageLevel::Error,
                            );
                        }
                    }
                }
            }
            Action::OpenInFinder => {
                #[cfg(target_os = "macos")]
                if let Some(entry) = self.current_entry() {
                    let path = entry.path.clone();
                    if let Err(e) =
                        crate::integrations::macos::MacOSIntegration::reveal_in_finder(&path)
                    {
                        self.set_message(format!("Finder error: {}", e), MessageLevel::Error);
                    }
                }
                #[cfg(not(target_os = "macos"))]
                {
                    self.set_message("Finder is only available on macOS", MessageLevel::Warning);
                }
            }
            Action::ToggleSelect => {
                if !self.entries.is_empty() {
                    let idx = self.cursor;
                    if self.selected.contains(&idx) {
                        self.selected.remove(&idx);
                    } else {
                        self.selected.insert(idx);
                    }
                    self.move_cursor(1);
                }
            }

            // Mode switching
            Action::EnterSearch => {
                self.mode = Mode::Search;
                self.search_query.clear();
            }
            Action::EnterCommand => {
                self.mode = Mode::Command;
                self.command_input.clear();
            }
            Action::EnterVisual => {
                self.mode = Mode::Visual;
                self.visual_anchor = Some(self.cursor);
            }
            Action::EnterVisualRange => {
                self.mode = Mode::Visual;
                self.visual_anchor = Some(self.cursor);
                self.selected.insert(self.cursor);
            }
            Action::ExitMode => {
                match self.mode {
                    Mode::Search => self.search_query.clear(),
                    Mode::Command => self.command_input.clear(),
                    Mode::Rename => {
                        self.rename_input.clear();
                        self.rename_cursor = 0;
                    }
                    _ => {}
                }
                self.mode = Mode::Normal;
                self.visual_anchor = None;
            }

            // View
            Action::ToggleHidden => {
                self.show_hidden = !self.show_hidden;
                self.load_entries().await?;
                self.set_message(
                    if self.show_hidden {
                        "Showing hidden files"
                    } else {
                        "Hiding hidden files"
                    },
                    MessageLevel::Info,
                );
            }
            Action::TogglePreview => {
                self.config.general.preview_enabled = !self.config.general.preview_enabled;
            }
            Action::ToggleFocus => {
                self.panel_focus = match self.panel_focus {
                    PanelFocus::FileList => PanelFocus::Preview,
                    PanelFocus::Preview => PanelFocus::FileList,
                };
            }
            Action::CycleSort | Action::OpenSortMenu => {
                self.sort_method = match self.sort_method {
                    SortMethod::Name => SortMethod::Size,
                    SortMethod::Size => SortMethod::Modified,
                    SortMethod::Modified => SortMethod::Extension,
                    SortMethod::Extension => SortMethod::Name,
                };
                self.load_entries().await?;
                self.set_message(format!("Sort: {:?}", self.sort_method), MessageLevel::Info);
            }
            Action::CycleViewForward | Action::CycleViewBackward => {
                self.config.general.preview_enabled = !self.config.general.preview_enabled;
            }
            Action::ShrinkPanel => {
                self.panel_ratio = (self.panel_ratio - 0.05).max(0.2);
            }
            Action::GrowPanel => {
                self.panel_ratio = (self.panel_ratio + 0.05).min(0.8);
            }
            Action::Refresh => {
                self.load_entries().await?;
                self.set_message("Refreshed", MessageLevel::Info);
            }

            // Tabs
            Action::NewTab => {
                let new_tab = Tab::new(self.current_dir.clone());
                self.tabs.push(new_tab);
                self.active_tab = self.tabs.len() - 1;
            }
            Action::CloseTab => {
                if self.tabs.len() > 1 {
                    self.tabs.remove(self.active_tab);
                    if self.active_tab >= self.tabs.len() {
                        self.active_tab = self.tabs.len() - 1;
                    }
                    let path = self.tabs[self.active_tab].path.clone();
                    self.navigate_to(path).await?;
                }
            }
            Action::NextTab => {
                if self.tabs.len() > 1 {
                    self.save_tab_state();
                    self.active_tab = (self.active_tab + 1) % self.tabs.len();
                    self.restore_tab_state().await?;
                }
            }
            Action::PrevTab => {
                if self.tabs.len() > 1 {
                    self.save_tab_state();
                    self.active_tab = if self.active_tab == 0 {
                        self.tabs.len() - 1
                    } else {
                        self.active_tab - 1
                    };
                    self.restore_tab_state().await?;
                }
            }

            // Marks
            Action::SetMark | Action::GotoMark => {
                self.set_message("Marks: press a-z", MessageLevel::Info);
            }

            // Search input
            Action::SearchInput(c) => {
                self.search_query.push(c);
                self.apply_search();
            }
            Action::SearchBackspace => {
                self.search_query.pop();
                if !self.search_query.is_empty() {
                    self.apply_search();
                }
            }
            Action::SearchDeleteWord => {
                let trimmed = self.search_query.trim_end().to_string();
                if let Some(pos) = trimmed.rfind(' ') {
                    self.search_query.truncate(pos + 1);
                } else {
                    self.search_query.clear();
                }
                self.apply_search();
            }
            Action::SearchClear => self.search_query.clear(),
            Action::SearchConfirm => self.mode = Mode::Normal,
            Action::SearchNextResult => self.search_next(1),
            Action::SearchPrevResult => self.search_next(-1),
            Action::SearchTab => self.apply_search(),

            // Command input
            Action::CommandInput(c) => self.command_input.push(c),
            Action::CommandBackspace => {
                self.command_input.pop();
            }
            Action::CommandConfirm => {
                let cmd = self.command_input.clone();
                self.command_input.clear();
                self.mode = Mode::Normal;
                self.execute_command(&cmd).await?;
            }
            Action::CommandTab | Action::CommandHistoryUp | Action::CommandHistoryDown => {}

            // Rename input
            Action::RenameInput(c) => {
                self.rename_input.insert(self.rename_cursor, c);
                self.rename_cursor += c.len_utf8();
            }
            Action::RenameBackspace => {
                if self.rename_cursor > 0 {
                    let before = &self.rename_input[..self.rename_cursor];
                    if let Some(ch) = before.chars().last() {
                        self.rename_cursor -= ch.len_utf8();
                        self.rename_input.remove(self.rename_cursor);
                    }
                }
            }
            Action::RenameDelete => {
                if self.rename_cursor < self.rename_input.len() {
                    self.rename_input.remove(self.rename_cursor);
                }
            }
            Action::RenameCursorLeft => {
                if self.rename_cursor > 0 {
                    let before = &self.rename_input[..self.rename_cursor];
                    if let Some(ch) = before.chars().last() {
                        self.rename_cursor -= ch.len_utf8();
                    }
                }
            }
            Action::RenameCursorRight => {
                if self.rename_cursor < self.rename_input.len() {
                    let after = &self.rename_input[self.rename_cursor..];
                    if let Some(ch) = after.chars().next() {
                        self.rename_cursor += ch.len_utf8();
                    }
                }
            }
            Action::RenameCursorHome => self.rename_cursor = 0,
            Action::RenameCursorEnd => self.rename_cursor = self.rename_input.len(),
            Action::RenameDeleteWord => {
                let before = self.rename_input[..self.rename_cursor].to_string();
                let after = self.rename_input[self.rename_cursor..].to_string();
                let new_pos = before.trim_end().rfind(' ').map(|p| p + 1).unwrap_or(0);
                self.rename_input = format!("{}{}", &before[..new_pos], after);
                self.rename_cursor = new_pos;
            }
            Action::RenameClear => {
                self.rename_input.clear();
                self.rename_cursor = 0;
            }
            Action::RenameConfirm => self.confirm_rename().await?,

            // System
            Action::Quit => self.should_quit = true,
            Action::Help => {
                self.set_message(
                    "j/k:move  l/Enter:open  h:parent  /:search  ::command  q:quit",
                    MessageLevel::Info,
                );
            }
            Action::SpawnShell => return Ok(TerminalAction::SpawnShell),
            Action::Suspend => return Ok(TerminalAction::Suspend),
            Action::ExecuteCommand(cmd) => self.execute_command(&cmd).await?,
            Action::QuickJump => {
                self.mode = Mode::Search;
                self.search_query.clear();
            }
            Action::SearchContents => {
                self.set_message("Content search not yet implemented", MessageLevel::Warning);
            }
        }

        // Update visual selection if in Visual mode
        if self.mode == Mode::Visual {
            if let Some(anchor) = self.visual_anchor {
                let start = anchor.min(self.cursor);
                let end = anchor.max(self.cursor);
                self.selected.clear();
                for i in start..=end {
                    self.selected.insert(i);
                }
            }
        }

        Ok(TerminalAction::None)
    }

    // === Helper methods ===

    fn move_cursor(&mut self, delta: i32) {
        if self.entries.is_empty() {
            self.cursor = 0;
            return;
        }
        let new = self.cursor as i32 + delta;
        self.cursor = new.max(0).min(self.entries.len() as i32 - 1) as usize;
        self.update_preview();
    }

    fn clamp_cursor(&mut self) {
        if self.entries.is_empty() {
            self.cursor = 0;
        } else if self.cursor >= self.entries.len() {
            self.cursor = self.entries.len() - 1;
        }
    }

    fn update_preview(&mut self) {
        if let Some(entry) = self.entries.get(self.cursor) {
            let content = self.preview_dispatcher.preview(&entry.path);
            self.preview_content = Some(content);
        } else {
            self.preview_content = None;
        }
    }

    fn update_tab_label(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.path = self.current_dir.clone();
            tab.label = self
                .current_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("/")
                .to_string();
        }
    }

    fn get_selected_or_current_paths(&self) -> Vec<PathBuf> {
        if self.selected.is_empty() {
            self.current_entry()
                .map(|e| vec![e.path.clone()])
                .unwrap_or_default()
        } else {
            self.selected
                .iter()
                .filter_map(|&i| self.entries.get(i))
                .map(|e| e.path.clone())
                .collect()
        }
    }

    async fn paste_clipboard(&mut self) -> anyhow::Result<()> {
        let clip = match self.clipboard.current() {
            Some(c) => c.clone(),
            None => {
                self.set_message("Clipboard is empty", MessageLevel::Warning);
                return Ok(());
            }
        };
        let dest = self.current_dir.clone();
        let count = clip.paths.len();
        match clip.operation {
            ClipboardOperation::Copy => {
                crate::core::fs::copy_items(&clip.paths, &dest).await?;
                self.set_message(format!("Pasted {} item(s)", count), MessageLevel::Info);
            }
            ClipboardOperation::Cut => {
                crate::core::fs::move_items(&clip.paths, &dest).await?;
                self.clipboard.clear();
                self.set_message(format!("Moved {} item(s)", count), MessageLevel::Info);
            }
        }
        self.load_entries().await?;
        Ok(())
    }

    async fn delete_selected(&mut self) -> anyhow::Result<()> {
        let paths = self.get_selected_or_current_paths();
        if paths.is_empty() {
            return Ok(());
        }
        let count = paths.len();
        for path in &paths {
            trash::delete(path)?;
        }
        self.selected.clear();
        if self.mode == Mode::Visual {
            self.mode = Mode::Normal;
        }
        self.set_message(format!("Trashed {} item(s)", count), MessageLevel::Info);
        self.load_entries().await?;
        Ok(())
    }

    async fn confirm_rename(&mut self) -> anyhow::Result<()> {
        let new_name = self.rename_input.trim().to_string();
        self.mode = Mode::Normal;
        if new_name.is_empty() {
            self.set_message("Rename cancelled: empty name", MessageLevel::Warning);
            return Ok(());
        }
        if let Some(entry) = self.current_entry() {
            let old_path = entry.path.clone();
            if let Some(parent) = old_path.parent() {
                let new_path = parent.join(&new_name);
                if new_path.exists() {
                    self.set_message(
                        format!("'{}' already exists", new_name),
                        MessageLevel::Error,
                    );
                    return Ok(());
                }
                crate::core::fs::rename(&old_path, &new_path).await?;
                self.set_message(format!("Renamed to '{}'", new_name), MessageLevel::Info);
                self.load_entries().await?;
                if let Some(pos) = self.entries.iter().position(|e| e.name == new_name) {
                    self.cursor = pos;
                    self.update_preview();
                }
            }
        }
        self.rename_input.clear();
        self.rename_cursor = 0;
        Ok(())
    }

    fn apply_search(&mut self) {
        if self.search_query.is_empty() {
            return;
        }
        let query = self.search_query.to_lowercase();
        let len = self.entries.len();
        for offset in 0..len {
            let idx = (self.cursor + offset) % len;
            if self.entries[idx].name.to_lowercase().contains(&query) {
                self.cursor = idx;
                self.update_preview();
                return;
            }
        }
    }

    fn search_next(&mut self, direction: i32) {
        if self.search_query.is_empty() || self.entries.is_empty() {
            return;
        }
        let query = self.search_query.to_lowercase();
        let len = self.entries.len();
        let start = (self.cursor as i32 + direction).rem_euclid(len as i32) as usize;
        for offset in 0..len {
            let idx = if direction > 0 {
                (start + offset) % len
            } else {
                (start + len - offset) % len
            };
            if self.entries[idx].name.to_lowercase().contains(&query) {
                self.cursor = idx;
                self.update_preview();
                return;
            }
        }
    }

    async fn execute_command(&mut self, cmd: &str) -> anyhow::Result<()> {
        let cmd = cmd.trim();
        let parts: Vec<&str> = cmd.splitn(2, ' ').collect();
        let command = parts[0];
        let args = parts.get(1).map(|s| s.trim()).unwrap_or("");

        match command {
            "q" | "quit" => self.should_quit = true,
            "open" => {
                if let Some(entry) = self.current_entry() {
                    let path = entry.path.clone();
                    if let Err(e) = open::that(&path) {
                        self.set_message(format!("Failed to open: {}", e), MessageLevel::Error);
                    }
                }
            }
            "cd" => {
                if !args.is_empty() {
                    let path = if args.starts_with('~') {
                        dirs::home_dir()
                            .unwrap_or_default()
                            .join(args[1..].trim_start_matches('/'))
                    } else if args.starts_with('/') {
                        PathBuf::from(args)
                    } else {
                        self.current_dir.join(args)
                    };
                    if path.is_dir() {
                        self.navigate_into(path).await?;
                    } else {
                        self.set_message(
                            format!("Not a directory: {}", args),
                            MessageLevel::Error,
                        );
                    }
                }
            }
            "sort" => {
                self.sort_method = match args {
                    "name" => SortMethod::Name,
                    "size" => SortMethod::Size,
                    "date" | "modified" | "time" => SortMethod::Modified,
                    "ext" | "extension" => SortMethod::Extension,
                    _ => {
                        self.set_message("Sort: name, size, date, ext", MessageLevel::Warning);
                        return Ok(());
                    }
                };
                self.load_entries().await?;
                self.set_message(format!("Sort: {:?}", self.sort_method), MessageLevel::Info);
            }
            "filter" => {
                if args.is_empty() || args == "clear" {
                    self.filter = None;
                    self.set_message("Filter cleared", MessageLevel::Info);
                } else {
                    match Filter::parse(args) {
                        Ok(pred) => {
                            let mut filter = self.filter.take().unwrap_or_default();
                            filter.show_hidden = self.show_hidden;
                            filter.add(pred);
                            self.filter = Some(filter);
                            self.set_message(format!("Filter: {}", args), MessageLevel::Info);
                        }
                        Err(e) => {
                            self.set_message(
                                format!("Filter error: {}", e),
                                MessageLevel::Error,
                            );
                        }
                    }
                }
            }
            "touch" => {
                if !args.is_empty() {
                    let path = self.current_dir.join(args);
                    crate::core::fs::create_file(&path).await?;
                    self.set_message(format!("Created file: {}", args), MessageLevel::Info);
                    self.load_entries().await?;
                } else {
                    self.set_message("Usage: touch <filename>", MessageLevel::Warning);
                }
            }
            "mkdir" => {
                if !args.is_empty() {
                    let path = self.current_dir.join(args);
                    crate::core::fs::create_directory(&path).await?;
                    self.set_message(format!("Created directory: {}", args), MessageLevel::Info);
                    self.load_entries().await?;
                } else {
                    self.set_message("Usage: mkdir <dirname>", MessageLevel::Warning);
                }
            }
            "help" => {
                self.set_message(
                    "j/k:move  l/Enter:open  h:parent  /:search  ::cmd  q:quit",
                    MessageLevel::Info,
                );
            }
            "theme" => {
                if args.is_empty() {
                    self.set_message("Usage: theme <name>", MessageLevel::Warning);
                } else {
                    self.set_message(format!("Theme: {}", args), MessageLevel::Info);
                }
            }
            _ => {
                self.set_message(format!("Unknown command: {}", cmd), MessageLevel::Error);
            }
        }
        Ok(())
    }

    fn save_tab_state(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.cursor = self.cursor;
            tab.path = self.current_dir.clone();
        }
    }

    async fn restore_tab_state(&mut self) -> anyhow::Result<()> {
        if let Some(tab) = self.tabs.get(self.active_tab).cloned() {
            self.current_dir = tab.path;
            self.load_entries().await?;
            self.cursor = tab.cursor.min(self.entries.len().saturating_sub(1));
            self.update_preview();
        }
        Ok(())
    }
}
