# Vessel

Rust로 만든 프리미엄 TUI 파일 매니저. Vim 스타일 키바인딩, 구문 강조 파일 미리보기, 8가지 내장 컬러 테마를 제공합니다.

Vessel은 키보드 중심 워크플로우를 위해 설계되었습니다. Neovim의 모달 편집 모델을 파일 관리에 적용하여, `hjkl`로 탐색하고, `yy`로 파일을 복사하고, `pp`로 붙여넣고, `dD`로 휴지통에 삭제하고, `cw`로 이름을 변경하고, `/`로 검색할 수 있습니다. Vim에 익숙하다면 Vessel도 이미 사용법을 알고 있는 것입니다.

> **[English README](README.md)** is also available.

## 주요 기능

- **Vim 모달 인터페이스** — Normal, Visual, Search, Command, Rename 5가지 모드
- **멀티 키 시퀀스** — Vim 근육 기억 그대로: `gg`, `dd`, `yy`, `pp`, `dD`, `cw`, `gt`, `gT`, `gx`, `yp`, `zm`, `zr`
- **구문 강조 미리보기** — syntect 기반, 200개 이상 언어 지원
- **다양한 파일 미리보기** — 소스 코드, 이미지(Kitty 프로토콜), 마크다운, 압축 파일(zip/tar.gz), 디렉토리 트리
- **퍼지 검색** — Helix 에디터와 동일한 nucleo 엔진 사용, 스마트 대소문자 매칭
- **파일 내용 검색** — 정규식 지원 grep 검색 (`Ctrl+f`)
- **8가지 컬러 테마** — Catppuccin Mocha(기본), Tokyo Night, Gruvbox Dark, Nord, Dracula, One Dark, Rose Pine, Kanagawa
- **Git 연동** — 파일별 상태 표시, 브랜치 이름 표시 (libgit2 기반)
- **Neovim 연동** — `:terminal` 버퍼에서 부모 Neovim 인스턴스로 파일 직접 열기
- **탭 지원** — `gt`/`gT`로 탭 전환
- **파일 작업** — 복사, 이동, 삭제(시스템 휴지통으로, `rm` 절대 사용하지 않음), 이름 변경, 파일/디렉토리 생성
- **북마크** — `m` + 레지스터로 저장, 영구 보관
- **탐색 히스토리** — 뒤로/앞으로 이동 (`Ctrl+o` / `Ctrl+i`)
- **자연 정렬** — `file1`, `file2`, `file10` 순서 (`file1`, `file10`, `file2`가 아닌)
- **필터 시스템** — 확장자, 크기, 수정일, glob 패턴으로 필터링
- **파일 시스템 감시** — 외부 변경 시 `notify` 크레이트로 실시간 디렉토리 갱신
- **Nerd Font 아이콘** — 40종 이상 파일 타입 및 특수 디렉토리 아이콘
- **TOML 설정** — 전역 및 디렉토리별 설정 파일 지원
- **크로스 플랫폼** — macOS, Linux, Windows 지원 (플랫폼별 기능 포함)
- **한국어 완벽 지원** — 한글 파일명, 검색, 정렬, 미리보기, 이름 변경 모두 정상 동작

## 설치

### 소스에서 빌드 (Rust 1.85 이상 필요)

```bash
git clone https://github.com/pstor/vessel.git
cd vessel
cargo build --release
```

빌드된 바이너리는 `target/release/vessel`에 생성됩니다. `$PATH`에 포함된 디렉토리로 복사하세요:

```bash
cp target/release/vessel ~/.local/bin/
```

### 빌드 의존성

Vessel은 Git 연동을 위해 libgit2를 사용합니다. 대부분의 시스템에서 `git2` 크레이트가 자동으로 소스에서 빌드합니다. libgit2 관련 빌드 오류가 발생하면:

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

## 사용법

```
vessel [경로]
```

현재 디렉토리에서 Vessel을 실행하거나, 경로를 지정하여 해당 디렉토리에서 시작합니다.

### 커맨드라인 인자

```
사용법:
    vessel [옵션] [경로]

인자:
    <경로>    시작 디렉토리 (기본값: 현재 작업 디렉토리)

옵션:
    -h, --help       도움말 출력
    -V, --version    버전 정보 출력
```

