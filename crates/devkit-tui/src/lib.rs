//! `devkit tui`: the terminal board over core (TUI-001..009, ADR 0021).

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::io::IsTerminal;
use std::path::Path;
use std::time::{Duration, Instant};

pub mod app;
pub mod graph;
pub mod markdown;
pub mod text;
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

/// TUI-001: fails when input or output is not a terminal.
pub fn need_terminal() -> Result<(), String> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(
            "the terminal board needs a terminal: input and output must not be redirected".into(),
        );
    }
    Ok(())
}

/// TUI-007: the stamp walks the repository, so it is taken on its own thread
/// and keys never wait for it. The thread ends when the receiver is dropped
/// or with the process. File walks are remembered for 3 s, as under serve.
fn spawn_stamps(root: &Path) -> std::sync::mpsc::Receiver<String> {
    devkit_core::workspace::remember_walks(Duration::from_secs(3));
    let (tx, rx) = std::sync::mpsc::channel();
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(POLL);
            if tx
                .send(devkit_core::Workspace::change_stamp(&root))
                .is_err()
            {
                return;
            }
        }
    });
    rx
}

/// TUI-001: runs the board on `system` until the person quits. `web` is the
/// address of a web board served beside it, shown in the footer (TUI-011).
pub fn run(root: &Path, system: Option<&str>, web: Option<&str>) -> Result<(), String> {
    need_terminal()?;
    let stamps = spawn_stamps(root);
    let mut app = App::open(root, system)?;
    app.color = color_enabled(std::env::var_os("NO_COLOR"));
    app.web = web.map(str::to_owned);
    let mut terminal = ratatui::init();
    let _restore = Restore;
    let mut last = Instant::now();
    loop {
        let size = terminal.size().map_err(|e| e.to_string())?;
        app.set_size(size.width, size.height);
        terminal
            .draw(|f| view::draw(&app, f))
            .map_err(|e| e.to_string())?;
        // What waits for git runs once the screen says so (TUI-016).
        if app.work() {
            continue;
        }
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
            app.tick_with(stamps.try_iter().last());
            last = Instant::now();
        }
    }
}

/// TUI-008: colour is on unless `NO_COLOR` is set and not empty
/// (no-color.org).
pub fn color_enabled(no_color: Option<std::ffi::OsString>) -> bool {
    no_color.is_none_or(|v| v.is_empty())
}

/// Splits an editor command into program and arguments at spaces outside
/// double quotes. A value that names an existing file is the program alone,
/// so a path with spaces needs no quotes (TUI-005).
pub fn split_command(s: &str) -> Vec<String> {
    let s = s.trim();
    if std::path::Path::new(s).is_file() {
        return vec![s.to_string()];
    }
    let (mut out, mut cur, mut quoted, mut started) = (Vec::new(), String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            c => {
                cur.push(c);
                started = true;
            }
        }
    }
    if started {
        out.push(cur);
    }
    out
}

/// TUI-005: the editor named by VISUAL, else EDITOR, else a platform default.
fn editor_command() -> std::process::Command {
    let name = ["VISUAL", "EDITOR"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| if cfg!(windows) { "notepad" } else { "vi" }.into());
    let mut parts = split_command(&name).into_iter();
    let mut cmd = std::process::Command::new(parts.next().unwrap_or_else(|| "vi".into()));
    cmd.args(parts);
    cmd
}

/// The description file's suffix for `program`. Notepad shows a `.md` file
/// formatted and saves typed Markdown symbols escaped, so it gets plain text.
fn description_suffix(program: &std::ffi::OsStr) -> &'static str {
    match Path::new(program).file_stem() {
        Some(s) if s.eq_ignore_ascii_case("notepad") => ".txt",
        _ => ".md",
    }
}

fn edit(terminal: &mut DefaultTerminal, app: &mut App, req: EditRequest) {
    // A file with a name no one can guess, made for this edit alone and kept
    // until it is known whether the text was saved.
    let mut editor = editor_command();
    let made = tempfile::Builder::new()
        .prefix(&format!("devkit-{}-", req.id))
        .suffix(description_suffix(editor.get_program()))
        .tempfile()
        .and_then(|f| f.keep().map_err(|e| e.error));
    let (file, tmp) = match made {
        Ok(made) => made,
        Err(e) => return app.fail(format!("cannot make a file for the editor: {e}")),
    };
    drop(file);
    if let Err(e) = std::fs::write(&tmp, &req.text) {
        let _ = std::fs::remove_file(&tmp);
        return app.fail(format!("{}: {e}", tmp.display()));
    }
    ratatui::restore();
    let ran = editor.arg(&tmp).status();
    *terminal = ratatui::init();
    match (ran, std::fs::read_to_string(&tmp)) {
        (Ok(s), Ok(text)) if s.success() => {
            if !app.finish_edit(req, &text, &tmp) {
                let _ = std::fs::remove_file(&tmp);
            }
        }
        (Ok(s), _) => app.fail(format!(
            "the editor ended with {s}; nothing saved; the file is {}",
            tmp.display()
        )),
        (Err(e), _) => {
            let _ = std::fs::remove_file(&tmp);
            app.fail(format!("cannot run the editor: {e}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TUI-005: quotes keep a path with spaces in one piece.
    #[test]
    fn the_editor_command_is_split_at_spaces_outside_quotes() {
        assert_eq!(split_command("vi"), ["vi"]);
        assert_eq!(split_command("code --wait"), ["code", "--wait"]);
        assert_eq!(
            split_command(r#""C:\Program Files\Code\code.cmd" --wait"#),
            [r"C:\Program Files\Code\code.cmd", "--wait"]
        );
        assert_eq!(split_command(r#"ed "" x"#), ["ed", "", "x"]);
        assert!(split_command("  ").is_empty());
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("my editor.exe");
        std::fs::write(&file, "").unwrap();
        let name = file.to_str().unwrap();
        assert_eq!(
            split_command(name),
            [name],
            "an existing file is the program alone"
        );
    }

    // TUI-005: Notepad would save the Markdown of a .md file escaped.
    #[test]
    fn notepad_gets_the_description_as_plain_text() {
        let suffix = |p: &str| description_suffix(p.as_ref());
        for notepad in ["notepad", "NOTEPAD.EXE", "C:/Windows/notepad.exe"] {
            assert_eq!(suffix(notepad), ".txt", "{notepad}");
        }
        for other in ["vi", "code", "notepad++.exe"] {
            assert_eq!(suffix(other), ".md", "{other}");
        }
    }

    // TUI-007: the stamp arrives from its own thread and is the repository's.
    #[test]
    fn the_stamp_thread_sends_the_repository_stamp() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("devkit.toml"), "schema = 1\n").unwrap();
        let rx = spawn_stamps(dir.path());
        let got = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(got, devkit_core::Workspace::change_stamp(dir.path()));
    }

    // TUI-008
    #[test]
    fn no_color_means_set_and_not_empty() {
        assert!(color_enabled(None));
        assert!(color_enabled(Some("".into())));
        assert!(!color_enabled(Some("1".into())));
    }
}
