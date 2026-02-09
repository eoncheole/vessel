# Vessel Keybinding Reference

Complete keybinding reference for vessel, organized by mode and category.

---

## Modes

| Key | Action | Context |
|-----|--------|---------|
| `Esc` | Return to Normal mode | Any mode |
| `v` | Enter Visual mode (toggle select) | Normal |
| `V` | Enter Visual mode (range select) | Normal |
| `/` | Enter Search mode | Normal |
| `:` | Enter Command mode | Normal |
| `cw` | Enter Rename mode | Normal |

---

## Normal Mode

### Navigation

| Key | Action |
|-----|--------|
| `j` / `Down` | Move cursor down |
| `k` / `Up` | Move cursor up |
| `h` / `Left` | Go to parent directory |
| `l` / `Right` / `Enter` | Enter directory or open file |
| `gg` | Jump to first item |
| `G` | Jump to last item |
| `Ctrl+d` | Half-page scroll down |
| `Ctrl+u` | Half-page scroll up |
| `~` | Go to home directory |
| `-` | Go to previous directory (cd -) |
| `Ctrl+o` | Navigate back in history |
| `Ctrl+i` | Navigate forward in history |

### Tabs and Panels

| Key | Action |
|-----|--------|
| `Tab` | Switch focus between file list and preview panel |
| `gt` | Next tab |
| `gT` | Previous tab |
| `[` | Shrink panel split |
| `]` | Grow panel split |

### File Operations

| Key | Action |
|-----|--------|
| `dd` | Cut selected files to clipboard |
| `yy` | Yank (copy) selected files to clipboard |
| `pp` | Paste files from clipboard |
| `dD` | Delete to system trash (never rm) |
| `cw` | Rename current file (enter Rename mode) |
| `a` | Create new file (prompts for name) |
| `A` | Create new directory (prompts for name) |
| `Space` | Toggle selection on current file |
| `.` | Toggle showing hidden files |
| `o` | Open with default system application |
| `yp` | Yank file path to system clipboard |
| `gx` | Reveal in Finder (macOS) |

### View Controls

| Key | Action |
|-----|--------|
| `zm` | Cycle view mode forward (list -> detail -> grid) |
| `zr` | Cycle view mode backward (grid -> detail -> list) |
| `s` | Open sort menu |
| `?` | Toggle help screen |
| `q` | Quit vessel |

### Power Features

| Key | Action |
|-----|--------|
| `/` | Enter search mode (fuzzy search in current directory) |
| `:` | Enter command mode (command palette) |
| `Ctrl+p` | Quick file jump (recursive fuzzy search) |
| `Ctrl+f` | Search file contents (grep) |

---

## Visual Mode

| Key | Action |
|-----|--------|
| `v` | Toggle selection on current item, return to Normal |
| `V` | Start range select (extend with j/k) |
| `j` / `k` | Move cursor and extend selection (range mode) |
| `Space` | Toggle selection on current item |
| `dd` | Cut all selected files, return to Normal |
| `yy` | Yank all selected files, return to Normal |
| `dD` | Delete all selected to trash, return to Normal |
| `Esc` | Cancel selection, return to Normal |

---

## Search Mode

| Key | Action |
|-----|--------|
| *any character* | Append to search query |
| `Backspace` | Delete last character from query |
| `Ctrl+w` | Delete last word from query |
| `Ctrl+u` | Clear entire query |
| `Enter` | Confirm selection, navigate to result |
| `Esc` | Cancel search, return to Normal |
| `Ctrl+n` / `Down` | Next search result |
| `Ctrl+p` / `Up` | Previous search result |
| `Tab` | Autocomplete from top result |

---

## Command Mode

| Key | Action |
|-----|--------|
| *any character* | Append to command string |
| `Backspace` | Delete last character |
| `Tab` | Autocomplete command |
| `Enter` | Execute command, return to Normal |
| `Esc` | Cancel, return to Normal |
| `Up` / `Down` | Navigate command history |

### Available Commands

| Command | Action |
|---------|--------|
| `:q` / `:quit` | Quit vessel |
| `:open` | Open file with default application |
| `:term` | Open terminal in current directory |
| `:finder` | Reveal current file in Finder (macOS) |
| `:git add` | Stage current file |
| `:git diff` | Show git diff for current file |
| `:sort name` | Sort by name |
| `:sort size` | Sort by size |
| `:sort date` | Sort by modification date |
| `:sort ext` | Sort by extension |
| `:filter <pattern>` | Filter files by pattern (e.g. `:filter .rs`) |
| `:cd <path>` | Change directory |
| `:help` | Show help screen |
| `:theme <name>` | Switch color theme |

---

## Rename Mode

| Key | Action |
|-----|--------|
| *any character* | Insert character at cursor |
| `Backspace` | Delete character before cursor |
| `Delete` | Delete character after cursor |
| `Left` / `Right` | Move cursor |
| `Home` / `Ctrl+a` | Move cursor to start |
| `End` / `Ctrl+e` | Move cursor to end |
| `Ctrl+w` | Delete word before cursor |
| `Ctrl+u` | Clear entire input |
| `Enter` | Confirm rename |
| `Esc` | Cancel rename, return to Normal |

---

## Multi-Key Sequences

These keybindings require pressing two keys in sequence. The first key is held in a pending state and the second key must follow within 500ms.

| Sequence | First Key (pending) | Second Key | Action |
|----------|---------------------|------------|--------|
| `gg` | `g` | `g` | Jump to first item |
| `gt` | `g` | `t` | Next tab |
| `gT` | `g` | `T` | Previous tab |
| `gx` | `g` | `x` | Open in Finder |
| `dd` | `d` | `d` | Cut to clipboard |
| `dD` | `d` | `D` | Delete to trash |
| `yy` | `y` | `y` | Yank to clipboard |
| `yp` | `y` | `p` | Yank path to system clipboard |
| `pp` | `p` | `p` | Paste from clipboard |
| `cw` | `c` | `w` | Rename (enter Rename mode) |
| `zm` | `z` | `m` | Cycle view mode forward |
| `zr` | `z` | `r` | Cycle view mode backward |