### 빠른 시작

1. Vessel 실행: `vessel` 또는 `vessel ~/projects`
2. `j`/`k` (또는 방향키)로 탐색, `l` 또는 `Enter`로 디렉토리 진입
3. `h`로 상위 디렉토리, `~`로 홈 디렉토리
4. `/`로 파일 검색 후 검색어 입력
5. `o`로 에디터에서 파일 열기
6. `q`로 종료

## 키바인딩

Vessel은 Vim 스타일 모달 시스템을 사용합니다. 어떤 모드에서든 `Esc`를 누르면 Normal 모드로 돌아갑니다.

### Normal 모드

#### 탐색

| 키 | 동작 |
|----|------|
| `j` / `Down` | 커서 아래로 |
| `k` / `Up` | 커서 위로 |
| `h` / `Left` | 상위 디렉토리로 이동 |
| `l` / `Right` / `Enter` | 디렉토리 진입 또는 파일 열기 |
| `gg` | 첫 번째 항목으로 이동 |
| `G` | 마지막 항목으로 이동 |
| `Ctrl+d` | 반 페이지 아래로 스크롤 |
| `Ctrl+u` | 반 페이지 위로 스크롤 |
| `~` | 홈 디렉토리로 이동 |
| `-` | 이전 디렉토리로 이동 |
| `Ctrl+o` | 탐색 히스토리 뒤로 |
| `Ctrl+i` | 탐색 히스토리 앞으로 |

#### 파일 작업

| 키 | 동작 |
|----|------|
| `yy` | 파일 복사 (클립보드에 yank) |
| `dd` | 파일 잘라내기 (클립보드에 cut) |
| `pp` | 클립보드에서 붙여넣기 |
| `dD` | 시스템 휴지통으로 삭제 |
| `cw` | 파일 이름 변경 (Rename 모드 진입) |
| `a` | 새 파일 생성 |
| `A` | 새 디렉토리 생성 |
| `Space` | 선택 토글 |
| `.` | 숨김 파일 표시 토글 |
| `o` | 시스템 기본 앱으로 열기 |
| `yp` | 파일 경로를 시스템 클립보드에 복사 |
| `gx` | Finder에서 보기 (macOS) |

#### 탭 및 패널

| 키 | 동작 |
|----|------|
| `gt` | 다음 탭 |
| `gT` | 이전 탭 |
| `Tab` | 파일 목록과 미리보기 패널 간 포커스 전환 |
| `[` / `]` | 패널 비율 축소 / 확대 |

#### 보기 및 검색

| 키 | 동작 |
|----|------|
| `/` | 검색 모드 진입 (퍼지 검색) |
| `:` | 명령 모드 진입 |
| `Ctrl+p` | 빠른 파일 점프 (재귀 퍼지 검색) |
| `Ctrl+f` | 파일 내용 검색 (grep) |
| `s` | 정렬 메뉴 열기 |
| `zm` / `zr` | 보기 모드 순환 (앞으로 / 뒤로) |
| `?` | 도움말 화면 토글 |
| `q` | 종료 |

### Visual 모드

`v`(토글) 또는 `V`(범위)로 진입합니다. 여러 파일을 선택한 후 `dd`(잘라내기), `yy`(복사), `dD`(삭제)로 일괄 작업할 수 있습니다.

### Search 모드

`/`로 진입합니다. 입력하면 현재 디렉토리를 퍼지 검색합니다. `Ctrl+n`/`Ctrl+p`로 결과 순환, `Enter`로 확인, `Esc`로 취소합니다.

### Command 모드

`:`로 진입합니다. 사용 가능한 명령어:

| 명령어 | 동작 |
|--------|------|
| `:q` / `:quit` | Vessel 종료 |
| `:open` | 기본 앱으로 파일 열기 |
| `:term` | 현재 디렉토리에서 터미널 열기 |
| `:finder` | Finder에서 보기 (macOS) |
| `:sort name\|size\|date\|ext` | 정렬 방법 변경 |
| `:filter <패턴>` | 패턴으로 파일 필터링 |
| `:cd <경로>` | 디렉토리 변경 |
| `:theme <이름>` | 컬러 테마 변경 |
| `:help` | 도움말 표시 |

