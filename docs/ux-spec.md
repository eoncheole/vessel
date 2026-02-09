# Vessel UX Specification

Complete UX interaction specification for vessel, a premium Vim-inspired TUI file manager.

---

## 1. Mode System

Vessel uses a Vim-inspired modal interaction model. The application is always in exactly one of five modes. Mode transitions are explicit and well-defined.

### 1.1 Mode State Machine

```
                    +--------+
           Esc ---->| Normal |<---- Esc (from any mode)
                    +--------+
                   /  |  |  \  \
                  v   /   |  V   cw
                 /   :    v   \    \
          +--------+ +-------+ +--------+ +--------+
          | Visual | | Cmd   | | Search | | Rename |
          +--------+ +-------+ +--------+ +--------+
               |         |          |           |
               Esc       Enter/Esc  Enter/Esc   Enter/Esc
               |         |          |           |
               +---------+----------+-----------+
                          |
                     +--------+
                     | Normal |
                     +--------+
```

### 1.2 Mode Descriptions

| Mode | Entry | Exit | Purpose |
|------|-------|------|---------|
| **Normal** | Default / `Esc` | Mode key | Browse, navigate, quick actions |
| **Visual** | `v` or `V` | `Esc` / action | Multi-file selection |
| **Search** | `/` | `Esc` / `Enter` | Fuzzy search current directory |
| **Command** | `:` | `Esc` / `Enter` | Command palette |
| **Rename** | `cw` | `Esc` / `Enter` | Inline file rename |

### 1.3 Mode Indicators

The current mode is displayed in the status bar at the bottom of the screen:
- **Normal**: `-- NORMAL --` (or hidden, as it is the default)
- **Visual**: `-- VISUAL --` with count of selected items
- **Search**: `/ ` followed by the search query with blinking cursor
- **Command**: `: ` followed by the command string with blinking cursor
- **Rename**: The filename becomes an editable text field with blinking cursor

---

## 2. Navigation Model

### 2.1 Cursor Movement

The cursor is a highlighted bar spanning the full width of the file list. It indicates the currently focused file or directory.

- **j/k**: Move cursor down/up by one item. When the cursor reaches the edge of the visible area, the list scrolls smoothly to keep the cursor visible with a scroll-off margin of 3 lines.
- **gg**: Jump cursor to the first item in the list. Scroll to top.
- **G**: Jump cursor to the last item in the list. Scroll to bottom.
- **Ctrl+d**: Move cursor down by half the visible page height.
- **Ctrl+u**: Move cursor up by half the visible page height.

### 2.2 Scroll-off Behavior

The cursor always maintains a minimum margin of 3 lines from the top and bottom edges of the visible area (configurable). When the cursor would violate this margin, the list scrolls to maintain it. This ensures context is always visible above and below the cursor.

### 2.3 Directory Traversal

- **h**: Navigate to the parent directory. The cursor is placed on the directory we just left. Animates with a slide-right transition.
- **l / Enter**: If the cursor is on a directory, enter it. The cursor is placed on the first item. Animates with a slide-left transition. If the cursor is on a file, open it with the default system application.
- **~**: Navigate to the user's home directory (`$HOME`).
- **-**: Navigate to the previous directory (the last directory visited before the current one, like `cd -`).

### 2.4 Navigation History

Vessel maintains a navigation history stack, similar to a web browser:

- **Ctrl+o**: Go back one step in the navigation history.
- **Ctrl+i**: Go forward one step in the navigation history.
- Every directory change pushes to the history stack.
- The history stack has a maximum depth of 100 entries.
- When navigating back and then entering a new directory, the forward history is discarded (like a browser).

---

## 3. Selection Model

### 3.1 Single Selection

- **Space**: Toggle selection on the current file. The cursor moves down after toggling. Selected files are highlighted with a distinct background color and a checkbox indicator.

### 3.2 Visual Mode — Toggle Select (v)

- Press `v` to enter Visual mode. The current file is selected.
- Move with `j/k` to move the cursor. Each file the cursor visits is toggled.
- Press `Space` to toggle individual items.
- Press `Esc` to exit Visual mode. Selections are preserved.
- Press `v` again to deselect current item and return to Normal.

### 3.3 Visual Mode — Range Select (V)

- Press `V` to enter Visual range mode. The current file is the anchor.
- Move with `j/k` to extend the selection. All files between the anchor and cursor are selected.
- The selection range updates in real-time as the cursor moves.
- Press `Esc` to cancel and deselect all.

### 3.4 Actions on Selection

When files are selected (via Space or Visual mode), file operation keys act on the entire selection:
- `dd`: Cut all selected files.
- `yy`: Yank (copy) all selected files.
- `dD`: Delete all selected files to trash.
- After a bulk action, selection is cleared and mode returns to Normal.

---

## 4. Clipboard Model

### 4.1 Internal Clipboard

Vessel maintains an internal clipboard for file operations:

