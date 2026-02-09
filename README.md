# Vessel

A premium TUI file manager built in Rust with Vim-inspired keybindings, syntax-highlighted file previews, and 8 built-in color themes.

> **[한국어 README](README.ko.md)** 도 제공됩니다.

Vessel is designed for keyboard-driven workflows. It takes cues from Neovim's modal editing model and applies them to file management: navigate with `hjkl`, yank files with `yy`, paste with `pp`, delete to trash with `dD`, rename with `cw`, and search with `/`. If you are comfortable in Vim, you already know how to use Vessel.

## Features

- **Vim-modal interface** with 5 modes: Normal, Visual, Search, Command, and Rename
- **Multi-key sequences** that mirror Vim muscle memory: `gg`, `dd`, `yy`, `pp`, `dD`, `cw`, `gt`, `gT`, `gx`, `yp`, `zm`, `zr`
- **Syntax-highlighted previews** powered by syntect (200+ languages)
- **Rich file previews**: source code, images (Kitty protocol), markdown, archives (zip/tar.gz), and directory trees
- **Fuzzy search** using the nucleo engine (same engine as Helix editor) with smart-case matching
- **Content search** (grep) across file contents with regex support
- **8 color themes**: Catppuccin Mocha (default), Tokyo Night, Gruvbox Dark, Nord, Dracula, One Dark, Rose Pine, Kanagawa
- **Git integration**: per-file status indicators, branch name display, powered by libgit2
- **Neovim integration**: open files directly in a parent Neovim instance from a `:terminal` buffer
- **Tab support** with `gt`/`gT` navigation
- **File operations**: copy, move, delete (to system trash, never `rm`), rename, create files/directories
- **Bookmarks** (`m` + register) with persistent storage
- **Navigation history** with back/forward (`Ctrl+o` / `Ctrl+i`)
- **Natural sort ordering**: `file1`, `file2`, `file10` (not `file1`, `file10`, `file2`)
- **Filter system**: filter by extension, size, modification date, glob patterns
- **File system watcher**: live directory reload on external changes via `notify`
- **Nerd Font icons** for 40+ file types and special directories
- **Configurable** via TOML with global and per-directory config files
- **Cross-platform**: macOS, Linux, and Windows (with platform-specific features)

## Installation

### From source (requires Rust 1.85+)

```bash
git clone https://github.com/pstor/vessel.git
cd vessel
cargo build --release
```

The binary will be at `target/release/vessel`. Copy it to a directory on your `$PATH`:

```bash
cp target/release/vessel ~/.local/bin/
```

### Dependencies

Vessel links against libgit2 for git integration. On most systems this is built from source automatically by the `git2` crate. If you encounter build errors related to libgit2:

**macOS:**
```bash
brew install libgit2
```

**Ubuntu/Debian:**
```bash
sudo apt install libgit2-dev cmake pkg-config
```

**Fedora:**
```bash
sudo dnf install libgit2-devel cmake
```

**Arch Linux:**
```bash
sudo pacman -S libgit2
```

## Usage

```
vessel [PATH]
```

Launch Vessel in the current directory, or in `PATH` if provided.

### Command-Line Arguments

```
USAGE:
    vessel [OPTIONS] [PATH]

ARGS:
    <PATH>    Start directory (defaults to current working directory)

OPTIONS:
    -h, --help       Print help information
    -V, --version    Print version information
```

### Quick Start

1. Launch Vessel: `vessel` or `vessel ~/projects`
2. Navigate with `j`/`k` (or arrow keys), enter directories with `l` or `Enter`
3. Go to parent with `h`, home with `~`
4. Search files with `/`, then type your query
5. Open files in your editor with `o`
6. Quit with `q`

## Keybindings

Vessel uses a Vim-inspired modal system. Press `Esc` to return to Normal mode from any other mode.

### Normal Mode

#### Navigation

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
| `-` | Go to previous directory |
| `Ctrl+o` | Navigate back in history |
| `Ctrl+i` | Navigate forward in history |

#### File Operations

| Key | Action |
|-----|--------|
| `yy` | Yank (copy) file to clipboard |
| `dd` | Cut file to clipboard |
| `pp` | Paste from clipboard |
| `dD` | Delete to system trash |
| `cw` | Rename file (enters Rename mode) |
| `a` | Create new file |
| `A` | Create new directory |
| `Space` | Toggle selection |
| `.` | Toggle hidden files |
| `o` | Open with system default application |
| `yp` | Copy file path to system clipboard |
| `gx` | Reveal in Finder (macOS) |

