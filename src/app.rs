use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::ListState;

use crate::diff::{DiffLine, format_diff_lines};
use crate::git_ops::{self, RepoStatus};
use crate::{lint, suggest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveTab {
    Status,
    Log,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    CommitPrompt,
    LintConfirm(Vec<String>),
    DiscardConfirm(git_ops::FileChange),
    CommandPalette,
}

pub struct App {
    pub workdir: PathBuf,
    pub tab: ActiveTab,
    pub status: RepoStatus,
    pub commits: Vec<(String, String)>,
    pub list_state: ListState,
    pub log_state: ListState,
    pub selected: usize,
    pub log_selected: usize,
    pub diff_lines: Vec<DiffLine>,
    pub diff_scroll: u16,
    pub mode: InputMode,
    pub commit_msg: String,
    pub palette_query: String,
    pub status_msg: String,
    pub pending_editor: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new(workdir: PathBuf, status: RepoStatus) -> Self {
        let mut list_state = ListState::default();
        if !status.entries.is_empty() {
            list_state.select(Some(0));
        }
        let commits = git_ops::recent_commits(&workdir, 50);
        let mut log_state = ListState::default();
        if !commits.is_empty() {
            log_state.select(Some(0));
        }
        let mut app = Self {
            workdir,
            tab: ActiveTab::Status,
            status,
            commits,
            list_state,
            log_state,
            selected: 0,
            log_selected: 0,
            diff_lines: Vec::new(),
            diff_scroll: 0,
            mode: InputMode::Normal,
            commit_msg: String::new(),
            palette_query: String::new(),
            status_msg: "Ready".to_string(),
            pending_editor: None,
            should_quit: false,
        };
        app.refresh_diff();
        app
    }

    pub fn refresh_status(&mut self) {
        if let Ok(repo) = git_ops::discover_repo(&self.workdir)
            && let Ok(st) = git_ops::fast_status(&repo)
        {
            self.status = st;
            if self.status.entries.is_empty() {
                self.selected = 0;
                self.list_state.select(None);
            } else {
                if self.selected >= self.status.entries.len() {
                    self.selected = self.status.entries.len() - 1;
                }
                self.list_state.select(Some(self.selected));
            }
            self.refresh_diff();
        }
    }

    pub fn refresh_diff(&mut self) {
        self.diff_scroll = 0;
        match self.tab {
            ActiveTab::Status => {
                if let Some(entry) = self.status.entries.get(self.selected) {
                    let raw = git_ops::read_diff(&self.workdir, entry);
                    self.diff_lines = format_diff_lines(&raw, &entry.path);
                } else {
                    self.diff_lines.clear();
                }
            }
            ActiveTab::Log => {
                if let Some((hash, _)) = self.commits.get(self.log_selected) {
                    let raw = git_ops::commit_diff(&self.workdir, hash);
                    self.diff_lines = format_diff_lines(&raw, "diff.rs");
                } else {
                    self.diff_lines.clear();
                }
            }
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match self.mode.clone() {
            InputMode::Normal => self.handle_normal(key),
            InputMode::CommitPrompt => self.handle_commit_prompt(key),
            InputMode::LintConfirm(_) => self.handle_lint_confirm(key),
            InputMode::DiscardConfirm(entry) => self.handle_discard_confirm(key, entry),
            InputMode::CommandPalette => self.handle_palette(key),
        }
    }

    fn handle_normal(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('1') => {
                self.tab = ActiveTab::Status;
                self.refresh_diff();
            }
            KeyCode::Char('2') => {
                self.tab = ActiveTab::Log;
                self.commits = git_ops::recent_commits(&self.workdir, 50);
                self.refresh_diff();
            }
            KeyCode::Char('j') | KeyCode::Down => match self.tab {
                ActiveTab::Status if !self.status.entries.is_empty() => {
                    self.selected = (self.selected + 1) % self.status.entries.len();
                    self.list_state.select(Some(self.selected));
                    self.refresh_diff();
                }
                ActiveTab::Log if !self.commits.is_empty() => {
                    self.log_selected = (self.log_selected + 1) % self.commits.len();
                    self.log_state.select(Some(self.log_selected));
                    self.refresh_diff();
                }
                _ => {}
            },
            KeyCode::Char('k') | KeyCode::Up => match self.tab {
                ActiveTab::Status if !self.status.entries.is_empty() => {
                    self.selected = if self.selected == 0 {
                        self.status.entries.len() - 1
                    } else {
                        self.selected - 1
                    };
                    self.list_state.select(Some(self.selected));
                    self.refresh_diff();
                }
                ActiveTab::Log if !self.commits.is_empty() => {
                    self.log_selected = if self.log_selected == 0 {
                        self.commits.len() - 1
                    } else {
                        self.log_selected - 1
                    };
                    self.log_state.select(Some(self.log_selected));
                    self.refresh_diff();
                }
                _ => {}
            },
            KeyCode::Char('J') | KeyCode::PageDown => {
                self.diff_scroll = self.diff_scroll.saturating_add(5);
            }
            KeyCode::Char('K') | KeyCode::PageUp => {
                self.diff_scroll = self.diff_scroll.saturating_sub(5);
            }
            KeyCode::Char(' ') => {
                if let Some(entry) = self.status.entries.get(self.selected).cloned() {
                    match git_ops::toggle_stage(&self.workdir, &entry) {
                        Ok(()) => {
                            self.status_msg = format!("Toggled stage: {}", entry.path);
                            self.refresh_status();
                        }
                        Err(e) => self.status_msg = format!("Error: {e}"),
                    }
                }
            }
            KeyCode::Char('c') => {
                let has_staged = self
                    .status
                    .entries
                    .iter()
                    .any(|e| e.kind == git_ops::ChangeKind::Staged);
                if !has_staged {
                    self.status_msg = "Nothing staged to commit".to_string();
                    return;
                }
                let staged_diff = git_ops::staged_diff_text(&self.workdir);
                let warnings = lint::scan_staged(&self.status.entries, &staged_diff);
                if warnings.is_empty() {
                    self.commit_msg = suggest::suggest_offline(&self.status.entries, &staged_diff);
                    self.mode = InputMode::CommitPrompt;
                } else {
                    self.mode = InputMode::LintConfirm(warnings);
                }
            }
            KeyCode::Char('d') if self.tab == ActiveTab::Status => {
                if let Some(entry) = self.status.entries.get(self.selected).cloned() {
                    self.mode = InputMode::DiscardConfirm(entry);
                }
            }
            KeyCode::Char('A') => {
                match git_ops::run_git_action(&self.workdir, &["commit", "--amend", "--no-edit"]) {
                    Ok(m) => {
                        self.status_msg = format!("Amended: {}", m.lines().next().unwrap_or("done"));
                        self.refresh_status();
                    }
                    Err(e) => self.status_msg = format!("Amend failed: {e}"),
                }
            }
            KeyCode::Char(':') => {
                self.palette_query.clear();
                self.mode = InputMode::CommandPalette;
            }
            KeyCode::Char('r') => {
                self.refresh_status();
                self.status_msg = "Refreshed".to_string();
            }
            KeyCode::Char('y') => {
                let text = self
                    .status
                    .entries
                    .get(self.selected)
                    .map(|e| e.path.clone())
                    .unwrap_or_else(|| self.status.branch.clone());
                match copy_to_clipboard(&text) {
                    Ok(()) => self.status_msg = format!("Yanked: {text}"),
                    Err(e) => self.status_msg = e,
                }
            }
            KeyCode::Char('e') => {
                if let Some(entry) = self.status.entries.get(self.selected) {
                    self.pending_editor = Some(entry.path.clone());
                }
            }
            _ => {}
        }
    }

    fn handle_commit_prompt(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.mode = InputMode::Normal,
            KeyCode::Enter => {
                let msg = self.commit_msg.trim().to_string();
                if !msg.is_empty() {
                    match git_ops::commit(&self.workdir, &msg) {
                        Ok(out) => {
                            self.status_msg = out.lines().next().unwrap_or("Committed").to_string();
                            self.refresh_status();
                        }
                        Err(e) => self.status_msg = format!("Commit failed: {e}"),
                    }
                }
                self.mode = InputMode::Normal;
            }
            KeyCode::Backspace => {
                self.commit_msg.pop();
            }
            KeyCode::Char('g') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let staged_diff = git_ops::staged_diff_text(&self.workdir);
                match suggest::suggest_ai(&staged_diff) {
                    Ok(msg) => {
                        self.commit_msg = msg;
                        self.status_msg = "AI commit message generated".to_string();
                    }
                    Err(e) => self.status_msg = e,
                }
            }
            KeyCode::Char(c) if !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
                self.commit_msg.push(c);
            }
            _ => {}
        }
    }

    fn handle_lint_confirm(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('y') => {
                self.commit_msg.clear();
                self.mode = InputMode::CommitPrompt;
            }
            KeyCode::Esc | KeyCode::Char('n') => {
                self.mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    fn handle_discard_confirm(&mut self, key: KeyEvent, entry: git_ops::FileChange) {
        match key.code {
            KeyCode::Char('y') => {
                match git_ops::discard_entry(&self.workdir, &entry) {
                    Ok(()) => {
                        self.status_msg = format!("Discarded: {}", entry.path);
                        self.refresh_status();
                    }
                    Err(e) => self.status_msg = e,
                }
                self.mode = InputMode::Normal;
            }
            KeyCode::Esc | KeyCode::Char('n') => {
                self.mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    fn handle_palette(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.mode = InputMode::Normal,
            KeyCode::Enter => {
                let q = self.palette_query.trim().to_lowercase();
                self.mode = InputMode::Normal;
                if "commit".starts_with(&q) || q == "c" {
                    let staged_diff = git_ops::staged_diff_text(&self.workdir);
                    let warnings = lint::scan_staged(&self.status.entries, &staged_diff);
                    if warnings.is_empty() {
                        self.commit_msg.clear();
                        self.mode = InputMode::CommitPrompt;
                    } else {
                        self.mode = InputMode::LintConfirm(warnings);
                    }
                } else if "push".starts_with(&q) {
                    match git_ops::run_git_action(&self.workdir, &["push"]) {
                        Ok(m) => self.status_msg = format!("Pushed: {m}"),
                        Err(e) => self.status_msg = format!("Push failed: {e}"),
                    }
                } else if "pull".starts_with(&q) {
                    match git_ops::run_git_action(&self.workdir, &["pull", "--rebase"]) {
                        Ok(m) => {
                            self.status_msg = format!("Pulled: {m}");
                            self.refresh_status();
                        }
                        Err(e) => self.status_msg = format!("Pull failed: {e}"),
                    }
                } else if "stash".starts_with(&q) {
                    match git_ops::run_git_action(&self.workdir, &["stash", "push"]) {
                        Ok(m) => {
                            self.status_msg = format!("Stashed: {m}");
                            self.refresh_status();
                        }
                        Err(e) => self.status_msg = format!("Stash failed: {e}"),
                    }
                } else if "refresh".starts_with(&q) {
                    self.refresh_status();
                    self.status_msg = "Refreshed".to_string();
                } else if "quit".starts_with(&q) {
                    self.should_quit = true;
                }
            }
            KeyCode::Backspace => {
                self.palette_query.pop();
            }
            KeyCode::Char(c) => self.palette_query.push(c),
            _ => {}
        }
    }
}

fn copy_to_clipboard(text: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let candidates: &[(&str, &[&str])] = &[
        ("wl-copy", &[]),
        ("pbcopy", &[]),
        ("xclip", &["-selection", "clipboard"]),
    ];
    for (bin, args) in candidates {
        if let Ok(mut child) = Command::new(bin)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return Ok(());
            }
        }
    }
    Err("No clipboard tool found (wl-copy / pbcopy / xclip)".to_string())
}