- **yy**: Yank (copy) the current file (or all selected files) to the internal clipboard. The clipboard stores file paths and marks the operation as "copy."
- **dd**: Cut the current file (or all selected files) to the internal clipboard. The clipboard stores file paths and marks the operation as "cut." Cut files are visually dimmed in the file list until paste or cancel.
- **pp**: Paste from the internal clipboard to the current directory.
  - If the operation was "copy": files are copied to the current directory.
  - If the operation was "cut": files are moved to the current directory. The original dimmed entries are removed.
  - If a name conflict exists: show a prompt with options (Rename, Overwrite, Skip, Skip All).
- The clipboard persists until the next yy or dd operation overwrites it.

### 4.2 System Clipboard

- **yp**: Copy the absolute path of the current file to the system clipboard (using `pbcopy` on macOS). Shows a brief confirmation in the status bar: "Path copied to clipboard."

---

## 5. Search UX

### 5.1 Directory Search (/)

1. Press `/` to enter Search mode.
2. A search input appears at the bottom of the screen: `/ ` with a blinking cursor.
3. As the user types, the file list is filtered in real-time using fuzzy matching.
4. Matching characters in filenames are highlighted.
5. Results are sorted by match score (best match first).
6. Navigate results with `Ctrl+n`/`Ctrl+p` or `Down`/`Up` arrows.
7. Press `Enter` to navigate to the selected result and return to Normal mode.
8. Press `Esc` to cancel the search and restore the original file list.
9. Press `Backspace` to delete the last character. If the query becomes empty, all files are shown.

### 5.2 Recursive File Jump (Ctrl+p)

1. Press `Ctrl+p` to open the quick file jump overlay.
2. A floating panel appears in the center of the screen with a search input.
3. The search recursively scans subdirectories (respecting .gitignore).
4. Results show relative paths with directory context.
5. Fuzzy matching with real-time filtering.
6. Press `Enter` to navigate to the file's parent directory with the file focused.
7. Press `Esc` to cancel.

### 5.3 Content Search (Ctrl+f)

1. Press `Ctrl+f` to open content search.
2. A search input appears prompting for a search pattern.
3. Results show filename, line number, and matching line content.
4. Navigate results and press `Enter` to open the file in `$EDITOR` at the matching line.
5. Uses ripgrep (rg) if available, falls back to grep.

---

## 6. Command Palette UX

### 6.1 Entry and Display

1. Press `:` to enter Command mode.
2. A command input appears at the bottom of the screen: `: ` with a blinking cursor.
3. As the user types, an autocomplete dropdown appears above the input showing matching commands.
4. Commands are matched by prefix (e.g., typing `so` shows `:sort`).

### 6.2 Autocomplete

- `Tab`: Accept the top autocomplete suggestion, filling the command input.
- If the command takes arguments, the cursor is placed after the command name with a space.
- Subsequent `Tab` presses cycle through suggestions if multiple match.

### 6.3 Command History

- `Up`/`Down` arrows navigate through previously executed commands.
- History is stored in memory for the session (up to 50 entries).

### 6.4 Command Execution

- `Enter`: Parse and execute the command. On success, return to Normal mode. On error, show the error message in the status bar and remain in Command mode.
- `Esc`: Cancel without executing, return to Normal mode.

### 6.5 Command Reference

| Command | Arguments | Description |
|---------|-----------|-------------|
| `q` / `quit` | none | Quit vessel |
| `open` | none | Open current file with default app |
| `term` | none | Open terminal in current directory |
| `finder` | none | Reveal in Finder (macOS) |
| `git add` | none | Stage current file |
| `git diff` | none | Show git diff for current file |
| `sort` | `name\|size\|date\|ext` | Change sort order |
| `filter` | `<pattern>` | Filter files by pattern |
| `cd` | `<path>` | Change directory |
| `help` | none | Show help screen |
| `theme` | `<name>` | Switch color theme |

---

## 7. Rename Mode UX

### 7.1 Entry

1. Press `cw` in Normal mode on the current file.
2. The filename in the file list becomes an editable text field.
3. The full filename (without path) is pre-filled and fully selected.
4. The cursor is placed at the end of the filename stem (before the extension), so users can quickly rename while preserving the extension.

### 7.2 Editing

Full text editing support in the rename field:
- Type characters to insert at cursor position.
- `Backspace`: Delete character before cursor.
- `Delete`: Delete character after cursor.
- `Left`/`Right`: Move cursor within the filename.
- `Home`/`Ctrl+a`: Move cursor to the start.
- `End`/`Ctrl+e`: Move cursor to the end.
- `Ctrl+w`: Delete the word before the cursor.
- `Ctrl+u`: Clear the entire input.

### 7.3 Confirmation

- `Enter`: Confirm the rename. If the new name is valid and doesn't conflict, perform the rename and return to Normal mode. If it conflicts, show an error in the status bar and remain in Rename mode.
- `Esc`: Cancel the rename, restore the original filename, return to Normal mode.