#### Tabs and Panels

| Key | Action |
|-----|--------|
| `gt` | Next tab |
| `gT` | Previous tab |
| `Tab` | Switch focus between file list and preview |
| `[` / `]` | Shrink / grow panel split |

#### View and Search

| Key | Action |
|-----|--------|
| `/` | Enter search mode (fuzzy search) |
| `:` | Enter command mode |
| `Ctrl+p` | Quick file jump (recursive fuzzy search) |
| `Ctrl+f` | Search file contents (grep) |
| `s` | Open sort menu |
| `zm` / `zr` | Cycle view mode forward / backward |
| `?` | Toggle help screen |
| `q` | Quit |

### Visual Mode

Enter with `v` (toggle) or `V` (range). Select multiple files, then operate on them with `dd` (cut), `yy` (yank), or `dD` (delete).

### Search Mode

Enter with `/`. Type to fuzzy-search the current directory. `Ctrl+n`/`Ctrl+p` to cycle results. `Enter` to confirm. `Esc` to cancel.

### Command Mode

Enter with `:`. Available commands:

| Command | Action |
|---------|--------|
| `:q` / `:quit` | Quit Vessel |
| `:open` | Open file with default application |
| `:term` | Open terminal in current directory |
| `:finder` | Reveal in Finder (macOS) |
| `:sort name\|size\|date\|ext` | Change sort method |
| `:filter <pattern>` | Filter files by pattern |
| `:cd <path>` | Change directory |
| `:theme <name>` | Switch color theme |
| `:help` | Show help screen |

### Rename Mode

Enter with `cw`. Inline editing with Emacs-style shortcuts: `Ctrl+a` (home), `Ctrl+e` (end), `Ctrl+w` (delete word), `Ctrl+u` (clear). `Enter` to confirm, `Esc` to cancel.

## Configuration

Vessel reads configuration from TOML files in two locations:

1. **Global config**: `~/.config/vessel/config.toml` (Linux/macOS) or `%APPDATA%\vessel\config.toml` (Windows)
2. **Local config**: `.vessel.toml` in the current directory or any parent directory (overrides global)

### Example Configuration

```toml
[general]
show_hidden = false
preview_enabled = true
confirm_delete = true
default_sort = "name"        # name, size, date, ext
default_view = "detail"      # list, detail, grid
editor = "nvim"              # override $VISUAL/$EDITOR
start_directory = "~/projects"

# Panel split ratio (0.0 to 1.0, default 0.5)
panel_ratio = 0.5

# Color theme: catppuccin-mocha, tokyo-night, gruvbox-dark, nord,
#              dracula, one-dark, rose-pine, kanagawa
[theme]
name = "catppuccin-mocha"

# Custom keybinding overrides (key string -> action name)
[keybindings]
"Ctrl+p" = "QuickJump"
"Ctrl+f" = "SearchContents"
```

### Available Themes

| Theme | Description |
|-------|-------------|
| `catppuccin-mocha` | Warm pastels on dark background (default) |
| `tokyo-night` | Cool blues inspired by Tokyo city lights |
| `gruvbox-dark` | Retro, earthy tones with high contrast |
| `nord` | Arctic, cool color palette |
| `dracula` | Dark theme with vibrant accents |
| `one-dark` | Atom-inspired dark theme |
| `rose-pine` | Muted, elegant dark palette |
| `kanagawa` | Inspired by Katsushika Hokusai's wave paintings |

Switch themes at runtime with `:theme <name>` or set a default in your config file.

## Neovim Integration

Vessel has first-class Neovim integration. There are two usage patterns:

### 1. Running Vessel inside Neovim's `:terminal`

When you run Vessel inside a Neovim `:terminal` buffer, it detects the parent Neovim instance via the `$NVIM` environment variable. Pressing `o` (open file) sends the file directly to the parent Neovim session using `nvim --server $NVIM --remote <file>`, opening it in a new buffer without spawning a separate editor process.

**Setup:**