### Rename 모드

`cw`로 진입합니다. Emacs 스타일 단축키로 인라인 편집: `Ctrl+a`(처음), `Ctrl+e`(끝), `Ctrl+w`(단어 삭제), `Ctrl+u`(전체 지우기). `Enter`로 확인, `Esc`로 취소합니다.

## 설정

Vessel은 TOML 형식의 설정 파일을 두 곳에서 읽습니다:

1. **전역 설정**: `~/.config/vessel/config.toml` (Linux/macOS) 또는 `%APPDATA%\vessel\config.toml` (Windows)
2. **로컬 설정**: 현재 디렉토리 또는 상위 디렉토리의 `.vessel.toml` (전역 설정을 덮어씀)

### 설정 파일 예시

```toml
[general]
show_hidden = false          # 숨김 파일 표시 여부
preview_enabled = true       # 미리보기 패널 활성화
confirm_delete = true        # 삭제 시 확인 대화상자
default_sort = "name"        # 정렬: name, size, date, ext
default_view = "detail"      # 보기: list, detail, grid
editor = "nvim"              # $VISUAL/$EDITOR 대신 사용할 에디터
start_directory = "~/projects"  # 시작 디렉토리

# 패널 분할 비율 (0.0 ~ 1.0, 기본값 0.5)
panel_ratio = 0.5

# 컬러 테마 선택
[theme]
name = "catppuccin-mocha"

# 키바인딩 커스터마이징 (키 문자열 -> 액션 이름)
[keybindings]
"Ctrl+p" = "QuickJump"
"Ctrl+f" = "SearchContents"
```

### 사용 가능한 테마

| 테마 | 설명 |
|------|------|
| `catppuccin-mocha` | 따뜻한 파스텔 톤의 다크 테마 (기본값) |
| `tokyo-night` | 도쿄 야경에서 영감받은 시원한 블루 톤 |
| `gruvbox-dark` | 레트로 감성의 고대비 어스 톤 |
| `nord` | 북극의 시원한 컬러 팔레트 |
| `dracula` | 선명한 강조색의 다크 테마 |
| `one-dark` | Atom 에디터에서 영감받은 다크 테마 |
| `rose-pine` | 차분하고 우아한 다크 팔레트 |
| `kanagawa` | 카츠시카 호쿠사이의 파도 그림에서 영감 |

실행 중 `:theme <이름>` 명령으로 테마를 변경하거나, 설정 파일에서 기본 테마를 지정할 수 있습니다.

## Neovim 연동

Vessel은 Neovim과의 긴밀한 연동을 지원합니다.

### 1. Neovim `:terminal` 안에서 실행

Neovim의 `:terminal` 버퍼 안에서 Vessel을 실행하면, `$NVIM` 환경 변수를 통해 부모 Neovim 인스턴스를 자동 감지합니다. `o`(파일 열기)를 누르면 별도의 에디터 프로세스를 생성하지 않고, `nvim --server $NVIM --remote <파일>` 명령으로 부모 Neovim에 직접 파일을 전달합니다.

**설정 방법:**

```vim
" init.vim에 Vessel 실행 명령 추가
command! Vessel terminal vessel

" 키 매핑
nnoremap <leader>e :Vessel<CR>
```

```lua
-- init.lua 버전
vim.api.nvim_create_user_command('Vessel', function()
  vim.cmd('terminal vessel')
end, {})

vim.keymap.set('n', '<leader>e', ':Vessel<CR>', { silent = true })
```

### 2. 독립 실행 ($EDITOR 사용)

Neovim 밖에서 Vessel을 실행할 때, `o`를 누르면 다음 우선순위로 에디터를 선택합니다:

1. 설정 파일의 `general.editor`
2. `$VISUAL` 환경 변수
3. `$EDITOR` 환경 변수
4. 위 항목이 모두 없으면 `nvim`을 기본값으로 사용

Vim 계열 에디터(nvim, vim, vi)의 경우, 특정 줄 번호로 열기 위해 `+N` 플래그를, 여러 파일을 탭으로 열기 위해 `-p` 플래그를 자동으로 전달합니다.

**추천 셸 설정:**

