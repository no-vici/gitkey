use std::path::Path;

use serde_json::json;

use crate::git_ops::{ChangeKind, FileChange};

/// Instant offline Conventional Commit suggestion based on staged files and diff.
pub fn suggest_offline(entries: &[FileChange], staged_diff: &str) -> String {
    let staged: Vec<&FileChange> = entries
        .iter()
        .filter(|e| e.kind == ChangeKind::Staged)
        .collect();

    if staged.is_empty() {
        return String::new();
    }

    let all_docs = staged
        .iter()
        .all(|e| e.path.ends_with(".md") || e.path.ends_with(".tex") || e.path.starts_with("docs/"));
    let all_deps = staged
        .iter()
        .all(|e| e.path.ends_with("Cargo.toml") || e.path.ends_with("Cargo.lock") || e.path.ends_with("package.json"));
    let all_tests = staged
        .iter()
        .all(|e| e.path.contains("test"));

    let kind = if all_docs {
        "docs"
    } else if all_deps {
        "chore(deps)"
    } else if all_tests {
        "test"
    } else if staged_diff.lines().any(|l| l.starts_with('+') && (l.contains("fn ") || l.contains("pub struct "))) {
        "feat"
    } else {
        "fix"
    };

    if staged.len() == 1 {
        let name = Path::new(&staged[0].path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&staged[0].path);
        format!("{kind}: update {name}")
    } else {
        format!("{kind}: update {} files", staged.len())
    }
}

/// Generate a commit message using Gemini API (if GEMINI_API_KEY/GOOGLE_API_KEY is set)
/// or local Ollama (http://localhost:11434/api/generate).
pub fn suggest_ai(staged_diff: &str) -> Result<String, String> {
    if staged_diff.trim().is_empty() {
        return Err("No staged diff to summarize".to_string());
    }
    let truncated: String = staged_diff.chars().take(6000).collect();
    let prompt = format!(
        "Write a concise single-line Conventional Commit message (e.g. 'feat(ui): add ...') for this git diff. Return ONLY the commit message, no quotes or markdown:\n\n{truncated}"
    );

    if let Ok(api_key) = std::env::var("GEMINI_API_KEY").or_else(|_| std::env::var("GOOGLE_API_KEY"))
        && !api_key.trim().is_empty()
    {
        return call_gemini(api_key.trim(), &prompt);
    }

    call_ollama(&prompt)
}

fn call_gemini(api_key: &str, prompt: &str) -> Result<String, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={api_key}"
    );
    let body = json!({
        "contents": [{
            "parts": [{ "text": prompt }]
        }]
    });

    let mut resp = ureq::post(&url)
        .header("Content-Type", "application/json")
        .send(body.to_string())
        .map_err(|e| format!("Gemini API error: {e}"))?;
    let raw = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Gemini read error: {e}"))?;
    let val: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("Gemini parse error: {e}"))?;

    let text = val["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(|s| s.trim().lines().next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Empty response from Gemini".to_string())?;
    Ok(text)
}

fn call_ollama(prompt: &str) -> Result<String, String> {
    let host = std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://localhost:11434".to_string());
    let model = std::env::var("GITKEY_OLLAMA_MODEL").unwrap_or_else(|_| "qwen2.5-coder:7b".to_string());
    let url = format!("{}/api/generate", host.trim_end_matches('/'));
    let body = json!({
        "model": model,
        "prompt": prompt,
        "stream": false
    });

    let mut resp = ureq::post(&url)
        .header("Content-Type", "application/json")
        .send(body.to_string())
        .map_err(|e| format!("Ollama error (set GEMINI_API_KEY or run Ollama): {e}"))?;
    let raw = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Ollama read error: {e}"))?;
    let val: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("Ollama parse error: {e}"))?;

    let text = val["response"]
        .as_str()
        .map(|s| s.trim().lines().next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Empty response from Ollama".to_string())?;
    Ok(text)
}