```vim
" In your init.vim or init.lua, add a command to launch Vessel
command! Vessel terminal vessel

" Or map it to a key
nnoremap <leader>e :Vessel<CR>
```

```lua
-- Lua equivalent for init.lua
vim.api.nvim_create_user_command('Vessel', function()
  vim.cmd('terminal vessel')
end, {})

vim.keymap.set('n', '<leader>e', ':Vessel<CR>', { silent = true })
```

### 2. Standalone with $EDITOR

When running Vessel outside of Neovim, pressing `o` opens files using the editor specified by:

1. `general.editor` in your Vessel config file
2. The `$VISUAL` environment variable
3. The `$EDITOR` environment variable
4. Falls back to `nvim` if none of the above are set

For Vim-like editors (nvim, vim, vi), Vessel passes the `+N` flag to open at specific line numbers and `-p` to open multiple files in tabs.

**Recommended shell setup:**

```bash
# In your .bashrc, .zshrc, or .profile
export EDITOR="nvim"
export VISUAL="nvim"
```

### 3. Suspend and Resume

Press `Ctrl+z` to suspend Vessel (sends `SIGTSTP`, same as Vim). The terminal returns to your shell. Resume with `fg`. This is useful when you need to run a quick command without leaving Vessel.

## Korean / CJK Support

Vessel has full support for Korean (한국어), Japanese, and Chinese filenames and content.

### What works

- **Korean filenames**: Create, rename, navigate, and preview files with Korean names (e.g., `한글파일.txt`, `프로젝트/설정.toml`)
- **Column alignment**: The file list uses `unicode-width` to correctly calculate display widths. Korean characters occupy 2 terminal columns each, which is handled properly for alignment, padding, and truncation.
- **Fuzzy search**: The nucleo fuzzy matcher works with Korean input. Type `/` and enter Korean characters to search for files.
- **Content search**: `Ctrl+f` content search (grep) works with Korean text inside files.
- **Natural sort**: Korean filenames sort by Unicode codepoint order (가 < 나 < 다 < ... < 하), which matches the expected Korean dictionary order (가나다순).
- **Preview**: Korean text files display correctly in the preview panel with proper UTF-8 decoding.
- **Rename mode**: `cw` enters rename mode where Korean input works for renaming files.
- **Path breadcrumb**: Korean directory names display correctly in the breadcrumb bar.
- **Configuration**: Config files (`.vessel.toml`, `config.toml`) support Korean values.

### Terminal and IME setup

Korean input requires an Input Method Editor (IME). The terminal emulator must support IME composition for Korean characters to be entered in Search, Command, and Rename modes.

**Recommended terminals for Korean input:**

| Terminal | Korean IME | Notes |
|----------|-----------|-------|
| **iTerm2** (macOS) | Native macOS IME | Best Korean experience on macOS |
| **Kitty** (cross-platform) | Supported | Requires `allow_remote_control` for some features |
| **WezTerm** (cross-platform) | Supported | Good CJK rendering out of the box |
| **Alacritty** (cross-platform) | Supported | Needs IME enabled in config (`window.decorations_theme_variant`) |
| **GNOME Terminal** (Linux) | IBus/Fcitx | Install `ibus-hangul` or `fcitx5-hangul` |
| **Konsole** (Linux) | IBus/Fcitx | Good KDE integration |
| **Windows Terminal** | Native Windows IME | Microsoft IME or third-party Korean IME |

**Linux IME setup (if Korean input does not work):**

```bash
# Ubuntu/Debian — install Korean IME via IBus
sudo apt install ibus-hangul
ibus restart

# Or via Fcitx5
sudo apt install fcitx5 fcitx5-hangul
# Set fcitx5 as your input method in system settings

# Fedora
sudo dnf install ibus-hangul
# or
sudo dnf install fcitx5 fcitx5-hangul

# Arch Linux
sudo pacman -S ibus-hangul
# or
sudo pacman -S fcitx5 fcitx5-hangul
```

**Nerd Font for Korean:** Most Nerd Fonts include Korean glyphs. If Korean characters display as boxes, ensure your terminal font has Korean (Hangul) coverage. Fonts like **D2Coding Nerd Font**, **NanumGothicCoding Nerd Font**, or any Nerd Font patched from a CJK-supporting base font will work.

### Known limitations