### 7.4 Validation

- Empty filename: reject with error "Filename cannot be empty."
- Filename with `/`: reject with error "Filename cannot contain /."
- Existing filename: reject with error "A file with this name already exists."
- Permission denied: show error "Permission denied: cannot rename this file."

---

## 8. View Modes

### 8.1 List View (default)

Simple list showing:
- File icon (based on extension/type)
- Filename
- Git status indicator (if in a git repo)

### 8.2 Detail View

Extended list showing:
- File icon
- Filename
- File size (human-readable)
- Modification date
- Permissions
- Git status indicator

### 8.3 Grid View

Icon grid layout:
- Large file icon
- Filename below icon
- Columns adjust to terminal width
- Navigation wraps at row boundaries (j/k move between rows, h/l move between columns)

### 8.4 Cycling

- `zm`: Cycle forward: List -> Detail -> Grid -> List
- `zr`: Cycle backward: List -> Grid -> Detail -> List

---

## 9. Panel Management

### 9.1 Layout

The default layout has two panels:
- **Left panel**: File list (primary)
- **Right panel**: File preview

### 9.2 Focus

- `Tab`: Toggle focus between file list and preview panel.
- The focused panel has a highlighted border.
- When the preview panel is focused, j/k scroll the preview content.

### 9.3 Resizing

- `]`: Increase the width of the file list panel (shrink preview).
- `[`: Decrease the width of the file list panel (grow preview).
- Each press adjusts by 5% of the terminal width.
- Minimum panel width: 20% of terminal width.
- Maximum panel width: 80% of terminal width.

---

## 10. Sort Menu

### 10.1 Entry

Press `s` in Normal mode to open the sort menu.

### 10.2 Display

A floating menu appears with sort options:
- `n` — Sort by name (A-Z)
- `N` — Sort by name (Z-A)
- `s` — Sort by size (smallest first)
- `S` — Sort by size (largest first)
- `d` — Sort by date (oldest first)
- `D` — Sort by date (newest first)
- `e` — Sort by extension (A-Z)

### 10.3 Behavior

- Press the corresponding key to select a sort order. The menu closes and the file list re-sorts.
- Press `Esc` to close the menu without changing the sort order.
- Directories are always sorted before files (configurable).

---

## 11. Error Handling UX

### 11.1 Principles

- **Never crash**: All errors are caught and displayed as user-friendly messages.
- **Non-blocking**: Errors appear in the status bar or as dismissible dialogs, never freezing the UI.
- **Actionable**: Error messages suggest what the user can do.

### 11.2 Error Categories

| Error | Display | Message |
|-------|---------|---------|
| Permission denied | Status bar warning | "Permission denied: cannot access <file>" |
| File not found | Status bar warning | "File was moved or deleted: <file>" |
| Disk full | Error dialog | "Disk full: <X> available. Free space and try again." |
| Trash failed | Error dialog | "Cannot move to trash: <reason>. File left in place." |
| Name conflict | Inline prompt | "File already exists. (R)ename / (O)verwrite / (S)kip" |
| Invalid command | Status bar error | "Unknown command: <cmd>. Type :help for available commands." |
| Read error | Status bar warning | "Cannot read <file>: <reason>" |

### 11.3 Status Bar Messages

- Info messages (blue): Confirmations like "3 files copied" or "Path copied to clipboard."
- Warning messages (yellow): Non-fatal issues like permission denied on a single file during bulk operation.
- Error messages (red): Failed operations requiring attention.
- Messages auto-dismiss after 3 seconds, or on any keypress.

---

## 12. Confirmation Dialogs

Destructive operations require confirmation:

### 12.1 Delete Confirmation

When pressing `dD` (delete to trash):
- Single file: "Move <filename> to trash? (y/n)"
- Multiple files: "Move <N> files to trash? (y/n)"
- Press `y` to confirm, `n` or `Esc` to cancel.

### 12.2 Overwrite Confirmation

When pasting and a name conflict exists:
- "File <name> already exists. (R)ename / (O)verwrite / (S)kip / Skip (A)ll"
- `r`: Prompt for a new name.
- `o`: Overwrite the existing file.
- `s`: Skip this file.
- `a`: Skip all conflicting files.

---

## 13. Responsive Behavior

### 13.1 Terminal Resize

- The UI re-renders immediately on terminal resize.
- Panel proportions are maintained as percentages.
- If the terminal is too narrow for two panels, the preview panel is hidden.
- Minimum supported terminal size: 60 columns x 15 rows.

### 13.2 Large Directories

- Directories with 10,000+ files use virtualized rendering (only visible items are rendered).
- A loading indicator appears while scanning large directories.
- The file list becomes interactive as soon as the first batch of entries is available.

---

## 14. Accessibility

- All keybindings have arrow-key alternatives for non-Vim users.
- The help screen (`?`) shows all available keybindings for the current mode.
- High contrast between selected and unselected items.
- Status bar messages provide text-based feedback for all actions.
