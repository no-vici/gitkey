use std::path::Path;

use ratatui::style::Color;
use similar::{ChangeTag, TextDiff};
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

#[derive(Debug, Clone)]
pub struct DiffSegment {
    pub text: String,
    pub fg: Color,
    pub bg: Option<Color>,
}

#[derive(Debug, Clone)]
pub struct DiffLine {
    pub segments: Vec<DiffSegment>,
}

const HIGHLIGHT_NAMES: &[&str] = &[
    "keyword",
    "function",
    "string",
    "comment",
    "type",
    "number",
    "constant",
    "operator",
    "variable",
];

fn highlight_color(idx: usize) -> Color {
    match HIGHLIGHT_NAMES.get(idx).copied() {
        Some("keyword") => Color::Magenta,
        Some("function") => Color::Blue,
        Some("string") => Color::Yellow,
        Some("comment") => Color::DarkGray,
        Some("type") => Color::Cyan,
        Some("number" | "constant") => Color::LightRed,
        _ => Color::Reset,
    }
}

fn lang_config(ext: &str) -> Option<HighlightConfiguration> {
    let mut cfg = match ext {
        "rs" => HighlightConfiguration::new(
            tree_sitter_rust::LANGUAGE.into(),
            "rust",
            tree_sitter_rust::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .ok()?,
        "py" => HighlightConfiguration::new(
            tree_sitter_python::LANGUAGE.into(),
            "python",
            tree_sitter_python::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .ok()?,
        "ts" | "tsx" => HighlightConfiguration::new(
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            "typescript",
            tree_sitter_typescript::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .ok()?,
        "sh" | "bash" | "zsh" => HighlightConfiguration::new(
            tree_sitter_bash::LANGUAGE.into(),
            "bash",
            tree_sitter_bash::HIGHLIGHT_QUERY,
            "",
            "",
        )
        .ok()?,
        "toml" => HighlightConfiguration::new(
            tree_sitter_toml_ng::LANGUAGE.into(),
            "toml",
            tree_sitter_toml_ng::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .ok()?,
        "json" => HighlightConfiguration::new(
            tree_sitter_json::LANGUAGE.into(),
            "json",
            tree_sitter_json::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .ok()?,
        _ => return None,
    };
    cfg.configure(HIGHLIGHT_NAMES);
    Some(cfg)
}

fn highlight_code_line(
    highlighter: &mut Highlighter,
    cfg: Option<&HighlightConfiguration>,
    code: &str,
    default_fg: Color,
) -> Vec<DiffSegment> {
    let Some(cfg) = cfg else {
        return vec![DiffSegment {
            text: code.to_string(),
            fg: default_fg,
            bg: None,
        }];
    };
    let Ok(events) = highlighter.highlight(cfg, code.as_bytes(), None, |_| None) else {
        return vec![DiffSegment {
            text: code.to_string(),
            fg: default_fg,
            bg: None,
        }];
    };

    let mut segs = Vec::new();
    let mut stack: Vec<Color> = Vec::new();
    for ev in events.flatten() {
        match ev {
            HighlightEvent::Source { start, end } => {
                if let Some(slice) = code.get(start..end)
                    && !slice.is_empty()
                {
                    let fg = stack.last().copied().unwrap_or(default_fg);
                    segs.push(DiffSegment {
                        text: slice.to_string(),
                        fg,
                        bg: None,
                    });
                }
            }
            HighlightEvent::HighlightStart(h) => {
                let c = highlight_color(h.0);
                stack.push(if c == Color::Reset { default_fg } else { c });
            }
            HighlightEvent::HighlightEnd => {
                stack.pop();
            }
        }
    }
    if segs.is_empty() {
        segs.push(DiffSegment {
            text: code.to_string(),
            fg: default_fg,
            bg: None,
        });
    }
    segs
}

/// Compute word-level diff + tree-sitter syntax highlighting for unified diff output.
pub fn format_diff_lines(raw_diff: &str, file_path: &str) -> Vec<DiffLine> {
    let ext = Path::new(file_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let cfg = lang_config(ext);
    let mut highlighter = Highlighter::new();

    let mut out = Vec::new();
    let lines: Vec<&str> = raw_diff.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if line.starts_with('-') && !line.starts_with("---") {
            if i + 1 < lines.len() && lines[i + 1].starts_with('+') && !lines[i + 1].starts_with("+++") {
                let old_text = &line[1..];
                let new_text = &lines[i + 1][1..];
                let diff = TextDiff::from_words(old_text, new_text);

                let mut old_segs = vec![DiffSegment {
                    text: "-".to_string(),
                    fg: Color::Red,
                    bg: None,
                }];
                let mut new_segs = vec![DiffSegment {
                    text: "+".to_string(),
                    fg: Color::Green,
                    bg: None,
                }];

                for change in diff.iter_all_changes() {
                    match change.tag() {
                        ChangeTag::Equal => {
                            old_segs.push(DiffSegment {
                                text: change.value().to_string(),
                                fg: Color::Red,
                                bg: None,
                            });
                            new_segs.push(DiffSegment {
                                text: change.value().to_string(),
                                fg: Color::Green,
                                bg: None,
                            });
                        }
                        ChangeTag::Delete => {
                            old_segs.push(DiffSegment {
                                text: change.value().to_string(),
                                fg: Color::White,
                                bg: Some(Color::Red),
                            });
                        }
                        ChangeTag::Insert => {
                            new_segs.push(DiffSegment {
                                text: change.value().to_string(),
                                fg: Color::Black,
                                bg: Some(Color::Green),
                            });
                        }
                    }
                }
                out.push(DiffLine { segments: old_segs });
                out.push(DiffLine { segments: new_segs });
                i += 2;
                continue;
            }
            let mut segs = vec![DiffSegment {
                text: "-".to_string(),
                fg: Color::Red,
                bg: None,
            }];
            segs.extend(highlight_code_line(&mut highlighter, cfg.as_ref(), &line[1..], Color::Red));
            out.push(DiffLine { segments: segs });
        } else if line.starts_with('+') && !line.starts_with("+++") {
            let mut segs = vec![DiffSegment {
                text: "+".to_string(),
                fg: Color::Green,
                bg: None,
            }];
            segs.extend(highlight_code_line(&mut highlighter, cfg.as_ref(), &line[1..], Color::Green));
            out.push(DiffLine { segments: segs });
        } else if line.starts_with("@@") {
            out.push(DiffLine {
                segments: vec![DiffSegment {
                    text: line.to_string(),
                    fg: Color::Cyan,
                    bg: None,
                }],
            });
        } else {
            let code = line.strip_prefix(' ').unwrap_or(line);
            let segs = highlight_code_line(&mut highlighter, cfg.as_ref(), code, Color::Gray);
            out.push(DiffLine { segments: segs });
        }
        i += 1;
    }

    out
}
