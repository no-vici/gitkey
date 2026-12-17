use crate::git_ops::{ChangeKind, FileChange};

const DEBUG_MARKERS: &[&str] = &["dbg!(", "println!(\"DEBUG", "console.log(", "TODO(fixme)"];
const SECRET_MARKERS: &[&str] = &[
    "-----BEGIN ",
    "sk-",
    "ghp_",
    "AIza",
];

pub fn scan_staged(entries: &[FileChange], staged_diff: &str) -> Vec<String> {
    let mut warnings = Vec::new();

    if let Ok(forbidden) = std::env::var("GITKEY_FORBIDDEN_FILES") {
        let blocked: Vec<&str> = forbidden.split(':').filter(|s| !s.is_empty()).collect();
        for e in entries.iter().filter(|e| e.kind == ChangeKind::Staged) {
            if blocked.iter().any(|b| e.path.contains(b)) {
                warnings.push(format!("Forbidden file staged: {}", e.path));
            }
        }
    }

    for line in staged_diff.lines() {
        if !line.starts_with('+') || line.starts_with("+++") {
            continue;
        }
        for marker in DEBUG_MARKERS {
            if line.contains(marker) {
                warnings.push(format!("Debug marker found: {marker}"));
            }
        }
        for marker in SECRET_MARKERS {
            if line.contains(marker) {
                warnings.push(format!("Possible secret found: {marker}..."));
            }
        }
    }

    warnings
}
