mod app;
mod diff;
mod git_ops;
mod lint;
mod suggest;
mod ui;

use std::io;
use std::path::PathBuf;
use std::process::Command;

use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use app::App;

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

fn open_in_editor(workdir: &std::path::Path, rel_path: &str) -> Result<(), String> {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);

    let full_path = workdir.join(rel_path);
    let res = Command::new(&editor)
        .arg(&full_path)
        .status()
        .map_err(|e| format!("Failed to launch {editor}: {e}"));

    let _ = enable_raw_mode();
    let _ = execute!(io::stdout(), EnterAlternateScreen);

    match res {
        Ok(st) if st.success() => Ok(()),
        Ok(st) => Err(format!("{editor} exited with {st}")),
        Err(e) => Err(e),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        default_hook(info);
    }));

    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let repo = git_ops::discover_repo(&cwd)?;
    let workdir = repo
        .work_dir()
        .ok_or("Bare repository is not supported")?
        .to_path_buf();
    let status = git_ops::fast_status(&repo)?;

    let _guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(workdir, status);
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, &mut app))?;
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key);
            if let Some(rel_path) = app.pending_editor.take() {
                match open_in_editor(&app.workdir, &rel_path) {
                    Ok(()) => {
                        app.refresh_status();
                        app.status_msg = format!("Edited {rel_path}");
                    }
                    Err(e) => app.status_msg = e,
                }
                terminal.clear()?;
            }
        }
    }

    Ok(())
}
