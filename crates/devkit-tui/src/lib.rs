//! `devkit tui`: the terminal board over core (TUI-001..007, ADR 0021).

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::io::IsTerminal;
use std::path::Path;
use std::time::{Duration, Instant};

pub mod app;
pub mod graph;
pub mod view;

/// The key types `App::key` takes, for callers that drive it.
pub use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use app::{App, EditRequest, Effect};

const POLL: Duration = Duration::from_millis(300);

/// Restores the terminal however the board ends.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        ratatui::restore();
    }
}

/// TUI-001: runs the board on `system` until the person quits.
pub fn run(root: &Path, system: Option<&str>) -> Result<(), String> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(
            "the terminal board needs a terminal: input and output must not be redirected".into(),
        );
    }
    let ws = devkit_index::open(root).map_err(|e| e.to_string())?;
    let mut app = App::new(root, ws, system)?;
    // no-color.org: any non-empty value turns colour off.
    app.color = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let mut terminal = ratatui::init();
    let _restore = Restore;
    let mut last = Instant::now();
    loop {
        let size = terminal.size().map_err(|e| e.to_string())?;
        app.set_size(size.width, size.height);
        terminal
            .draw(|f| view::draw(&app, f))
            .map_err(|e| e.to_string())?;
        if event::poll(POLL).map_err(|e| e.to_string())?
            && let Event::Key(k) = event::read().map_err(|e| e.to_string())?
            && k.kind == KeyEventKind::Press
        {
            match app.key(k) {
                Effect::Quit => return Ok(()),
                Effect::Edit(req) => edit(&mut terminal, &mut app, req),
                Effect::None => {}
            }
        }
        if last.elapsed() >= POLL {
            app.tick();
            last = Instant::now();
        }
    }
}

/// TUI-005: the editor named by VISUAL, else EDITOR, else a platform default.
// ponytail: the variable is split at spaces, so an editor path holding one needs a wrapper script.
fn editor_command() -> std::process::Command {
    let name = ["VISUAL", "EDITOR"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| if cfg!(windows) { "notepad" } else { "vi" }.into());
    let mut parts = name.split_whitespace();
    let mut cmd = std::process::Command::new(parts.next().unwrap_or("vi"));
    cmd.args(parts);
    cmd
}

fn edit(terminal: &mut DefaultTerminal, app: &mut App, req: EditRequest) {
    let tmp = std::env::temp_dir().join(format!("devkit-{}-description.md", req.id));
    if let Err(e) = std::fs::write(&tmp, &req.text) {
        return app.fail(format!("{}: {e}", tmp.display()));
    }
    ratatui::restore();
    let ran = editor_command().arg(&tmp).status();
    *terminal = ratatui::init();
    match (ran, std::fs::read_to_string(&tmp)) {
        (Ok(s), Ok(text)) if s.success() => {
            if !app.finish_edit(req, &text, &tmp) {
                let _ = std::fs::remove_file(&tmp);
            }
        }
        (Ok(s), _) => app.fail(format!("the editor ended with {s}; nothing saved")),
        (Err(e), _) => app.fail(format!("cannot run the editor: {e}")),
    }
}