```bash
# .bashrc, .zshrc 또는 .profile에 추가
export EDITOR="nvim"
export VISUAL="nvim"
```

### 3. 일시 중단 및 복귀

`Ctrl+z`를 누르면 Vessel이 일시 중단됩니다 (Vim과 동일하게 `SIGTSTP` 전송). 터미널이 셸로 돌아가며, `fg` 명령으로 복귀할 수 있습니다. Vessel을 종료하지 않고 빠르게 명령을 실행할 때 유용합니다.

## 한국어 / CJK 지원

Vessel은 한국어, 일본어, 중국어 파일명과 콘텐츠를 완벽하게 지원합니다.

### 지원 기능

- **한글 파일명** — 한글 이름으로 파일 생성, 이름 변경, 탐색, 미리보기 가능 (예: `한글파일.txt`, `프로젝트/설정.toml`)
- **컬럼 정렬** — 파일 목록에서 `unicode-width`를 사용하여 표시 너비를 정확하게 계산합니다. 한글 문자는 각각 터미널 2칸을 차지하며, 정렬, 여백, 말줄임 처리가 올바르게 동작합니다.
- **퍼지 검색** — nucleo 퍼지 매처가 한글 입력을 지원합니다. `/`를 누르고 한글로 검색어를 입력하세요.
- **내용 검색** — `Ctrl+f` 내용 검색(grep)이 파일 안의 한글 텍스트에 대해 동작합니다.
- **자연 정렬** — 한글 파일명은 유니코드 코드포인트 순서(가 < 나 < 다 < ... < 하)로 정렬되어, 한국어 사전 순서(가나다순)와 일치합니다.
- **미리보기** — 한글 텍스트 파일이 미리보기 패널에서 UTF-8 디코딩으로 올바르게 표시됩니다.
- **이름 변경** — `cw`로 이름 변경 모드에 진입하면 한글 입력으로 파일명을 변경할 수 있습니다.
- **경로 표시** — 경로 표시줄(breadcrumb)에서 한글 디렉토리명이 정상적으로 표시됩니다.
- **설정 파일** — `.vessel.toml`, `config.toml`에서 한글 값을 사용할 수 있습니다.

### 터미널 및 IME(입력기) 설정

한글 입력에는 입력기(IME)가 필요합니다. 터미널 에뮬레이터가 IME 조합을 지원해야 Search, Command, Rename 모드에서 한글을 입력할 수 있습니다.

**한글 입력 추천 터미널:**

| 터미널 | 한글 IME | 비고 |
|--------|---------|------|
| **iTerm2** (macOS) | macOS 기본 입력기 | macOS에서 최고의 한글 경험 |
| **Kitty** (크로스 플랫폼) | 지원 | 일부 기능에 `allow_remote_control` 필요 |
| **WezTerm** (크로스 플랫폼) | 지원 | CJK 렌더링이 기본적으로 우수 |
| **Alacritty** (크로스 플랫폼) | 지원 | 설정에서 IME 활성화 필요 |
| **GNOME Terminal** (Linux) | IBus/Fcitx | `ibus-hangul` 또는 `fcitx5-hangul` 설치 필요 |
| **Konsole** (Linux) | IBus/Fcitx | KDE 연동 우수 |
| **Windows Terminal** | Windows 기본 IME | Microsoft IME 또는 서드파티 한글 IME |

**Linux에서 한글 입력기 설치 방법:**

```bash
# Ubuntu/Debian — IBus 한글
sudo apt install ibus-hangul
ibus restart

# 또는 Fcitx5 한글
sudo apt install fcitx5 fcitx5-hangul
# 시스템 설정에서 fcitx5를 입력기로 설정하세요

# Fedora
sudo dnf install ibus-hangul
# 또는
sudo dnf install fcitx5 fcitx5-hangul

# Arch Linux
sudo pacman -S ibus-hangul
# 또는
sudo pacman -S fcitx5 fcitx5-hangul
```

**한글을 위한 Nerd Font:** 대부분의 Nerd Font에는 한글 글리프가 포함되어 있습니다. 한글이 네모(□)나 물음표(?)로 표시되면, 터미널 폰트가 한글(Hangul)을 지원하는지 확인하세요. **D2Coding Nerd Font**, **NanumGothicCoding Nerd Font** 또는 CJK를 지원하는 베이스 폰트에서 패치된 Nerd Font를 사용하면 됩니다.

