<p align="center">
  <img src="assets/gitkey.svg" width="128" alt="gitkey logo" />
</p>

# gitkey

A minimal, keyboard-first TUI Git client for Linux and macOS — built in Rust for instant startup (`< 10ms`), zero bloat, and seamless integration with the `*key` ecosystem (`dirkey`, `clipkey`, `swaykey`).

## Why gitkey?

- **Instant Startup:** Uses `gix` (gitoxide) for fast repository discovery and status, and delegates write operations (`commit`, `push`, `pull --rebase`, `stash`) to your system `git` CLI so your SSH agent, GPG signing, and `~/.gitconfig` work automatically.
- **Word-Level Diff + Tree-sitter:** Highlights exact changed words (`similar`) alongside syntax highlighting (`tree-sitter`) for Rust, Python, TypeScript, Bash, TOML, and JSON.
- **Pre-Commit Guard:** Automatically scans staged diffs before committing for debug markers (`dbg!(`, `println!("DEBUG`, `console.log(`, `TODO(fixme)`), secrets (`sk-`, `ghp_`, `AIza`, `-----BEGIN `), and forbidden files (`GITKEY_FORBIDDEN_FILES`).
- **Commit Message Suggestion:** Instant offline Conventional Commit pre-fill on `c`, plus `Ctrl+g` inside the Commit prompt to generate a message via **Gemini API** (`GEMINI_API_KEY`) or local **Ollama** (`GITKEY_OLLAMA_MODEL`, `OLLAMA_HOST`).
- **Command Palette (`:`):** Fuzzy-search and run `commit`, `push`, `pull --rebase`, `stash`, `refresh`, `quit` without memorizing dozens of shortcuts.

## Installation

### Prerequisites

- Rust toolchain (`cargo` 1.85+)
- `git` installed and available in `PATH`

### Build from Source

```bash
git clone <your-repo-url> gitkey
cd gitkey
cargo build --release
```

The single static binary will be at `target/release/gitkey`. Copy it to your `PATH`:

```bash
install -Dm755 target/release/gitkey ~/.local/bin/gitkey
```

## Quick Start (Beginner's Walkthrough)

1. `cd` into any Git repository and run `gitkey`.
2. Use `j` / `k` (or arrow keys) to move through changed files on the left pane.
3. Read the syntax-highlighted, word-level diff on the right pane. Use `J` / `K` (or `PageDown` / `PageUp`) to scroll long diffs.
4. Press `Space` on a file to **stage** or **unstage** it:
   - **Green**: Staged
   - **Yellow**: Unstaged modifications
   - **Red (`??`)**: Untracked file
5. Press `c` to commit:
   - If the **Pre-commit Guard** detects debug code or secrets, a red warning popup appears. Press `Esc` or `n` to cancel and fix, or `y` to force commit.
   - Type your commit message and press `Enter` to commit (or `Esc` to cancel).
6. Press `:` to open the **Command Palette**, type `push` (or `pull`, `stash`, `refresh`, `quit`), and press `Enter`.

## Keybindings

| Key | Mode | Action |
|---|---|---|
| `j` / `Down` | Normal | Next file |
| `k` / `Up` | Normal | Previous file |
| `J` / `PageDown` | Normal | Scroll diff down |
| `K` / `PageUp` | Normal | Scroll diff up |
| `Space` | Normal | Stage / unstage selected file |
| `c` | Normal | Commit staged changes (runs Pre-commit Guard) |
| `A` | Normal | Amend staged changes to last commit (`--no-edit`) |
| `d` | Normal | Discard unstaged/untracked changes (with confirmation) |
| `y` | Normal | Yank file path or branch name to clipboard |
| `e` | Normal | Open selected file in `$EDITOR` |
| `1` / `2` | Normal | Switch between Status and Commit Log tabs |
| `:` | Normal | Open Command Palette |
| `r` | Normal | Refresh repository status |
| `q` / `Esc` | Normal | Quit `gitkey` |
| `Enter` | Commit / Palette | Confirm commit or run command |
| `Ctrl+g` | Commit | Generate AI commit message (Gemini API / Ollama) |
| `Esc` | Commit / Palette | Cancel and return to Normal mode |

## Sway & Shell Integration

### Sway Floating Popup (`$mod+g`)

Add to `~/.config/sway/config`:

```sway
for_window [app_id="gitkey"] floating enable, resize set 1100 700, move position center
bindsym $mod+g exec foot --app-id gitkey -e gitkey
```

### Fish Shell Alias

```fish
alias gk="gitkey"
```

### Pre-Commit Forbidden Files

Block accidental commits of sensitive local scripts (e.g. `publish-ppa.sh`):

```bash
export GITKEY_FORBIDDEN_FILES="scripts/publish-ppa.sh:.env"
```

## License

GPL-3.0
