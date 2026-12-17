use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};

use crate::app::{ActiveTab, App, InputMode};
use crate::git_ops::ChangeKind;

pub fn draw(f: &mut Frame, app: &mut App) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(f.area());

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(32), Constraint::Percentage(68)])
        .split(root[0]);

    // Left: Status file list or Commit Log
    match app.tab {
        ActiveTab::Status => {
            let items: Vec<ListItem> = app
                .status
                .entries
                .iter()
                .map(|e| {
                    let color = match e.kind {
                        ChangeKind::Staged => Color::Green,
                        ChangeKind::Unstaged => Color::Yellow,
                        ChangeKind::Untracked => Color::Red,
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("{} ", e.status), Style::default().fg(color)),
                        Span::raw(&e.path),
                    ]))
                })
                .collect();

            let title = format!(" [1] Status ({}) | [2] Log ", app.status.branch);
            let file_list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title(title))
                .highlight_style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("▶ ");
            f.render_stateful_widget(file_list, cols[0], &mut app.list_state);
        }
        ActiveTab::Log => {
            let items: Vec<ListItem> = app
                .commits
                .iter()
                .map(|(h, s)| {
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("{h} "), Style::default().fg(Color::Yellow)),
                        Span::raw(s),
                    ]))
                })
                .collect();
            let title = format!(" [1] Status | [2] Log ({}) ", app.status.branch);
            let log_list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title(title))
                .highlight_style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("▶ ");
            f.render_stateful_widget(log_list, cols[0], &mut app.log_state);
        }
    }

    // Right: Word-level diff view
    let diff_lines: Vec<Line> = app
        .diff_lines
        .iter()
        .map(|dl| {
            let spans: Vec<Span> = dl
                .segments
                .iter()
                .map(|seg| {
                    let mut st = Style::default().fg(seg.fg);
                    if let Some(bg) = seg.bg {
                        st = st.bg(bg);
                    }
                    Span::styled(seg.text.clone(), st)
                })
                .collect();
            Line::from(spans)
        })
        .collect();

    let diff_view = Paragraph::new(diff_lines)
        .scroll((app.diff_scroll, 0))
        .block(Block::default().borders(Borders::ALL).title(" Diff (J/K scroll) "));
    f.render_widget(diff_view, cols[1]);

    // Footer
    let footer = Paragraph::new(format!(
        " {} | [Space] stage  [c] commit  [:] palette  [r] refresh  [q] quit",
        app.status_msg
    ))
    .style(Style::default().fg(Color::Cyan));
    f.render_widget(footer, root[1]);

    // Popups
    match &app.mode {
        InputMode::CommitPrompt => {
            let area = centered_rect(65, 22, f.area());
            f.render_widget(Clear, area);
            let p = Paragraph::new(format!(
                "{}\n\n[Enter] Commit   [Ctrl+g] AI Suggest (Gemini/Ollama)   [Esc] Cancel",
                app.commit_msg
            ))
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(Borders::ALL).title(" Commit Message "));
            f.render_widget(p, area);
        }
        InputMode::LintConfirm(warnings) => {
            let area = centered_rect(70, 35, f.area());
            f.render_widget(Clear, area);
            let text = format!(
                "Pre-commit warnings:\n• {}\n\nPress [y] to commit anyway, [Esc/n] to cancel.",
                warnings.join("\n• ")
            );
            let p = Paragraph::new(text)
                .wrap(Wrap { trim: false })
                .style(Style::default().fg(Color::Red))
                .block(Block::default().borders(Borders::ALL).title(" Pre-commit Guard "));
            f.render_widget(p, area);
        }
        InputMode::DiscardConfirm(entry) => {
            let area = centered_rect(60, 22, f.area());
            f.render_widget(Clear, area);
            let p = Paragraph::new(format!(
                "Discard changes to:\n{}\n\nPress [y] to discard, [Esc/n] to cancel.",
                entry.path
            ))
            .wrap(Wrap { trim: false })
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title(" Confirm Discard "));
            f.render_widget(p, area);
        }
        InputMode::CommandPalette => {
            let area = centered_rect(60, 35, f.area());
            f.render_widget(Clear, area);
            let cmds = ["commit", "push", "pull --rebase", "stash", "refresh", "quit"];
            let q = app.palette_query.trim().to_lowercase();
            let filtered: Vec<&str> = cmds
                .iter()
                .copied()
                .filter(|c| q.is_empty() || c.contains(&q))
                .collect();
            let p = Paragraph::new(format!("> {}\n\n{}", app.palette_query, filtered.join("\n")))
                .block(Block::default().borders(Borders::ALL).title(" Command Palette (Enter to run) "));
            f.render_widget(p, area);
        }
        InputMode::Normal => {}
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}