- **Jamo input (individual consonants/vowels)**: Entering raw Jamo (ㄱ, ㄴ, ㅏ, ㅓ) depends on the terminal and IME. Composed syllables (가, 나, 한) always work.
- **Half-width Hangul**: The rare half-width Hangul compatibility characters (U+FFA0–U+FFDC) may not align correctly. Standard full-width Hangul (U+AC00–U+D7A3) is fully supported.

## Platform Notes

### macOS

Full support with platform-specific features:

- **Trash**: Files deleted with `dD` are sent to the macOS Trash via the system API (recoverable from Trash in Finder)
- **Reveal in Finder**: `gx` opens the parent folder in Finder with the file selected (`open -R`)
- **Quick Look**: Preview files with the native macOS Quick Look system
- **System clipboard**: `yp` copies the file path using `pbcopy`
- **Default apps**: `o` opens files with the associated macOS application (`open`)

**Requirements:**
- macOS 12 (Monterey) or later
- A terminal emulator with true-color support (iTerm2, Kitty, WezTerm, Alacritty, or the built-in Terminal.app)
- A [Nerd Font](https://www.nerdfonts.com/) for file type icons (e.g., JetBrainsMono Nerd Font, FiraCode Nerd Font)

### Linux

Full support with standard Linux tooling:

- **Trash**: Files are sent to the XDG Trash (`~/.local/share/Trash/`) via the `trash` crate, following the FreeDesktop.org trash specification
- **System clipboard**: Uses the `copypasta` crate which relies on `xclip` or `xsel` on X11, or `wl-copy`/`wl-paste` on Wayland
- **Default apps**: Opens files with `xdg-open`

**Requirements:**
- A terminal emulator with true-color support (Kitty, Alacritty, WezTerm, foot, GNOME Terminal, Konsole)
- A [Nerd Font](https://www.nerdfonts.com/) installed and configured in your terminal
- For clipboard support on X11: `xclip` or `xsel` (`sudo apt install xclip`)
- For clipboard support on Wayland: `wl-clipboard` (`sudo apt install wl-clipboard`)

### Windows

Basic support with some limitations:

- **Trash**: Files are sent to the Windows Recycle Bin
- **Clipboard**: Uses the Windows clipboard API
- **Terminal**: Requires Windows Terminal or another terminal with ANSI/true-color support. The legacy `cmd.exe` window is not supported.
- **Shell suspend** (`Ctrl+z`): Not available on Windows (no `SIGTSTP` equivalent); the key is a no-op.
- **Finder integration** (`gx`): Not available (macOS-only feature); use `o` to open files with their default Windows application instead.

**Requirements:**
- Windows 10 version 1903 or later (for proper ANSI escape code support)
- [Windows Terminal](https://aka.ms/terminal) (strongly recommended)
- A [Nerd Font](https://www.nerdfonts.com/) installed and configured in your terminal

## Troubleshooting: Key Input Issues

TUI applications read keyboard input through the terminal emulator, which means certain key combinations can be intercepted or misinterpreted before reaching Vessel. If a keybinding is not working as expected, check the following:

### 1. Terminal emulator intercepts the key

Many terminal emulators bind `Ctrl+Shift+C`, `Ctrl+Tab`, `Ctrl+n`, or other keys for their own features (new tab, copy, etc.). These keys never reach the application running inside the terminal.

**Fix:** Check your terminal emulator's settings and either unbind the conflicting key or remap it. Common offenders:
- **iTerm2**: `Ctrl+Tab` is mapped to "next tab" by default
- **GNOME Terminal**: `Ctrl+Shift+C` is mapped to "copy"
- **Windows Terminal**: `Ctrl+Shift+T` is mapped to "new tab"

### 2. tmux or screen intercepts the key

If you run Vessel inside tmux, the tmux prefix key (default `Ctrl+b`) and some other keys are consumed by tmux before they reach Vessel.

**Fix:** If you use tmux with a `Ctrl+b` prefix, that key will work fine in Vessel since Vessel does not bind `Ctrl+b`. However, if you have remapped your tmux prefix to something Vessel uses (like `Ctrl+a`), you will need to either:
- Press the prefix key twice to send it to the inner application
- Change your tmux prefix to a non-conflicting key

### 3. SSH or Mosh modifies key sequences

Remote sessions through SSH or Mosh may drop or alter modifier key information, especially for keys like `Ctrl+Shift` combinations or function keys beyond `F4`.

**Fix:** Use a terminal emulator that supports the [Kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) for more reliable key transmission over SSH. Kitty, WezTerm, and foot support this protocol.

### 4. The terminal does not support modifier key reporting

Some older terminals cannot distinguish between `Ctrl+i` and `Tab`, or between `Ctrl+m` and `Enter`, because they send the same byte. Similarly, `Ctrl+[` and `Esc` are identical at the byte level.

**Fix:** Use a modern terminal emulator. Kitty, WezTerm, Alacritty, and iTerm2 all support the enhanced key reporting that crossterm (Vessel's input library) relies on.

### 5. Nerd Font icons display as boxes or question marks

If file type icons appear as `?`, empty boxes, or tofu characters, your terminal is not using a Nerd Font.

**Fix:**
1. Download a Nerd Font from [nerdfonts.com](https://www.nerdfonts.com/) (JetBrainsMono Nerd Font and FiraCode Nerd Font are popular choices)
2. Install the font on your system
3. Set it as the font in your terminal emulator's preferences
4. Restart your terminal

### 6. Colors look wrong or washed out

Vessel uses true color (24-bit RGB). If colors appear wrong, your terminal may be falling back to 256-color mode.

**Fix:** Ensure your `$TERM` variable supports true color:
```bash
# Check current TERM
echo $TERM

# For tmux, add to .tmux.conf:
set -g default-terminal "tmux-256color"
set -ag terminal-overrides ",xterm-256color:RGB"

# Verify true color support:
# This should show a smooth gradient, not banding:
awk 'BEGIN{for(i=0;i<256;i++)printf "\033[48;2;%d;0;0m \033[0m",i;print}'
```

## Development

```bash
# Run in development mode
cargo run

# Run tests
cargo test

# Run benchmarks
cargo bench

# Check for lint warnings
cargo clippy

# Format code
cargo fmt
```

### Project Structure

```
src/
  main.rs              Entry point, terminal setup, event loop
  app.rs               Central application state machine
  event.rs             Async event multiplexer (keys, fs changes, ticks)
  config/
    mod.rs             TOML config loading (global + local)
    theme.rs           8 color themes with 17 color groups each
    keymap.rs          Keybinding configuration and parsing
    icons.rs           Nerd Font icon mappings (40+ file types)
  core/
    entry.rs           FileEntry model with metadata
    fs.rs              Async file operations (copy, move, delete, etc.)
    sort.rs            Natural sort with 4 methods
    filter.rs          Filter predicates (extension, size, date, glob)
    search.rs          Fuzzy search (nucleo) and content search (grep)
    clipboard.rs       Yank ring clipboard
    history.rs         Navigation history (back/forward)
    marks.rs           Persistent bookmarks (a-z registers)
    trash.rs           Safe delete to system trash
    watcher.rs         File system watcher with debounce
  input/
    mod.rs             Mode dispatcher and Rename mode handler
    normal.rs          Normal mode with multi-key sequence state machine
    visual.rs          Visual selection mode
    search.rs          Search input mode
    command.rs         Command palette mode
  preview/
    mod.rs             Preview dispatcher with size guard
    syntax.rs          Syntax highlighting (syntect, 200+ languages)
    text.rs            Plain text with binary detection and hex dump
    image.rs           Image preview (Kitty graphics protocol)
    directory.rs       Directory tree preview
    markdown.rs        Markdown rendering (pulldown-cmark)
    archive.rs         ZIP and tar.gz archive listing
  ui/
    mod.rs             Layout engine with responsive panel sizing
    file_list.rs       File list with git gutter and icons
    preview.rs         Preview panel renderer
    statusbar.rs       3-section status bar with mode badge
    breadcrumb.rs      Path breadcrumb with separator styling
    tab.rs             Tab bar with active/inactive styling
    popup.rs           Modal dialogs (confirm, input, select)
    widgets.rs         Spinner, progress bar, size/time formatters
  integrations/
    editor.rs          $EDITOR / Neovim integration
    git.rs             libgit2 per-file status and branch info
    macos.rs           Finder, Quick Look, system clipboard (macOS only)
    shell.rs           Shell spawn and SIGTSTP suspend
```

## License

MIT