### 알려진 제한 사항

- **자모 직접 입력** — 개별 자모(ㄱ, ㄴ, ㅏ, ㅓ) 입력은 터미널과 IME에 따라 다릅니다. 완성된 음절(가, 나, 한)은 항상 정상 동작합니다.
- **반각 한글** — 드물게 사용되는 반각 한글 호환 문자(U+FFA0~U+FFDC)는 정렬이 맞지 않을 수 있습니다. 표준 전각 한글(U+AC00~U+D7A3)은 완벽히 지원됩니다.

## 플랫폼별 안내

### macOS

플랫폼 고유 기능을 포함한 완전한 지원:

- **휴지통** — `dD`로 삭제한 파일은 시스템 API를 통해 macOS 휴지통으로 이동 (Finder 휴지통에서 복원 가능)
- **Finder에서 보기** — `gx`로 Finder에서 파일이 선택된 상태로 폴더 열기 (`open -R`)
- **Quick Look** — macOS 기본 Quick Look으로 파일 미리보기
- **시스템 클립보드** — `yp`로 `pbcopy`를 사용하여 파일 경로 복사
- **기본 앱** — `o`로 연결된 macOS 앱으로 파일 열기 (`open`)

**요구 사항:**
- macOS 12 (Monterey) 이상
- 트루 컬러를 지원하는 터미널 에뮬레이터 (iTerm2, Kitty, WezTerm, Alacritty 또는 기본 Terminal.app)
- 파일 타입 아이콘을 위한 [Nerd Font](https://www.nerdfonts.com/) (예: JetBrainsMono Nerd Font, D2Coding Nerd Font)

### Linux

표준 Linux 도구를 사용한 완전한 지원:

- **휴지통** — XDG 휴지통 사양에 따라 `~/.local/share/Trash/`로 파일 이동
- **시스템 클립보드** — X11에서는 `xclip` 또는 `xsel`, Wayland에서는 `wl-copy`/`wl-paste` 사용
- **기본 앱** — `xdg-open`으로 파일 열기

**요구 사항:**
- 트루 컬러를 지원하는 터미널 에뮬레이터 (Kitty, Alacritty, WezTerm, foot, GNOME Terminal, Konsole)
- 터미널에 [Nerd Font](https://www.nerdfonts.com/) 설치 및 설정
- X11 클립보드: `xclip` 또는 `xsel` (`sudo apt install xclip`)
- Wayland 클립보드: `wl-clipboard` (`sudo apt install wl-clipboard`)
- 한글 입력: `ibus-hangul` 또는 `fcitx5-hangul` (위의 설치 방법 참조)

### Windows

일부 제한 사항이 있는 기본 지원:

- **휴지통** — Windows 휴지통으로 파일 이동
- **클립보드** — Windows 클립보드 API 사용
- **터미널** — Windows Terminal 또는 ANSI/트루 컬러를 지원하는 터미널 필요. 레거시 `cmd.exe` 창은 지원하지 않음.
- **프로세스 일시 중단** (`Ctrl+z`) — Windows에서는 사용 불가 (`SIGTSTP` 해당 사항 없음), 키 입력 무시됨.
- **Finder 연동** (`gx`) — macOS 전용 기능이므로 사용 불가. 대신 `o`로 기본 Windows 앱으로 열기.

**요구 사항:**
- Windows 10 버전 1903 이상 (ANSI 이스케이프 코드 지원)
- [Windows Terminal](https://aka.ms/terminal) (강력 추천)
- 터미널에 [Nerd Font](https://www.nerdfonts.com/) 설치 및 설정

## 문제 해결: 키 입력 관련

TUI 앱은 터미널 에뮬레이터를 통해 키보드 입력을 읽기 때문에, 특정 키 조합이 Vessel에 도달하기 전에 가로채지거나 잘못 해석될 수 있습니다. 키바인딩이 예상대로 동작하지 않으면 다음을 확인하세요.

### 1. 터미널 에뮬레이터가 키를 가로챔

많은 터미널 에뮬레이터가 `Ctrl+Shift+C`, `Ctrl+Tab`, `Ctrl+n` 등의 키를 자체 기능(새 탭, 복사 등)에 바인딩합니다. 이 키들은 터미널 내부 앱에 전달되지 않습니다.

**해결 방법:** 터미널 에뮬레이터 설정에서 충돌하는 키를 해제하거나 다른 키로 매핑하세요.
- **iTerm2**: `Ctrl+Tab`이 기본적으로 "다음 탭"에 매핑됨
- **GNOME Terminal**: `Ctrl+Shift+C`가 "복사"에 매핑됨
- **Windows Terminal**: `Ctrl+Shift+T`가 "새 탭"에 매핑됨

### 2. tmux 또는 screen이 키를 가로챔

tmux 안에서 Vessel을 실행하면, tmux 프리픽스 키(기본 `Ctrl+b`)와 일부 키가 tmux에서 소비되어 Vessel에 전달되지 않습니다.

**해결 방법:** tmux 프리픽스가 `Ctrl+b`인 경우 Vessel은 `Ctrl+b`를 바인딩하지 않으므로 문제없습니다. 하지만 프리픽스를 Vessel이 사용하는 키(예: `Ctrl+a`)로 변경했다면:
- 프리픽스 키를 두 번 눌러 내부 앱에 전달
- tmux 프리픽스를 충돌하지 않는 키로 변경

### 3. SSH 또는 Mosh가 키 시퀀스를 변경

SSH나 Mosh를 통한 원격 세션에서 수정자 키 정보가 누락되거나 변경될 수 있습니다. 특히 `Ctrl+Shift` 조합이나 `F4` 이후의 기능 키에서 발생합니다.

**해결 방법:** [Kitty 키보드 프로토콜](https://sw.kovidgoyal.net/kitty/keyboard-protocol/)을 지원하는 터미널 에뮬레이터를 사용하면 SSH를 통한 키 전송이 더 안정적입니다. Kitty, WezTerm, foot이 이 프로토콜을 지원합니다.

### 4. 터미널이 수정자 키 보고를 지원하지 않음

일부 오래된 터미널은 `Ctrl+i`와 `Tab`, 또는 `Ctrl+m`과 `Enter`를 구분할 수 없습니다 (동일한 바이트를 전송하기 때문). 마찬가지로 `Ctrl+[`과 `Esc`도 바이트 수준에서 동일합니다.

**해결 방법:** 최신 터미널 에뮬레이터를 사용하세요. Kitty, WezTerm, Alacritty, iTerm2 모두 crossterm(Vessel의 입력 라이브러리)이 필요로 하는 향상된 키 보고를 지원합니다.

### 5. Nerd Font 아이콘이 네모나 물음표로 표시됨

파일 타입 아이콘이 `?`, 빈 네모(□), 또는 두부(tofu) 문자로 표시되면 터미널이 Nerd Font를 사용하고 있지 않은 것입니다.

**해결 방법:**
1. [nerdfonts.com](https://www.nerdfonts.com/)에서 Nerd Font 다운로드 (JetBrainsMono Nerd Font, D2Coding Nerd Font 추천)
2. 시스템에 폰트 설치
3. 터미널 에뮬레이터 설정에서 해당 폰트 지정
4. 터미널 재시작

### 6. 색상이 이상하거나 흐리게 보임

Vessel은 트루 컬러(24비트 RGB)를 사용합니다. 색상이 이상하면 터미널이 256색 모드로 폴백하고 있을 수 있습니다.

**해결 방법:** `$TERM` 변수가 트루 컬러를 지원하는지 확인하세요:
```bash
# 현재 TERM 확인
echo $TERM

# tmux의 경우 .tmux.conf에 추가:
set -g default-terminal "tmux-256color"
set -ag terminal-overrides ",xterm-256color:RGB"

# 트루 컬러 지원 확인 (부드러운 그라데이션이 보여야 함):
awk 'BEGIN{for(i=0;i<256;i++)printf "\033[48;2;%d;0;0m \033[0m",i;print}'
```

### 7. 한글 입력이 동작하지 않을 때

Search(`/`), Command(`:`), Rename(`cw`) 모드에서 한글을 입력할 수 없다면:

1. **IME가 활성화되어 있는지 확인** — macOS에서는 `Ctrl+Space` 또는 `Cmd+Space`로 한영 전환, Linux에서는 `Shift+Space` 또는 설정된 전환 키 사용
2. **터미널이 IME를 지원하는지 확인** — 위의 추천 터미널 목록 참조
3. **IBus/Fcitx 데몬이 실행 중인지 확인** (Linux):
   ```bash
   # IBus 상태 확인
   ibus daemon &

   # Fcitx5 상태 확인
   fcitx5 &
   ```
4. **환경 변수 설정 확인** (Linux):
   ```bash
   # .bashrc 또는 .zshrc에 추가
   export GTK_IM_MODULE=ibus    # 또는 fcitx
   export QT_IM_MODULE=ibus     # 또는 fcitx
   export XMODIFIERS=@im=ibus   # 또는 @im=fcitx
   ```

## 개발

```bash
# 개발 모드로 실행
cargo run

# 테스트 실행
cargo test

# 벤치마크 실행
cargo bench

# 린트 경고 확인
cargo clippy

# 코드 포맷팅
cargo fmt
```

### 프로젝트 구조

```
src/
  main.rs              진입점, 터미널 설정, 이벤트 루프
  app.rs               중앙 애플리케이션 상태 머신
  event.rs             비동기 이벤트 멀티플렉서 (키, 파일 변경, 틱)
  config/
    mod.rs             TOML 설정 로딩 (전역 + 로컬)
    theme.rs           8가지 컬러 테마 (테마당 17개 컬러 그룹)
    keymap.rs          키바인딩 설정 및 파싱
    icons.rs           Nerd Font 아이콘 매핑 (40종 이상 파일 타입)
  core/
    entry.rs           FileEntry 모델 (메타데이터 포함)
    fs.rs              비동기 파일 작업 (복사, 이동, 삭제 등)
    sort.rs            4가지 방법의 자연 정렬
    filter.rs          필터 조건 (확장자, 크기, 날짜, glob)
    search.rs          퍼지 검색 (nucleo) 및 내용 검색 (grep)
    clipboard.rs       Yank 링 클립보드
    history.rs         탐색 히스토리 (뒤로/앞으로)
    marks.rs           영구 북마크 (a~z 레지스터)
    trash.rs           시스템 휴지통으로 안전 삭제
    watcher.rs         파일 시스템 감시 (디바운스 포함)
  input/
    mod.rs             모드 디스패처 및 Rename 모드 핸들러
    normal.rs          Normal 모드 (멀티 키 시퀀스 상태 머신)
    visual.rs          Visual 선택 모드
    search.rs          Search 입력 모드
    command.rs         Command 팔레트 모드
  preview/
    mod.rs             미리보기 디스패처 (파일 크기 제한)
    syntax.rs          구문 강조 (syntect, 200종 이상 언어)
    text.rs            일반 텍스트 (바이너리 감지 및 hex dump)
    image.rs           이미지 미리보기 (Kitty 그래픽 프로토콜)
    directory.rs       디렉토리 트리 미리보기
    markdown.rs        마크다운 렌더링 (pulldown-cmark)
    archive.rs         ZIP 및 tar.gz 아카이브 목록
  ui/
    mod.rs             레이아웃 엔진 (반응형 패널 크기 조정)
    file_list.rs       파일 목록 (Git 상태 표시, 아이콘)
    preview.rs         미리보기 패널 렌더러
    statusbar.rs       3단 상태바 (모드 뱃지 포함)
    breadcrumb.rs      경로 표시줄 (구분자 스타일링)
    tab.rs             탭 바 (활성/비활성 스타일)
    popup.rs           모달 대화상자 (확인, 입력, 선택)
    widgets.rs         스피너, 진행바, 크기/시간 포맷터
  integrations/
    editor.rs          $EDITOR / Neovim 연동
    git.rs             libgit2 파일별 상태 및 브랜치 정보
    macos.rs           Finder, Quick Look, 시스템 클립보드 (macOS 전용)
    shell.rs           셸 생성 및 SIGTSTP 일시 중단
```

## 라이선스

MIT
