use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Staged,
    Unstaged,
    Untracked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub status: String,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Default)]
pub struct RepoStatus {
    pub branch: String,
    pub entries: Vec<FileChange>,
}

pub fn discover_repo(path: &Path) -> Result<gix::Repository, String> {
    gix::discover(path).map_err(|e| format!("Not a git repository: {e}"))
}

pub fn fast_status(repo: &gix::Repository) -> Result<RepoStatus, String> {
    let branch = repo
        .head_name()
        .ok()
        .flatten()
        .map(|n| n.shorten().to_string())
        .unwrap_or_else(|| "HEAD (detached)".to_string());

    let workdir = repo
        .work_dir()
        .ok_or_else(|| "Bare repository is not supported".to_string())?;

    // Use `git status --porcelain=v1` for rock-solid staged/unstaged/untracked parity
    // while keeping `gix::Repository` ready for fast in-process object/revwalk queries.
    let out = Command::new("git")
        .arg("-C")
        .arg(workdir)
        .args(["status", "--porcelain=v1"])
        .output()
        .map_err(|e| format!("Failed to run git status: {e}"))?;

    let text = String::from_utf8_lossy(&out.stdout);
    let mut entries = Vec::new();
    for line in text.lines() {
        if line.len() < 4 {
            continue;
        }
        let x = line.chars().next().unwrap_or(' ');
        let y = line.chars().nth(1).unwrap_or(' ');
        let file = line[3..].trim_matches('"').to_string();

        if x == '?' && y == '?' {
            entries.push(FileChange {
                path: file,
                status: "??".to_string(),
                kind: ChangeKind::Untracked,
            });
            continue;
        }
        if x != ' ' {
            entries.push(FileChange {
                path: file.clone(),
                status: format!("{x} "),
                kind: ChangeKind::Staged,
            });
        }
        if y != ' ' {
            entries.push(FileChange {
                path: file,
                status: format!(" {y}"),
                kind: ChangeKind::Unstaged,
            });
        }
    }

    Ok(RepoStatus { branch, entries })
}

pub fn read_diff(workdir: &Path, entry: &FileChange) -> String {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(workdir);
    match entry.kind {
        ChangeKind::Staged => {
            cmd.args(["diff", "--cached", "--", &entry.path]);
        }
        ChangeKind::Unstaged => {
            cmd.args(["diff", "--", &entry.path]);
        }
        ChangeKind::Untracked => {
            let full = workdir.join(&entry.path);
            return std::fs::read_to_string(full)
                .unwrap_or_else(|_| "(binary or unreadable file)".to_string());
        }
    }
    match cmd.output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).to_string(),
        Err(e) => format!("Error reading diff: {e}"),
    }
}

pub fn toggle_stage(workdir: &Path, entry: &FileChange) -> Result<(), String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(workdir);
    match entry.kind {
        ChangeKind::Staged => {
            cmd.args(["restore", "--staged", "--", &entry.path]);
        }
        ChangeKind::Unstaged | ChangeKind::Untracked => {
            cmd.args(["add", "--", &entry.path]);
        }
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn commit(workdir: &Path, message: &str) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(workdir)
        .args(["commit", "-m", message])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn staged_diff_text(workdir: &Path) -> String {
    Command::new("git")
        .arg("-C")
        .arg(workdir)
        .args(["diff", "--cached"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

pub fn run_git_action(workdir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(workdir)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(if msg.is_empty() { "Done".to_string() } else { msg })
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn discard_entry(workdir: &Path, entry: &FileChange) -> Result<(), String> {
    match entry.kind {
        ChangeKind::Untracked => {
            let full = workdir.join(&entry.path);
            if full.is_dir() {
                std::fs::remove_dir_all(&full).map_err(|e| e.to_string())
            } else {
                std::fs::remove_file(&full).map_err(|e| e.to_string())
            }
        }
        ChangeKind::Unstaged => {
            run_git_action(workdir, &["checkout", "--", &entry.path]).map(|_| ())
        }
        ChangeKind::Staged => Err("Unstage file first before discarding".to_string()),
    }
}

pub fn recent_commits(workdir: &Path, limit: usize) -> Vec<(String, String)> {
    let arg = format!("-n{limit}");
    let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(workdir)
        .args(["log", &arg, "--pretty=format:%h\t%s"])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(h, s)| (h.to_string(), s.to_string()))
        .collect()
}

pub fn commit_diff(workdir: &Path, hash: &str) -> String {
    Command::new("git")
        .arg("-C")
        .arg(workdir)
        .args(["show", "--stat", "--patch", hash])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}
