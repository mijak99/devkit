//! The terminal board, driven with keys against temporary repositories.

use devkit_core::tickets::{self, TicketEdit};
use devkit_tui::app::{App, Effect, Modal, View};
use devkit_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A ticket file; `extra` is more frontmatter lines.
fn ticket(id: &str, status: &str, ordinal: Option<i64>, extra: &str, desc: &str) -> String {
    let o = ordinal
        .map(|o| format!("ordinal: {o}\n"))
        .unwrap_or_default();
    format!(
        "---\nid: {id}\ntitle: T {id}\nstatus: {status}\nlabels: []\n{extra}{o}---\n\n## Description\n\n<!-- SECTION:DESCRIPTION:BEGIN -->\n{desc}\n<!-- SECTION:DESCRIPTION:END -->\n\n## Acceptance Criteria\n<!-- AC:BEGIN -->\n- [ ] #1 Works\n<!-- AC:END -->\n"
    )
}

const CONFIG: &str = "task_prefix: \"task\"\ndefault_status: \"To Do\"\nstatuses: [\"To Do\", \"In Progress\", \"Done\"]\ndefinition_of_done: [\"tests pass\"]\n";

fn skeleton(systems: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut toml = String::from("schema = 1\n");
    for (name, path) in systems {
        toml += &format!("[[system]]\nname = \"{name}\"\npath = \"{path}\"\n");
        write(
            dir.path(),
            format!("{path}/backlog/config.yml").trim_start_matches("./"),
            CONFIG,
        );
    }
    write(dir.path(), "devkit.toml", &toml);
    dir
}

/// TASK-1 and TASK-2 in To Do (ordinals when `ordinals`), TASK-3 in
/// In Progress. TASK-1 is high priority and labelled fix, and both of the
/// first two hold "lock".
fn repo(ordinals: bool) -> tempfile::TempDir {
    let dir = skeleton(&[("app", ".")]);
    let r = dir.path();
    let o = |n| ordinals.then_some(n);
    write(
        r,
        "backlog/tasks/task-1 - One.md",
        &ticket(
            "TASK-1",
            "To Do",
            o(1000),
            "priority: high\n",
            "Lock accounts",
        ),
    );
    let t1 = fs::read_to_string(r.join("backlog/tasks/task-1 - One.md"))
        .unwrap()
        .replace("labels: []", "labels:\n  - fix");
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        &ticket("TASK-2", "To Do", o(2000), "", "Lock doors"),
    );
    write(
        r,
        "backlog/tasks/task-3 - Three.md",
        &ticket("TASK-3", "In Progress", None, "", "Other"),
    );
    dir
}

fn app(root: &Path) -> App {
    App::open(root, None).unwrap()
}

fn code(app: &mut App, c: KeyCode) -> Effect {
    app.key(KeyEvent::new(c, KeyModifiers::NONE))
}

fn press(app: &mut App, keys: &str) {
    for c in keys.chars() {
        code(app, KeyCode::Char(c));
    }
}

fn screen(app: &mut App, w: u16, h: u16) -> String {
    app.set_size(w, h);
    let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
    t.draw(|f| view::draw(app, f)).unwrap();
    let b = t.backend().buffer();
    (0..h)
        .map(|y| (0..w).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn files(root: &Path) -> BTreeMap<String, String> {
    fs::read_dir(root.join("backlog/tasks"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into(),
                fs::read_to_string(p).unwrap(),
            )
        })
        .collect()
}

fn file(root: &Path, id: &str) -> String {
    files(root)
        .into_iter()
        .find(|(n, _)| n.starts_with(&id.to_lowercase()))
        .unwrap()
        .1
}

fn ids(app: &App, col: usize) -> Vec<String> {
    app.cols[col]
        .cards
        .iter()
        .map(|n| app.ws.items[*n].id.clone())
        .collect()
}

fn changed(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> Vec<String> {
    b.iter()
        .filter(|(k, v)| a.get(*k) != Some(*v))
        .map(|(k, _)| k.clone())
        .collect()
}

fn without_dates(s: &str) -> String {
    s.lines()
        .filter(|l| !l.starts_with("updated_date"))
        .collect::<Vec<_>>()
        .join("\n")
}

// TUI-011
#[test]
fn the_web_address_keeps_the_end_of_the_last_line() {
    let dir = skeleton(&[("a", "a")]);
    write(
        dir.path(),
        "a/backlog/tasks/task-1 - A.md",
        &ticket("TASK-1", "To Do", None, "", "x"),
    );
    let mut app = App::open(dir.path(), None).unwrap();
    let last = |s: String| s.lines().last().unwrap().trim_end().to_string();
    assert!(!last(screen(&mut app, 100, 20)).contains("http://"));
    app.web = Some("http://127.0.0.1:7777/".into());
    let l = last(screen(&mut app, 100, 20));
    assert!(l.ends_with("http://127.0.0.1:7777/"), "{l}");
    assert!(l.starts_with(" ? help  h/l column"), "{l}");
    // Too narrow for the address: left out.
    assert!(!last(screen(&mut app, 20, 20)).contains("http://"));
}

// TUI-001
#[test]
fn opens_on_the_named_system_and_tab_switches() {
    let dir = skeleton(&[("a", "a"), ("b", "b")]);
    write(
        dir.path(),
        "a/backlog/tasks/task-1 - A.md",
        &ticket("TASK-1", "To Do", None, "", "x"),
    );
    write(
        dir.path(),
        "b/backlog/tasks/task-1 - B.md",
        &ticket("TASK-1", "Done", None, "", "x"),
    );
    let mut app = App::open(dir.path(), Some("b")).unwrap();
    assert_eq!(app.system, "b");
    assert!(screen(&mut app, 100, 20).contains("[system: b]"));
    code(&mut app, KeyCode::Tab);
    assert_eq!(app.system, "a");
    assert_eq!(ids(&app, 0), ["TASK-1"]);
    let e = App::open(dir.path(), Some("zzz")).err().unwrap();
    assert!(e.contains("systems: a, b"), "{e}");
}

// TUI-002
#[test]
fn a_small_terminal_says_so() {
    let dir = repo(true);
    assert!(screen(&mut app(dir.path()), 30, 8).contains("terminal too small"));
}

// TUI-002
#[test]
fn board_has_a_column_per_status_in_board_order() {
    let dir = repo(true);
    write(
        dir.path(),
        "backlog/tasks/task-4 - Four.md",
        &ticket("TASK-4", "Blocked", None, "", "x"),
    );
    let mut a = app(dir.path());
    let s = screen(&mut a, 120, 20);
    for head in ["To Do (2)", "In Progress (1)", "Done (0)", "Blocked (1)"] {
        assert!(s.contains(head), "{head}\n{s}");
    }
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-2"]);
    assert!(s.find("TASK-1").unwrap() < s.find("TASK-2").unwrap());
    assert!(s.contains("TASK-1 !"), "priority mark\n{s}");
    assert!(s.contains("0/1"), "acceptance progress\n{s}");
}

// TUI-002
#[test]
fn a_wide_board_scrolls_to_the_selected_column() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "ll");
    let s = screen(&mut a, 60, 20);
    assert!(s.contains("Done (0)") && !s.contains("To Do (2)"), "{s}");
}

// TUI-003
#[test]
fn moving_to_the_next_column_writes_the_status_only() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let before = files(dir.path());
    press(&mut a, "L");
    let after = files(dir.path());
    assert_eq!(changed(&before, &after), ["task-1 - One.md"]);
    let t = file(dir.path(), "task-1");
    assert!(
        t.contains("status: In Progress") && !t.contains("ordinal"),
        "{t}"
    );
    assert_eq!(
        (a.col, ids(&a, 1)),
        (1, vec!["TASK-1".to_string(), "TASK-3".into()])
    );
    // The selection followed the ticket.
    assert_eq!(
        a.current().map(|n| a.ws.items[n].id.clone()).as_deref(),
        Some("TASK-1")
    );
    press(&mut a, "H");
    assert_eq!(a.col, 0);
}

// TUI-003
#[test]
fn shift_arrows_do_what_capital_hjkl_do() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let shift = |a: &mut App, c| a.key(KeyEvent::new(c, KeyModifiers::SHIFT));
    shift(&mut a, KeyCode::Right);
    assert_eq!(a.col, 1);
    shift(&mut a, KeyCode::Left);
    assert_eq!(a.col, 0);
    let first = ids(&a, 0);
    shift(&mut a, KeyCode::Up);
    assert_ne!(ids(&a, 0), first);
    shift(&mut a, KeyCode::Down);
    assert_eq!(ids(&a, 0), first);
}

// TUI-003
#[test]
fn first_reorder_in_a_column_without_ordinals_writes_one_file() {
    let dir = repo(false);
    let mut a = app(dir.path());
    let before = files(dir.path());
    press(&mut a, "jK");
    assert_eq!(changed(&before, &files(dir.path())), ["task-2 - Two.md"]);
    assert_eq!(ids(&a, 0), ["TASK-2", "TASK-1"]);
}

// TUI-003
#[test]
fn a_move_that_changes_nothing_writes_nothing() {
    let dir = repo(true);
    let before = files(dir.path());
    let mut a = app(dir.path());
    press(&mut a, "KH"); // the first card up, the first column left
    press(&mut a, "jJ"); // the last card down
    assert_eq!(files(dir.path()), before);
    assert!(a.message.is_none());
}

// TUI-007
#[test]
fn a_move_is_applied_to_the_file_as_it_is() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let t1 = file(dir.path(), "task-1").replace("T TASK-1", "Edited elsewhere");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t1);
    press(&mut a, "L");
    let t = file(dir.path(), "task-1");
    assert!(
        t.contains("title: Edited elsewhere") && t.contains("status: In Progress"),
        "{t}"
    );
}

// TUI-003
#[test]
fn a_move_the_core_refuses_changes_nothing() {
    let dir = repo(true);
    write(
        dir.path(),
        "backlog/tasks/task-5 - Five.md",
        &ticket("TASK-5", "Done", None, "", "x"),
    );
    write(
        dir.path(),
        "backlog/tasks/task-4 - Four.md",
        &ticket("TASK-4", "Blocked", None, "", "x"),
    );
    let mut a = app(dir.path());
    let before = files(dir.path());
    press(&mut a, "ll");
    press(&mut a, "L"); // to the column of a status the configuration does not list
    assert_eq!(files(dir.path()), before);
    let m = a.message.as_ref().unwrap();
    assert!(
        m.error && m.text.contains("unknown status `Blocked`"),
        "{}",
        m.text
    );
    assert_eq!(ids(&a, 2), ["TASK-5"]);
}

// TUI-004
#[test]
fn the_ticket_view_shows_every_section() {
    let dir = repo(true);
    let t = file(dir.path(), "task-1").replace(
        "\n## Acceptance",
        "\n## Implementation Plan\n\n<!-- SECTION:PLAN:BEGIN -->\nStep one\n<!-- SECTION:PLAN:END -->\n\n## Acceptance",
    );
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t);
    let mut a = app(dir.path());
    code(&mut a, KeyCode::Enter);
    let s = screen(&mut a, 80, 30);
    for want in [
        "TASK-1  T TASK-1",
        "Status:     To Do",
        "Priority:   high",
        "Labels:     fix",
        "Lock accounts",
        "[ ] #1 Works",
        "Step one",
    ] {
        assert!(s.contains(want), "{want}\n{s}");
    }
    assert!(!s.contains("<!--"));
    let long = (0..80)
        .map(|i| format!("- line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    write(
        dir.path(),
        "backlog/tasks/task-1 - One.md",
        &file(dir.path(), "task-1").replace("Lock accounts", &long),
    );
    a.tick();
    press(&mut a, "G");
    let s = screen(&mut a, 80, 30);
    assert!(
        s.contains("[ ] #1 Works") && !s.contains("TASK-1  T TASK-1"),
        "{s}"
    );
    code(&mut a, KeyCode::Esc);
    assert!(screen(&mut a, 80, 30).contains("To Do (2)"));
}

// TUI-005
#[test]
fn field_edits_write_what_the_core_writes() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let before = file(dir.path(), "task-1");
    press(&mut a, "t");
    for _ in 0..8 {
        code(&mut a, KeyCode::Backspace);
    }
    press(&mut a, "New title");
    code(&mut a, KeyCode::Enter);
    let ws = devkit_index::open(dir.path()).unwrap();
    let want = tickets::edit(
        &ws,
        ws.system("app").unwrap(),
        &before,
        &TicketEdit {
            title: Some("New title".into()),
            ..TicketEdit::default()
        },
    )
    .unwrap();
    assert_eq!(
        without_dates(&file(dir.path(), "task-1")),
        without_dates(&want)
    );
    // Status and priority are chosen from lists; labels and assignees are typed.
    press(&mut a, "s");
    code(&mut a, KeyCode::Down);
    code(&mut a, KeyCode::Enter);
    press(&mut a, "pjj");
    code(&mut a, KeyCode::Enter);
    let t = file(dir.path(), "task-1");
    assert!(
        t.contains("status: In Progress") && t.contains("priority: low"),
        "{t}"
    );
    press(&mut a, "#, new");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "ame");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "mv1");
    code(&mut a, KeyCode::Enter);
    let t = file(dir.path(), "task-1");
    assert!(
        t.contains("- fix")
            && t.contains("- new")
            && t.contains("- me")
            && t.contains("milestone: v1"),
        "{t}"
    );
}

// TUI-005
#[test]
fn a_value_the_core_refuses_writes_nothing() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let before = files(dir.path());
    press(&mut a, "t");
    for _ in 0..8 {
        code(&mut a, KeyCode::Backspace);
    }
    code(&mut a, KeyCode::Enter);
    assert_eq!(files(dir.path()), before);
    assert!(a.message.as_ref().unwrap().text.contains("title is empty"));
}

// TUI-005
#[test]
fn a_new_ticket_takes_the_default_status_from_any_column() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "llnBrand new");
    code(&mut a, KeyCode::Enter);
    let t = file(dir.path(), "task-4");
    assert!(
        t.contains("title: Brand new") && t.contains("status: To Do") && t.contains("tests pass"),
        "{t}"
    );
    assert_eq!(
        a.current().map(|n| a.ws.items[n].id.clone()).as_deref(),
        Some("TASK-4")
    );
}

// TUI-005
#[test]
fn the_description_goes_through_the_editor_and_the_core() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let Effect::Edit(req) = press_e(&mut a) else {
        panic!("no editor")
    };
    assert_eq!(req.text, "Lock accounts");
    let tmp = dir.path().join("edit.md");
    assert!(
        !a.finish_edit(req, "Lock accounts\n", &tmp),
        "unchanged text saves nothing"
    );
    assert!(file(dir.path(), "task-1").contains("Lock accounts"));
    let Effect::Edit(req) = press_e(&mut a) else {
        panic!()
    };
    assert!(!a.finish_edit(req, "Rewritten\nin two lines\n", &tmp));
    assert!(
        file(dir.path(), "task-1")
            .contains("Rewritten\nin two lines\n<!-- SECTION:DESCRIPTION:END -->")
    );
}

fn press_e(a: &mut App) -> Effect {
    a.key(KeyEvent::new(KeyCode::Char('E'), KeyModifiers::SHIFT))
}

// TUI-006
#[test]
fn words_and_a_filter_narrow_the_board() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "/lock");
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-2"], "narrowed as typed");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "f");
    code(&mut a, KeyCode::Enter); // label
    code(&mut a, KeyCode::Down); // Any, fix
    code(&mut a, KeyCode::Enter);
    let s = screen(&mut a, 100, 20);
    assert_eq!(ids(&a, 0), ["TASK-1"]);
    assert!(
        s.contains("To Do (1)") && s.contains("In Progress (0)") && s.contains("/lock  label:fix"),
        "{s}"
    );
    code(&mut a, KeyCode::Esc);
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-2"]);
    assert_eq!(ids(&a, 1), ["TASK-3"]);
}

// TUI-006
#[test]
fn a_release_filter_offers_the_highest_version_first_and_combines() {
    let dir = repo(true);
    for (id, name, release) in [
        ("task-1", "One", "0.10.0"),
        ("task-2", "Two", "0.9.0"),
        ("task-3", "Three", "0.10.0"),
    ] {
        let t =
            file(dir.path(), id).replacen("labels:", &format!("release: {release}\nlabels:"), 1);
        write(dir.path(), &format!("backlog/tasks/{id} - {name}.md"), &t);
    }
    write(
        dir.path(),
        "backlog/tasks/task-4 - Four.md",
        &ticket("TASK-4", "To Do", None, "", "Lock windows"),
    );
    let mut a = app(dir.path());
    press(&mut a, "f");
    let at = options(&a).iter().position(|o| o == "release").unwrap();
    for _ in 0..at {
        code(&mut a, KeyCode::Down);
    }
    code(&mut a, KeyCode::Enter);
    assert_eq!(options(&a), ["Any", "0.10.0", "0.9.0"]);
    code(&mut a, KeyCode::Down);
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 0), ["TASK-1"]);
    assert_eq!(ids(&a, 1), ["TASK-3"]);
    assert!(screen(&mut a, 100, 20).contains("release:0.10.0"));
    press(&mut a, "/lock");
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 0), ["TASK-1"]);
    assert!(ids(&a, 1).is_empty(), "words and the release combine");
}

// TUI-006
#[test]
fn cancelling_a_search_restores_the_board_and_nothing_matching_says_so() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "/zzz");
    assert!(screen(&mut a, 100, 20).contains("no ticket matches"));
    code(&mut a, KeyCode::Esc);
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-2"]);
}

// TUI-006
#[test]
fn reordering_while_narrowed_uses_the_cards_shown() {
    let dir = repo(false);
    let t3 = ticket("TASK-3", "To Do", None, "", "x").replace("labels: []", "labels:\n  - fix");
    write(dir.path(), "backlog/tasks/task-3 - Three.md", &t3);
    let mut a = app(dir.path());
    press(&mut a, "f");
    code(&mut a, KeyCode::Enter);
    code(&mut a, KeyCode::Down);
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-3"]);
    let before = files(dir.path());
    press(&mut a, "jK");
    assert_eq!(changed(&before, &files(dir.path())), ["task-3 - Three.md"]);
    code(&mut a, KeyCode::Esc);
    assert_eq!(ids(&a, 0), ["TASK-3", "TASK-1", "TASK-2"]);
}

// TUI-007
#[test]
fn changes_on_disk_appear_and_the_selection_stays() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "j");
    let t1 = file(dir.path(), "task-1").replace("status: To Do", "status: Done");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t1);
    assert!(a.tick());
    assert_eq!(ids(&a, 0), ["TASK-2"]);
    assert_eq!(ids(&a, 2), ["TASK-1"]);
    assert_eq!(
        a.current().map(|n| a.ws.items[n].id.clone()).as_deref(),
        Some("TASK-2")
    );
    assert_eq!(a.message.as_ref().unwrap().text, "reloaded");
    assert!(!a.tick(), "nothing changed");
}

// TUI-007
#[test]
fn a_tick_without_a_new_stamp_does_not_reload() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let t1 = file(dir.path(), "task-1").replace("status: To Do", "status: Done");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t1);
    assert!(!a.tick_with(None), "no stamp arrived, so nothing is read");
    assert_eq!(ids(&a, 2), Vec::<&str>::new());
    assert!(a.tick(), "the stamp differs, so the board reloads");
    assert_eq!(ids(&a, 2), ["TASK-1"]);
}

// TUI-007
#[test]
fn a_stale_field_write_is_refused() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "t");
    let t1 = file(dir.path(), "task-1").replace("status: To Do", "status: Done");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t1);
    press(&mut a, "x");
    code(&mut a, KeyCode::Enter);
    assert_eq!(file(dir.path(), "task-1"), t1);
    assert!(a.message.as_ref().unwrap().text.contains("changed on disk"));
    assert_eq!(ids(&a, 2), ["TASK-1"], "the board shows the file as it is");
}

// TUI-007
#[test]
fn a_stale_description_keeps_the_editors_text() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let Effect::Edit(req) = press_e(&mut a) else {
        panic!()
    };
    let t1 = file(dir.path(), "task-1").replace("status: To Do", "status: Done");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t1);
    let tmp = dir.path().join("kept.md");
    assert!(
        a.finish_edit(req, "Mine\n", &tmp),
        "the file with the text must stay"
    );
    assert_eq!(file(dir.path(), "task-1"), t1);
    let m = a.message.as_ref().unwrap();
    assert!(
        m.text.contains("changed on disk") && m.text.contains("kept.md"),
        "{}",
        m.text
    );
}

/// The foreground of the first cell of `text` on the drawn board.
fn fg_of(app: &mut App, w: u16, h: u16, text: &str) -> ratatui::style::Color {
    app.set_size(w, h);
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| view::draw(app, f)).unwrap();
    let b = term.backend().buffer();
    for y in 0..h {
        let row: String = (0..w).map(|x| b[(x, y)].symbol()).collect();
        if let Some(at) = row.find(text) {
            let x = row[..at].chars().count() as u16;
            return b[(x, y)].fg;
        }
    }
    panic!("{text} is not on the screen");
}

// TUI-008
#[test]
fn columns_are_coloured_by_role() {
    use ratatui::style::Color;
    let dir = repo(true);
    write(
        dir.path(),
        "backlog/tasks/task-4 - Four.md",
        &ticket("TASK-4", "Blocked", None, "", "x"),
    );
    let mut a = app(dir.path());
    assert_eq!(fg_of(&mut a, 120, 20, "To Do"), Color::Blue);
    assert_eq!(fg_of(&mut a, 120, 20, "In Progress"), Color::Yellow);
    assert_eq!(fg_of(&mut a, 120, 20, "Done"), Color::Green);
    assert_eq!(fg_of(&mut a, 120, 20, "Blocked"), Color::Red);
    press(&mut a, "j"); // the selected card is drawn plain
    assert_eq!(
        fg_of(&mut a, 120, 20, "!"),
        Color::Red,
        "the high priority mark"
    );
    code(&mut a, KeyCode::Enter);
    assert_eq!(fg_of(&mut a, 120, 20, "Description"), Color::Cyan);
}

// TUI-008
#[test]
fn no_color_removes_colour_and_keeps_reverse_video() {
    use ratatui::style::{Color, Modifier};
    let dir = repo(true);
    let mut a = app(dir.path());
    a.color = false;
    let (w, h) = (120, 20);
    a.set_size(w, h);
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| view::draw(&a, f)).unwrap();
    let b = term.backend().buffer();
    let cells: Vec<_> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|p| &b[p])
        .collect();
    assert!(
        cells
            .iter()
            .all(|c| c.fg == Color::Reset && c.bg == Color::Reset)
    );
    assert!(
        cells
            .iter()
            .any(|c| c.modifier.contains(Modifier::REVERSED)),
        "the selected card"
    );
}

/// TASK-2 blocked by TASK-1 (Done), relating to TASK-3 and a reference that
/// names nothing; TASK-3 and the others have no relations of their own.
fn related() -> tempfile::TempDir {
    let dir = repo(true);
    let r = dir.path();
    let t1 = file(r, "task-1").replace("status: To Do", "status: Done");
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    let t2 = file(r, "task-2").replace(
        "labels: []",
        "labels: []\ndependencies:\n  - TASK-1\nrelations:\n  - relates TASK-3\n  - relates TASK-99",
    );
    write(r, "backlog/tasks/task-2 - Two.md", &t2);
    dir
}

/// The ticket view of the first card of To Do, switched to relationships.
fn picture(a: &mut App, w: u16) -> Vec<String> {
    code(a, KeyCode::Enter);
    press(a, "r");
    screen(a, w, 24).lines().map(String::from).collect()
}

// TUI-009
#[test]
fn relationships_are_drawn_around_the_ticket() {
    use ratatui::style::Color;
    let dir = related();
    let mut a = app(dir.path());
    let rows = picture(&mut a, 120);
    let row = rows
        .iter()
        .find(|r| r.contains("blocks"))
        .expect("a blocks arrow");
    let at = |s: &str| row.find(s).unwrap_or_else(|| panic!("{s} in {row}"));
    assert!(
        at("TASK-1") < at("blocks") && at("blocks") < at("┃") && at("┃") < at("relates"),
        "{row}"
    );
    assert!(row.contains("TASK-3") && row.contains("[Done]"), "{row}");
    assert!(rows.iter().any(|r| r.contains("relationships")));
    assert!(rows.iter().any(|r| r.contains("TASK-99 (not found)")));
    assert_eq!(fg_of(&mut a, 120, 24, "TASK-1"), Color::Green, "done");
    assert_eq!(fg_of(&mut a, 120, 24, "TASK-99"), Color::Red, "not found");
    press(&mut a, "r");
    assert!(
        screen(&mut a, 120, 24).contains("Status:"),
        "r again shows the ticket"
    );
}

// TUI-009
#[test]
fn a_narrow_terminal_lists_the_relations() {
    let dir = related();
    let mut a = app(dir.path());
    let rows = picture(&mut a, 60).join("\n");
    assert!(
        rows.contains("← blocks  TASK-1") && rows.contains("→ relates  TASK-3"),
        "{rows}"
    );
    assert!(!rows.contains("┏"), "no box");
}

// TUI-009
#[test]
fn only_25_related_items_are_drawn() {
    let dir = repo(true);
    let r = dir.path();
    let rel: String = (10..40)
        .map(|n| format!("  - relates TASK-{n}\n"))
        .collect();
    let t1 = file(r, "task-1").replace("labels:", &format!("relations:\n{rel}labels:"));
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    let mut a = app(dir.path());
    let rows = picture(&mut a, 120).join("\n");
    assert!(
        rows.contains("TASK-10") && !rows.contains("TASK-35"),
        "{rows}"
    );
    code(&mut a, KeyCode::PageDown);
    code(&mut a, KeyCode::PageDown);
    assert!(screen(&mut a, 120, 24).contains("5 more not drawn"));
}

// TUI-009
#[test]
fn a_ticket_without_relations_says_so() {
    let dir = repo(true);
    let mut a = app(dir.path());
    assert!(
        picture(&mut a, 100)
            .join("\n")
            .contains("This item has no relations.")
    );
}

fn key_with(a: &mut App, c: KeyCode, m: KeyModifiers) {
    a.key(KeyEvent::new(c, m));
}

/// The foreground of every place `text` stands on the drawn screen.
fn fgs_of(app: &mut App, w: u16, h: u16, text: &str) -> Vec<ratatui::style::Color> {
    app.set_size(w, h);
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| view::draw(app, f)).unwrap();
    let b = term.backend().buffer();
    let mut out = Vec::new();
    for y in 0..h {
        let row: String = (0..w).map(|x| b[(x, y)].symbol()).collect();
        for (at, _) in row.match_indices(text) {
            out.push(b[(row[..at].chars().count() as u16, y)].fg);
        }
    }
    out
}

fn options(a: &App) -> Vec<String> {
    match &a.modal {
        Some(Modal::Choice(c)) => c.options.clone(),
        _ => panic!("no list is open"),
    }
}

// TUI-005
#[test]
fn characters_typed_with_altgr_reach_the_prompt() {
    let dir = repo(true);
    let mut a = app(dir.path());
    press(&mut a, "/");
    // Windows reports AltGr, which types @ or { on many layouts, as Ctrl+Alt.
    key_with(
        &mut a,
        KeyCode::Char('@'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    );
    key_with(&mut a, KeyCode::Char('x'), KeyModifiers::ALT);
    key_with(&mut a, KeyCode::Char('y'), KeyModifiers::CONTROL);
    key_with(&mut a, KeyCode::Char('z'), KeyModifiers::SHIFT);
    assert_eq!(a.words, "@z", "Ctrl or Alt alone are not text");
}

// TUI-005
#[test]
fn the_status_list_offers_configured_statuses_only() {
    let dir = repo(true);
    write(
        dir.path(),
        "backlog/tasks/task-4 - Four.md",
        &ticket("TASK-4", "Blocked", None, "", "x"),
    );
    let mut a = app(dir.path());
    press(&mut a, "s");
    assert_eq!(options(&a), ["To Do", "In Progress", "Done"]);
}

// TUI-006
#[test]
fn filter_values_cover_every_ticket_of_the_system() {
    let dir = repo(true);
    let t3 = file(dir.path(), "task-3").replacen("labels: []", "labels:\n  - other", 1);
    write(dir.path(), "backlog/tasks/task-3 - Three.md", &t3);
    let mut a = app(dir.path());
    press(&mut a, "f");
    code(&mut a, KeyCode::Enter);
    code(&mut a, KeyCode::Down);
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 0), ["TASK-1"], "label:fix is set");
    press(&mut a, "f");
    code(&mut a, KeyCode::Enter);
    assert_eq!(
        options(&a),
        ["Any", "fix", "other"],
        "not only the labels still shown"
    );
}

// TUI-004
#[test]
fn the_ticket_view_indents_nested_lists() {
    let dir = repo(true);
    let t = file(dir.path(), "task-1")
        .replace("Lock accounts", "Lock accounts\n  - indented\n    - deeper");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t);
    let mut a = app(dir.path());
    code(&mut a, KeyCode::Enter);
    let s = screen(&mut a, 80, 40);
    assert!(
        s.contains("│• indented") && s.contains("│  • deeper"),
        "{s}"
    );
}

// TUI-004
#[test]
fn the_ticket_view_shows_blockers_people_and_every_section() {
    let dir = repo(true);
    let mut t = file(dir.path(), "task-1").replacen(
        "labels:",
        "dependencies:\n  - TASK-3\nassignee:\n  - bob\nmilestone: v1\nlabels:",
        1,
    );
    t += "\n## Definition of Done\n<!-- DOD:BEGIN -->\n- [x] #1 Tests pass\n<!-- DOD:END -->\n\n## Implementation Notes\n\n<!-- SECTION:NOTES:BEGIN -->\nA note\n<!-- SECTION:NOTES:END -->\n\n## Final Summary\n\n<!-- SECTION:FINAL_SUMMARY:BEGIN -->\nAll done\n<!-- SECTION:FINAL_SUMMARY:END -->\n";
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t);
    let mut a = app(dir.path());
    code(&mut a, KeyCode::Enter);
    let s = screen(&mut a, 80, 60);
    for want in [
        "Blocked by: TASK-3",
        "Assignees:  bob",
        "Milestone:  v1",
        "Definition of done",
        "[x] #1 Tests pass",
        "Implementation notes",
        "A note",
        "Final summary",
        "All done",
    ] {
        assert!(s.contains(want), "{want}\n{s}");
    }
}

// TUI-004
#[test]
fn a_description_line_that_reads_like_a_heading_is_not_styled_as_one() {
    use ratatui::style::Color;
    let dir = repo(true);
    let t = file(dir.path(), "task-1").replace("Lock accounts", "Description\n[x] not a check");
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t);
    let mut a = app(dir.path());
    code(&mut a, KeyCode::Enter);
    let fgs = fgs_of(&mut a, 80, 40, "Description");
    assert_eq!(
        fgs,
        [Color::Cyan, Color::Reset],
        "the heading, then the description's own line"
    );
    assert_eq!(fgs_of(&mut a, 80, 40, "[x] not a check"), [Color::Reset]);
}

// TUI-005
#[test]
fn edits_work_from_the_ticket_view() {
    let dir = repo(true);
    let mut a = app(dir.path());
    code(&mut a, KeyCode::Enter);
    press(&mut a, "t");
    for _ in 0..8 {
        code(&mut a, KeyCode::Backspace);
    }
    press(&mut a, "From view");
    code(&mut a, KeyCode::Enter);
    assert!(file(dir.path(), "task-1").contains("title: From view"));
    let Effect::Edit(req) = press_e(&mut a) else {
        panic!("no editor")
    };
    assert_eq!(req.id, "TASK-1");
    assert!(!a.finish_edit(req, "From the view\n", &dir.path().join("e.md")));
    assert!(file(dir.path(), "task-1").contains("From the view\n<!-- SECTION:DESCRIPTION:END -->"));
}

// TUI-003
#[test]
fn a_ticket_can_be_reordered_in_a_column_of_an_unlisted_status() {
    let dir = repo(true);
    write(
        dir.path(),
        "backlog/tasks/task-4 - Four.md",
        &ticket("TASK-4", "Blocked", None, "", "x"),
    );
    write(
        dir.path(),
        "backlog/tasks/task-5 - Five.md",
        &ticket("TASK-5", "Blocked", None, "", "x"),
    );
    let mut a = app(dir.path());
    press(&mut a, "lll");
    assert_eq!(ids(&a, 3), ["TASK-4", "TASK-5"]);
    let before = files(dir.path());
    press(&mut a, "J");
    assert!(
        a.message.as_ref().is_none_or(|m| !m.error),
        "{:?}",
        a.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(ids(&a, 3), ["TASK-5", "TASK-4"]);
    assert_eq!(
        changed(&before, &files(dir.path())),
        ["task-4 - Four.md", "task-5 - Five.md"],
        "the moved ticket and the unordered one above it"
    );
}

// TUI-008
#[test]
fn checked_items_messages_and_complete_progress_are_coloured() {
    use ratatui::style::Color;
    let dir = repo(true);
    let t2 = file(dir.path(), "task-2").replace("- [ ] #1 Works", "- [x] #1 Works");
    write(dir.path(), "backlog/tasks/task-2 - Two.md", &t2);
    let mut a = app(dir.path());
    assert_eq!(
        fgs_of(&mut a, 120, 20, "1/1"),
        [Color::Green],
        "TASK-2's progress, complete"
    );
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    let s = fgs_of(&mut a, 80, 40, "[x] #1 Works");
    assert_eq!(s, [Color::Green], "a checked item");
    press(&mut a, "t");
    for _ in 0..8 {
        code(&mut a, KeyCode::Backspace);
    }
    code(&mut a, KeyCode::Enter);
    assert_eq!(
        fgs_of(&mut a, 80, 40, "title is empty"),
        [Color::Red],
        "an error"
    );
    press(&mut a, "tx");
    code(&mut a, KeyCode::Enter);
    assert_eq!(
        fgs_of(&mut a, 80, 40, "TASK-2: saved"),
        [Color::Green],
        "a confirmation"
    );
}

// TUI-009
#[test]
fn a_done_ticket_has_a_green_box() {
    use ratatui::style::Color;
    let dir = related();
    let mut a = app(dir.path());
    press(&mut a, "ll"); // the Done column holds TASK-1
    code(&mut a, KeyCode::Enter);
    press(&mut a, "r");
    assert_eq!(fgs_of(&mut a, 120, 24, "┏")[0], Color::Green);
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The repository of `repo(true)` under git with one commit, and
/// `config` appended to backlog/config.yml.
fn git_repo(config: &str) -> tempfile::TempDir {
    let dir = repo(true);
    let r = dir.path();
    let cfg = fs::read_to_string(r.join("backlog/config.yml")).unwrap();
    write(r, "backlog/config.yml", &format!("{cfg}{config}"));
    write(r, ".gitignore", ".devkit/\n");
    git(r, &["init", "-q"]);
    for (k, v) in [
        ("user.email", "t@example.com"),
        ("user.name", "T"),
        ("commit.gpgsign", "false"),
    ] {
        git(r, &["config", k, v]);
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "init"]);
    dir
}

fn commits(root: &Path) -> usize {
    git(root, &["rev-list", "--count", "HEAD"]).parse().unwrap()
}

/// A pre-commit hook that refuses every commit.
fn failing_hook(root: &Path) {
    let hook = root.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn last_message(root: &Path) -> String {
    git(root, &["log", "-1", "--format=%B"])
}

// TUI-010
#[test]
fn writes_are_committed_when_auto_commit_is_on() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    write(r, "other.txt", "staged by someone else");
    git(r, &["add", "other.txt"]);
    let mut a = app(r);

    press(&mut a, "L");
    assert_eq!(commits(r), 2);
    let m = last_message(r);
    assert!(
        m.starts_with("chore(backlog): update TASK-1") && m.contains("Task: TASK-1"),
        "{m}"
    );
    assert_eq!(
        git(r, &["show", "--name-only", "--format=", "HEAD"]),
        "backlog/tasks/task-1 - One.md"
    );
    assert_eq!(
        git(r, &["diff", "--cached", "--name-only"]),
        "other.txt",
        "only the ticket is committed"
    );
    assert!(a.message.as_ref().unwrap().text.ends_with("(committed)"));

    press(&mut a, "t");
    for _ in 0..8 {
        code(&mut a, KeyCode::Backspace);
    }
    press(&mut a, "New");
    code(&mut a, KeyCode::Enter);
    assert_eq!(commits(r), 3);
    assert!(last_message(r).starts_with("chore(backlog): update TASK-1"));

    press(&mut a, "nBrand");
    code(&mut a, KeyCode::Enter);
    assert_eq!(commits(r), 4);
    assert!(last_message(r).starts_with("chore(backlog): create TASK-4"));
    assert_eq!(
        git(r, &["show", "--name-only", "--format=", "HEAD"]),
        "backlog/tasks/task-4 - Brand.md"
    );

    let Effect::Edit(req) = press_e(&mut a) else {
        panic!("no editor")
    };
    assert!(!a.finish_edit(req, "Rewritten\n", &r.join("e.md")));
    assert_eq!(commits(r), 5);
    assert!(last_message(r).starts_with("chore(backlog): update TASK-4"));
    assert_eq!(git(r, &["diff", "--cached", "--name-only"]), "other.txt");
}

// TUI-010
#[test]
fn nothing_is_committed_when_auto_commit_is_off() {
    let dir = git_repo("");
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "L");
    assert_eq!(commits(r), 1);
    assert!(file(r, "task-1").contains("status: In Progress"));
    assert_eq!(a.message.as_ref().unwrap().text, "TASK-1: In Progress");
}

// TUI-010
#[test]
fn a_refused_commit_leaves_the_files_written_and_says_so() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    failing_hook(r);
    let mut a = app(r);
    press(&mut a, "L");
    assert_eq!(commits(r), 1, "git refused");
    assert!(
        file(r, "task-1").contains("status: In Progress"),
        "the file is written"
    );
    let m = a.message.as_ref().unwrap();
    assert!(
        m.error && m.text.contains("written but not committed"),
        "{}",
        m.text
    );
    assert_eq!(
        ids(&a, 1),
        ["TASK-1", "TASK-3"],
        "the board shows the written state"
    );
}

// TUI-010
#[test]
fn bypass_git_hooks_skips_the_hook() {
    let dir = git_repo("auto_commit: true\nbypass_git_hooks: true\n");
    let r = dir.path();
    failing_hook(r);
    let mut a = app(r);
    press(&mut a, "L");
    assert_eq!(commits(r), 2);
}

/// The ticket view of TASK-1 with `desc` as its description.
fn reading(desc: &str) -> (tempfile::TempDir, App) {
    let dir = repo(true);
    let t = file(dir.path(), "task-1").replace("Lock accounts", desc);
    write(dir.path(), "backlog/tasks/task-1 - One.md", &t);
    let mut a = app(dir.path());
    code(&mut a, KeyCode::Enter);
    (dir, a)
}

/// The rows of the description at `width` columns, trailing spaces cut.
fn rendered(desc: &str, width: usize) -> Vec<String> {
    devkit_tui::markdown::render(desc, width, true)
        .iter()
        .map(|row| {
            let line: String = row.iter().map(|(s, _)| s.as_str()).collect();
            line.trim_end().to_string()
        })
        .collect()
}

// TUI-004
#[test]
fn markdown_is_rendered_in_the_ticket_view() {
    let (_dir, mut a) = reading(
        "# Head\n\nSome **bold**, *slanted* and ~~gone~~ `code`.\n\n| a | b |\n|---|---|\n| 1 | 2 |",
    );
    let s = screen(&mut a, 80, 40);
    for want in [
        "│Head ",
        "Some bold, slanted and gone code.",
        "a │ b",
        "──┼──",
        "1 │ 2",
    ] {
        assert!(s.contains(want), "{want}\n{s}");
    }
    assert!(!s.contains("**") && !s.contains("# Head") && !s.contains('`'));
    a.color = false;
    assert!(screen(&mut a, 80, 40).contains("`code`"));
}

// TUI-004
#[test]
fn lists_quotes_code_links_and_breaks() {
    assert_eq!(
        rendered(
            "one\ntwo\n\n3. three four five\n4. [x] six\n\n> quoted words here\n\n```\n\tlet a;\n```\n\n---",
            12
        ),
        [
            "one",
            "two",
            "",
            "3. three",
            "   four five",
            "4. [x] six",
            "",
            "│ quoted",
            "│ words here",
            "",
            "      let a;",
            "",
            "────────────",
        ]
    );
    assert_eq!(
        rendered(
            "[site](https://e.com/x) <https://e.com> ![pic](a.png) <a@b.c>",
            80
        ),
        ["site (https://e.com/x) https://e.com pic (a.png) a@b.c"]
    );
    assert_eq!(
        rendered("- a\n  - > b\n- ```\n  c\n  ```", 40),
        ["• a", "  • │ b", "•   c"]
    );
}

// TUI-004
#[test]
fn html_is_text_and_comments_are_hidden() {
    assert_eq!(
        rendered(
            "run task edit <id> <!-- no -->\n\n<!-- gone -->\n\n<details>\nx",
            40
        ),
        ["run task edit <id>", "", "  <details>", "  x"]
    );
}

// TUI-004
#[test]
fn a_wide_table_wraps_in_its_cells_and_keeps_its_text() {
    let table = "| Name | What it does |\n|---|---:|\n| 你好 | alpha beta gamma delta |";
    assert_eq!(
        rendered(table, 80),
        [
            "Name │           What it does",
            "─────┼───────────────────────",
            "你好 │ alpha beta gamma delta",
        ]
    );
    assert_eq!(
        rendered(table, 20),
        [
            "Name │  What it does",
            "─────┼──────────────",
            "你好 │    alpha beta",
            "     │   gamma delta",
        ]
    );
    // Too many columns for the width: the source, with nothing cut.
    let many = "> | aaaaaa | bbbbbb | cccccc |\n> |---|---|---|\n> | 1 | 2 | 3 |";
    let shown = rendered(many, 16).join(" ");
    for want in ["aaaaaa", "bbbbbb", "cccccc", "1", "2", "3", "|---|---|---|"] {
        assert!(shown.contains(want), "{want}\n{shown}");
    }
}

// TUI-004
#[test]
fn a_resize_lays_the_ticket_out_again_and_scrolls_to_its_end() {
    let rows = "| row | a long cell that has to wrap when narrow |\n".repeat(12);
    let (_dir, mut a) = reading(&format!("| h | i |\n|---|---|\n{rows}"));
    screen(&mut a, 80, 20);
    let wide = a.wrapped().len();
    screen(&mut a, 40, 20);
    assert!(a.wrapped().len() > wide);
    press(&mut a, "G");
    let s = screen(&mut a, 40, 20);
    assert!(s.contains("[ ] #1 Works"), "{s}");
}

// TUI-004
#[test]
fn headings_in_lists_control_characters_and_comments_in_quotes() {
    assert_eq!(rendered("- a\n  # h", 40), ["• a", "  h"]);
    assert_eq!(
        rendered("a\tb <span\nclass=y> z", 40),
        ["a b <span class=y> z"]
    );
    assert_eq!(
        rendered("> a\n>\n> <!-- c -->\n>\n> b", 40),
        ["│ a", "│", "│ b"]
    );
}

// TUI-004
#[test]
fn a_section_that_renders_to_nothing() {
    let (_dir, mut a) = reading("<!-- only a comment -->");
    assert!(!screen(&mut a, 80, 40).contains("Description"));
    let (_dir, mut a) = reading("[WIP]: refactoring");
    assert!(screen(&mut a, 80, 40).contains("[WIP]: refactoring"));
}

// TUI-012, TUI-010: the file moves unchanged, with the commits the CLI makes.
#[test]
fn a_ticket_is_archived_and_brought_back() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    let before = file(r, "task-1");
    let mut a = app(r);
    press(&mut a, "v");
    let none = "no completed or archived tickets";
    assert_eq!(a.message.as_ref().unwrap().text, none);
    press(&mut a, "vA");
    assert_eq!(ids(&a, 0), ["TASK-2"]);
    assert!(
        a.message
            .as_ref()
            .unwrap()
            .text
            .contains("v on the board shows it")
    );
    let archived = r.join("backlog/archive/tasks/task-1 - One.md");
    assert_eq!(fs::read_to_string(&archived).unwrap(), before);
    assert_eq!(
        last_message(r),
        "chore(backlog): archive TASK-1\n\nTask: TASK-1"
    );

    press(&mut a, "v");
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-2"]);
    let s = screen(&mut a, 90, 20);
    assert!(
        s.contains("+archived") && s.contains("TASK-1 ! archived"),
        "{s}"
    );
    // From the ticket view, which stays open.
    press(&mut a, "g");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "A");
    assert!(!archived.exists());
    assert_eq!(file(r, "task-1"), before);
    assert!(last_message(r).starts_with("chore(backlog): unarchive TASK-1"));
    assert!(screen(&mut a, 90, 20).contains("T TASK-1"));
    assert_eq!(git(r, &["status", "--porcelain"]), "");
}

// TUI-012
#[test]
fn reordering_skips_tickets_kept_elsewhere() {
    let dir = repo(true);
    let r = dir.path();
    let old = "backlog/archive/tasks/task-8 - Old.md";
    let done = "backlog/completed/task-9 - Kept.md";
    write(r, old, &ticket("TASK-8", "To Do", Some(1500), "", "x"));
    write(r, done, &ticket("TASK-9", "Done", None, "", "Lock"));
    let kept = fs::read_to_string(r.join(old)).unwrap();
    let mut a = app(r);
    press(&mut a, "v");
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-8", "TASK-2"]);
    assert_eq!(ids(&a, 2), ["TASK-9"]);
    press(&mut a, "GK");
    let own: Vec<String> = ids(&a, 0).into_iter().filter(|i| i != "TASK-8").collect();
    assert_eq!(own, ["TASK-2", "TASK-1"]);
    assert_eq!(fs::read_to_string(r.join(old)).unwrap(), kept);
    // The only archived card has nothing to move past.
    a.key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE));
    while a.current().map(|n| a.ws.items[n].id.clone()).as_deref() != Some("TASK-8") {
        press(&mut a, "j");
    }
    press(&mut a, "KJ");
    assert_eq!(fs::read_to_string(r.join(old)).unwrap(), kept);
    // Search covers them while they are shown.
    press(&mut a, "/lock");
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 2), ["TASK-9"]);
    press(&mut a, "v");
    assert!(ids(&a, 2).is_empty());
}

// TUI-005, LINK-003: blockers are typed, in this system and others, and keep other relations.
#[test]
fn blockers_are_edited_as_the_cli_writes_them() {
    let dir = repo(true);
    let r = dir.path();
    let t1 = file(r, "task-1").replace(
        "labels:",
        "dependencies: [TASK-3]\nrelations: [relates TASK-2, 'blocked by worker:TASK-4']\nlabels:",
    );
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    let mut a = app(r);
    press(&mut a, "b");
    let Some(Modal::Prompt(p)) = &a.modal else {
        panic!("no prompt")
    };
    assert_eq!(p.text, "TASK-3, worker:TASK-4");
    press(&mut a, ", 2");
    code(&mut a, KeyCode::Enter);
    let ws = devkit_index::open(r).unwrap();
    let edit = TicketEdit {
        dependencies: Some(vec!["TASK-3".into(), "worker:TASK-4".into(), "2".into()]),
        ..TicketEdit::default()
    };
    let want = tickets::edit(&ws, ws.system("app").unwrap(), &t1, &edit).unwrap();
    let got = file(r, "task-1");
    assert_eq!(without_dates(&got), without_dates(&want));
    assert!(
        got.contains("relates TASK-2") && got.contains("blocked by worker:TASK-4"),
        "{got}"
    );
}

// TUI-005, REL-016
#[test]
fn the_release_is_chosen_from_the_planned_ones() {
    let dir = git_repo("");
    let r = dir.path();
    let toml = fs::read_to_string(r.join("devkit.toml")).unwrap();
    write(r, "devkit.toml", &format!("{toml}tag = \"v{{version}}\"\n"));
    for v in ["0.3.0", "0.4.0", "0.5.0"] {
        let plan = format!("---\nversion: {v}\n---\n");
        write(r, &format!("backlog/releases/{v}.md"), &plan);
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "plans"]);
    git(r, &["tag", "v0.3.0"]);
    let mut a = app(r);
    press(&mut a, "R");
    assert_eq!(options(&a), ["0.5.0", "0.4.0", "none"]);
    press(&mut a, "k");
    code(&mut a, KeyCode::Enter);
    assert!(file(r, "task-1").contains("release: 0.4.0"));
    code(&mut a, KeyCode::Enter);
    assert!(screen(&mut a, 80, 24).contains("Release:    0.4.0"));
    press(&mut a, "Rj");
    code(&mut a, KeyCode::Enter);
    assert!(!file(r, "task-1").contains("release:"));

    // A made release the ticket already has is shown, not silently dropped.
    let t1 = file(r, "task-1").replace("labels:", "release: 0.3.0\nlabels:");
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    a.tick();
    press(&mut a, "R");
    assert_eq!(options(&a), ["0.3.0", "0.5.0", "0.4.0", "none"]);
    code(&mut a, KeyCode::Esc);

    // Without a tag pattern there are no plans to choose, but the release can be cleared.
    write(r, "devkit.toml", &toml);
    a.tick();
    press(&mut a, "R");
    assert_eq!(options(&a), ["0.3.0", "none"]);
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    assert!(!file(r, "task-1").contains("release:"));
    press(&mut a, "R");
    assert!(a.modal.is_none() && a.message.as_ref().unwrap().error);
}

// TUI-005
#[test]
fn plan_notes_and_summary_go_through_the_editor() {
    let dir = repo(true);
    let r = dir.path();
    let mut a = app(r);
    for (key, name, marker) in [
        ('P', "plan", "PLAN"),
        ('N', "notes", "NOTES"),
        ('S', "final summary", "FINAL_SUMMARY"),
    ] {
        let Effect::Edit(req) = a.key(KeyEvent::new(KeyCode::Char(key), KeyModifiers::SHIFT))
        else {
            panic!("no editor for {key}")
        };
        assert_eq!(req.text, "");
        assert!(!a.finish_edit(req, &format!("My {name}\n"), &r.join("e.md")));
        let text = file(r, "task-1");
        let want =
            format!("<!-- SECTION:{marker}:BEGIN -->\nMy {name}\n<!-- SECTION:{marker}:END -->");
        assert!(text.contains(&want), "{text}");
        assert!(text.contains("Lock accounts"));
        let said = &a.message.as_ref().unwrap().text;
        assert!(said.contains(&format!("{name} saved")), "{said}");
    }
}

// TUI-005, CLI-011
#[test]
fn acceptance_criteria_are_added_and_removed() {
    let dir = repo(true);
    let r = dir.path();
    let mut a = app(r);
    for text in ["Second", "Third"] {
        press(&mut a, "+");
        press(&mut a, text);
        code(&mut a, KeyCode::Enter);
    }
    assert!(file(r, "task-1").contains("- [ ] #2 Second\n- [ ] #3 Third\n"));
    press(&mut a, "-");
    assert_eq!(
        options(&a),
        ["[ ] AC #1 Works", "[ ] AC #2 Second", "[ ] AC #3 Third"]
    );
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    assert!(file(r, "task-1").contains("- [ ] #1 Works\n- [ ] #2 Third\n<!--"));

    let before = file(r, "task-1");
    press(&mut a, "+ ");
    code(&mut a, KeyCode::Enter);
    assert!(a.message.as_ref().unwrap().text.contains("empty"));
    assert_eq!(file(r, "task-1"), before);
    for _ in 0..2 {
        press(&mut a, "-");
        code(&mut a, KeyCode::Enter);
    }
    press(&mut a, "-");
    assert!(a.modal.is_none());
    assert_eq!(
        a.message.as_ref().unwrap().text,
        "no acceptance criteria or Definition of Done"
    );
}

// TUI-013, TUI-010
#[test]
fn the_tick_list_stays_with_its_ticket_when_the_board_no_longer_shows_it() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    let mut a = app(r);
    for _ in 0..2 {
        press(&mut a, "x");
        code(&mut a, KeyCode::Enter);
        code(&mut a, KeyCode::Esc);
        press(&mut a, "j");
    }
    assert_eq!(commits(r), 3, "each tick is one commit");
    assert!(last_message(r).contains("Task: TASK-2"));
    let two = file(r, "task-2");
    assert!(two.contains("- [x] #1 Works"));

    // Unticked, TASK-1 no longer matches the search; the list is still its own.
    press(&mut a, "k/[x]");
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 0), ["TASK-1", "TASK-2"]);
    press(&mut a, "gx");
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 0), ["TASK-2"]);
    assert_eq!(options(&a), ["[ ] AC #1 Works"]);
    assert!(screen(&mut a, 100, 30).contains("TASK-1 · Tick or untick"));
    code(&mut a, KeyCode::Enter);
    assert!(file(r, "task-1").contains("- [x] #1 Works"));
    assert_eq!(file(r, "task-2"), two);
}

// TUI-013, CLI-015
#[test]
fn checklist_items_are_ticked_from_a_list_that_stays_open() {
    let dir = repo(true);
    let r = dir.path();
    let mut a = app(r);
    code(&mut a, KeyCode::Enter);
    for text in ["Tests pass", "Docs"] {
        press(&mut a, "D");
        press(&mut a, text);
        code(&mut a, KeyCode::Enter);
    }
    press(&mut a, "x");
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    assert_eq!(
        options(&a),
        [
            "[ ] AC #1 Works",
            "[x] DoD #1 Tests pass",
            "[ ] DoD #2 Docs"
        ]
    );
    press(&mut a, "k");
    code(&mut a, KeyCode::Enter);
    let text = file(r, "task-1");
    assert!(text.contains("- [x] #1 Works\n"), "{text}");
    assert!(
        text.contains("- [x] #1 Tests pass\n- [ ] #2 Docs\n"),
        "{text}"
    );
    code(&mut a, KeyCode::Enter);
    assert!(file(r, "task-1").contains("- [ ] #1 Works\n"));

    // Changed on disk since the list was shown: nothing written, the view reloads.
    let theirs = file(r, "task-1").replace("#1 Tests pass", "#1 Reviewed");
    write(r, "backlog/tasks/task-1 - One.md", &theirs);
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    assert_eq!(file(r, "task-1"), theirs);
    assert!(a.modal.is_none());
    let said = &a.message.as_ref().unwrap().text;
    assert!(said.contains("changed on disk"), "{said}");
    assert!(screen(&mut a, 80, 40).contains("[x] #1 Reviewed"));

    press(&mut a, "-");
    assert_eq!(options(&a)[1], "[x] DoD #1 Reviewed");
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    assert!(a.modal.is_none());
    let text = file(r, "task-1");
    assert!(
        text.contains("<!-- DOD:BEGIN -->\n- [ ] #1 Docs\n<!--"),
        "{text}"
    );
    assert!(text.contains("- [ ] #1 Works\n"));
}

/// `repo` with a requirement, an ADR and a design document that hold "lock".
fn documented() -> tempfile::TempDir {
    let dir = repo(true);
    let r = dir.path();
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-006: Lockout\nStatus: approved\n**Five** failures lock.\n\n### AUTH-007: Other\nStatus: approved\n",
    );
    write(
        r,
        "docs/adr/0001-lock.md",
        "# 0001. Lock in core\nStatus: Accepted\n",
    );
    write(r, "docs/design/login.md", "# Login\nIt may lock.\n");
    let t = file(r, "task-2").replace("Lock doors", "Lock doors as AUTH-006 says");
    write(r, "backlog/tasks/task-2 - Two.md", &t);
    dir
}

/// The IDs in the results list, in order.
fn found(a: &App) -> Vec<String> {
    let hits = &a.found.as_ref().unwrap().hits;
    let ids = hits.iter().map(|(n, _)| a.ws.items[*n].id.clone());
    ids.collect()
}

// TUI-014, CLI-009
#[test]
fn every_kind_is_found_and_opened_from_the_board() {
    let dir = documented();
    let mut a = app(dir.path());
    press(&mut a, "Flock");
    code(&mut a, KeyCode::Enter);
    assert_eq!(found(&a), ["AUTH-006", "0001", "TASK-1", "TASK-2", "login"]);
    let s = screen(&mut a, 100, 24);
    assert!(s.contains("lock (5)"), "{s}");
    assert!(s.contains("▶AUTH-006 Lockout (requirement)"), "{s}");
    press(&mut a, "Gj");
    code(&mut a, KeyCode::Enter);
    assert!(screen(&mut a, 100, 24).contains("It may lock."));
    // Editing keys belong to tickets.
    press(&mut a, "tx");
    assert!(a.modal.is_none());
    code(&mut a, KeyCode::Esc);
    assert_eq!(a.found.as_ref().unwrap().at, 4, "back on the same result");
    code(&mut a, KeyCode::Esc);
    assert!(matches!(a.view, View::Board) && a.found.is_none());

    // The item the words name comes first, its ID also written without the dash.
    for words in ["AUTH-006", "auth006"] {
        press(&mut a, "F");
        press(&mut a, words);
        code(&mut a, KeyCode::Enter);
        assert_eq!(found(&a), ["AUTH-006", "TASK-2"], "{words}");
        code(&mut a, KeyCode::Enter);
        let s = screen(&mut a, 100, 24);
        assert!(s.contains("Five failures lock."), "{s}");
        assert!(!s.contains("AUTH-007"), "{s}");
        code(&mut a, KeyCode::Esc);
        // A ticket opens as from the board, and closes to the results.
        press(&mut a, "j");
        code(&mut a, KeyCode::Enter);
        assert!(matches!(&a.view, View::Ticket { id, .. } if id == "TASK-2"));
        code(&mut a, KeyCode::Esc);
        assert!(matches!(a.view, View::Results));
        code(&mut a, KeyCode::Esc);
    }

    press(&mut a, "Fnowhere");
    code(&mut a, KeyCode::Enter);
    assert!(screen(&mut a, 100, 24).contains("nothing found"));
    code(&mut a, KeyCode::Enter);
    assert!(matches!(a.view, View::Results));
}

// TUI-014, TUI-007
#[test]
fn the_chosen_result_stays_chosen_when_the_list_changes() {
    let dir = documented();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "Flock");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "jj");
    code(&mut a, KeyCode::Enter);
    write(
        r,
        "docs/adr/0002-more.md",
        "# 0002. Lock more\nStatus: Accepted\n",
    );
    a.tick();
    code(&mut a, KeyCode::Esc);
    let at = a.found.as_ref().unwrap().at;
    assert_eq!(found(&a)[at], "TASK-1", "{:?}", found(&a));
    assert_eq!(at, 3);

    // A ticket deleted while open says so, also when the board's cards changed.
    code(&mut a, KeyCode::Enter);
    fs::remove_file(r.join("backlog/tasks/task-1 - One.md")).unwrap();
    a.tick();
    assert_eq!(a.message.as_ref().unwrap().text, "TASK-1 is gone");
}

// TUI-014, TUI-007
#[test]
fn an_open_result_follows_the_files() {
    let dir = documented();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "Flogin");
    code(&mut a, KeyCode::Enter);
    code(&mut a, KeyCode::Enter);
    write(r, "docs/design/login.md", "# Login\nIt never locks.\n");
    a.tick();
    assert!(screen(&mut a, 100, 24).contains("It never locks."));
    fs::remove_file(r.join("docs/design/login.md")).unwrap();
    a.tick();
    assert!(matches!(a.view, View::Results));
    assert_eq!(a.message.as_ref().unwrap().text, "login is gone");
    assert!(found(&a).is_empty());
}

/// `git_repo` with a tag pattern, milestones `m-1` (MVP) and `m-2` (Later),
/// and TASK-1 and TASK-3 in the first.
fn planning_repo(config: &str) -> tempfile::TempDir {
    let dir = git_repo(config);
    let r = dir.path();
    let toml = fs::read_to_string(r.join("devkit.toml")).unwrap();
    write(r, "devkit.toml", &format!("{toml}tag = \"v{{version}}\"\n"));
    for (id, title) in [("m-1", "MVP"), ("m-2", "Later")] {
        let text = format!("---\nid: {id}\ntitle: \"{title}\"\n---\n");
        write(r, &format!("backlog/milestones/{id} - {title}.md"), &text);
    }
    for (name, by) in [("task-1 - One.md", "m-1"), ("task-3 - Three.md", "MVP")] {
        let path = format!("backlog/tasks/{name}");
        let text = fs::read_to_string(r.join(&path)).unwrap();
        let text = text.replace("labels:", &format!("milestone: {by}\nlabels:"));
        write(r, &path, &text);
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "milestones"]);
    dir
}

fn heads(a: &App) -> Vec<String> {
    let of = |c: &devkit_tui::app::Column| format!("{} {}", c.key, c.title);
    a.cols.iter().map(of).collect()
}

fn answer(a: &mut App, text: &str) {
    while let Some(Modal::Prompt(p)) = &a.modal {
        if p.text.is_empty() {
            break;
        }
        code(a, KeyCode::Backspace);
    }
    press(a, text);
    code(a, KeyCode::Enter);
}

/// Answers a yes/no question with Yes.
fn yes(a: &mut App) {
    assert_eq!(options(a), ["No", "Yes"]);
    press(a, "j");
    code(a, KeyCode::Enter);
}

// TUI-015
#[test]
fn planning_shows_tickets_by_milestone_and_moves_them() {
    let dir = planning_repo("auto_commit: true\n");
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "2");
    assert_eq!(heads(&a), [" No milestone", "m-1 MVP", "m-2 Later"]);
    // The selected ticket stays selected in the other view.
    assert_eq!(
        (a.col, ids(&a, 1)),
        (1, vec!["TASK-1".into(), "TASK-3".into()])
    );
    let s = screen(&mut a, 100, 20);
    for text in [
        "2 Planning",
        "by milestone",
        "m-1 MVP (2)",
        "0 of 2 done",
        "TASK-3   In Progress",
    ] {
        assert!(s.contains(text), "{text}\n{s}");
    }
    // Words narrow the cards, not the progress.
    press(&mut a, "/lock");
    code(&mut a, KeyCode::Enter);
    assert_eq!(ids(&a, 1), ["TASK-1"]);
    assert!(screen(&mut a, 100, 20).contains("0 of 2 done"));
    a.words.clear();
    press(&mut a, "12");

    // Reordering does nothing, with the arrows either.
    let before = files(r);
    a.key(KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT));
    assert!(a.message.is_none() && files(r) == before);

    // The same content as the core's edit gives.
    let old = file(r, "task-1");
    let sys = &a.ws.config.systems[0];
    let edit = TicketEdit {
        milestone: Some("m-2".into()),
        ..TicketEdit::default()
    };
    let new = tickets::edit(&a.ws, sys, &old, &edit).unwrap();
    press(&mut a, "KJL");
    assert_eq!(without_dates(&file(r, "task-1")), without_dates(&new));
    assert!(last_message(r).starts_with("chore(backlog): update TASK-1\n\nTask: TASK-1"));
    assert_eq!((a.col, ids(&a, 2)), (2, vec!["TASK-1".to_string()]));
    press(&mut a, "HH");
    assert!(!file(r, "task-1").contains("milestone"));

    // An editing key acts on the card, and Enter opens it; a digit leaves it.
    press(&mut a, "s");
    assert_eq!(options(&a), ["To Do", "In Progress", "Done"]);
    code(&mut a, KeyCode::Esc);
    code(&mut a, KeyCode::Enter);
    assert!(matches!(&a.view, View::Ticket { id, .. } if id == "TASK-1"));
    code(&mut a, KeyCode::Esc);
    assert_eq!(heads(&a).len(), 3, "back in planning");
    code(&mut a, KeyCode::Esc);
    assert_eq!(
        heads(&a),
        ["To Do To Do", "In Progress In Progress", "Done Done"]
    );
}

// TUI-015, WEB-011, REL-020
#[test]
fn milestones_are_created_renamed_closed_and_promoted() {
    let dir = planning_repo("auto_commit: true\n");
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "2c");
    answer(&mut a, "Next");
    assert_eq!(heads(&a)[3], "m-3 Next");
    assert!(last_message(r).starts_with("chore(backlog): add milestone m-3"));
    press(&mut a, "ll"); // m-3
    assert_eq!(a.cols[a.col].key, "m-3");
    press(&mut a, "e");
    answer(&mut a, "Soon");
    assert_eq!(heads(&a)[3], "m-3 Soon");
    press(&mut a, "C");
    code(&mut a, KeyCode::Enter); // No comes first
    assert_eq!(heads(&a).len(), 4);
    press(&mut a, "C");
    yes(&mut a);
    assert_eq!(heads(&a).len(), 3);
    assert!(r.join("backlog/archive/milestones/m-3 - next.md").is_file());

    // Refused with core's reason: an unfinished ticket, a rename while a ticket names it.
    press(&mut a, "hC");
    assert_eq!(a.cols[a.col].key, "m-1");
    yes(&mut a);
    let why = a.message.as_ref().unwrap();
    assert!(
        why.error && why.text.contains("TASK-1") && why.text.contains("unfinished tickets name it"),
        "{}",
        why.text
    );
    assert!(r.join("backlog/milestones/m-1 - MVP.md").is_file());
    press(&mut a, "e");
    answer(&mut a, "Other");
    assert!(
        a.message
            .as_ref()
            .unwrap()
            .text
            .contains("cannot be renamed")
    );

    // Promoted: the version is filled in, and the release columns show.
    press(&mut a, "U");
    let Some(Modal::Prompt(p)) = &a.modal else {
        panic!("no prompt");
    };
    assert_eq!(p.text, "0.1.0");
    code(&mut a, KeyCode::Enter);
    assert_eq!(heads(&a), [" No release", "0.1.0 MVP"]);
    assert_eq!(ids(&a, 1), ["TASK-1", "TASK-3"]);
    assert!(file(r, "task-3").contains("release: 0.1.0"));
    assert!(last_message(r).starts_with("chore(backlog): promote milestone m-1 to release 0.1.0"));

    // Nothing to do on the column of tickets in no milestone.
    press(&mut a, "ohhC");
    assert!(a.modal.is_none(), "no question");
}

// TUI-015, REL-015, REL-016, REL-021
#[test]
fn releases_are_planned_and_get_tickets() {
    let dir = planning_repo("");
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "2o");
    assert_eq!(heads(&a), [" No release"]);
    assert!(screen(&mut a, 100, 20).contains("no planned releases: c plans one"));
    press(&mut a, "c");
    answer(&mut a, "1.x");
    assert!(a.modal.is_none() && a.message.as_ref().unwrap().text.contains("not a version"));
    press(&mut a, "c");
    code(&mut a, KeyCode::Enter); // the version filled in
    assert!(
        !r.join("backlog/releases/0.1.0.md").exists(),
        "not before the goal"
    );
    answer(&mut a, "First");
    let plan = fs::read_to_string(r.join("backlog/releases/0.1.0.md")).unwrap();
    assert!(
        plan.contains("version: 0.1.0") && plan.contains("First"),
        "{plan}"
    );
    assert_eq!(heads(&a), [" No release", "0.1.0 First"]);
    press(&mut a, "c");
    answer(&mut a, "0.1.0");
    assert!(a.message.as_ref().unwrap().text.contains("planned already"));
    press(&mut a, "L");
    assert_eq!(ids(&a, 1).len(), 1);
    press(&mut a, "H");
    assert!(ids(&a, 1).is_empty());

    // Without a tag pattern the reason shows, and the milestones.
    let toml = fs::read_to_string(r.join("devkit.toml")).unwrap();
    write(r, "devkit.toml", &toml.replace("tag =", "# tag ="));
    a.tick();
    assert!(!a.by_release);
    press(&mut a, "o");
    let m = a.message.as_ref().unwrap();
    assert!(m.error && m.text.contains("no `tag` pattern"), "{}", m.text);
}

// TUI-015: a title changed elsewhere while the prompt was open is not overwritten.
#[test]
fn a_stale_milestone_title_is_refused() {
    let dir = planning_repo("");
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "2lle");
    let path = "backlog/milestones/m-2 - Later.md";
    write(r, path, "---\nid: m-2\ntitle: \"Theirs\"\n---\n");
    answer(&mut a, "Mine");
    assert!(a.message.as_ref().unwrap().text.contains("changed on disk"));
    assert!(fs::read_to_string(r.join(path)).unwrap().contains("Theirs"));
}

// TUI-002: a narrow top line keeps the digits of the views not shown.
#[test]
fn the_top_line_names_the_views() {
    let dir = repo(true);
    let mut a = app(dir.path());
    let top = |a: &mut App, w| {
        screen(a, w, 20)
            .lines()
            .next()
            .unwrap()
            .trim_end()
            .to_string()
    };
    assert!(top(&mut a, 80).starts_with(" devkit  1 Board  2 Planning  3 Releases"));
    press(&mut a, "/somelongwords");
    code(&mut a, KeyCode::Enter);
    assert!(top(&mut a, 40).starts_with(" devkit  1 Board  2  3"));
}

/// Does what the event loop does after a key: the work that waits for git.
fn settle(a: &mut App) {
    while a.work() {}
}

fn rows(a: &App) -> Vec<String> {
    let r = a.releases.as_ref().expect("the list is read");
    r.rows.iter().map(|r| r.1.clone()).collect()
}

/// The text of the open page.
fn page(a: &mut App) -> String {
    a.set_size(100, 40);
    let row = |r: devkit_tui::markdown::Row| r.into_iter().map(|(s, _)| s).collect::<String>();
    a.wrapped()
        .into_iter()
        .map(row)
        .collect::<Vec<_>>()
        .join("\n")
}

/// `planning_repo` with release 0.1.0 made, 0.2.0 planned with TASK-1 in it
/// and draft notes, TASK-2 done and committed since, and a composite release.
fn released_repo() -> tempfile::TempDir {
    let dir = planning_repo("auto_commit: true\n");
    let r = dir.path();
    git(r, &["tag", "-a", "v0.1.0", "-m", "First notes"]);
    write(
        r,
        "backlog/releases/0.2.0.md",
        "---\nversion: 0.2.0\ntitle: Goal\n---\n\nDraft notes\n",
    );
    write(
        r,
        "releases/2026-q4.toml",
        "app = \"0.1.0\"\nghost = \"1.0\"\n",
    );
    let t1 = file(r, "task-1").replace("labels:", "release: 0.2.0\nlabels:");
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    let t2 = file(r, "task-2").replace("status: To Do", "status: Done");
    write(r, "backlog/tasks/task-2 - Two.md", &t2);
    write(r, "src/a.rs", "a");
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "feat: two\n\nTask: TASK-2"]);
    dir
}

// TUI-016
#[test]
fn releases_are_listed_and_opened() {
    let dir = released_repo();
    let mut a = app(dir.path());
    press(&mut a, "3");
    assert!(
        screen(&mut a, 80, 20).contains("reading…"),
        "before git answered"
    );
    settle(&mut a);
    assert_eq!(
        rows(&a),
        [
            "Unreleased  suggested 0.2.0",
            "0.2.0  (planned)  Goal  0 of 1",
            "0.1.0  v0.1.0",
            "2026-q4  (composite)"
        ]
    );
    let open = |a: &mut App| {
        code(a, KeyCode::Enter);
        settle(a);
        let text = page(a);
        code(a, KeyCode::Esc);
        text
    };
    let text = open(&mut a);
    for part in [
        "app unreleased",
        "From v0.1.0 to HEAD, 1 commits.",
        "Suggested version: 0.2.0",
        "TASK-2",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    press(&mut a, "j");
    let text = open(&mut a);
    for part in [
        "app 0.2.0 (planned)",
        "Draft notes",
        "Not finished",
        "TASK-1 T TASK-1 [To Do]",
        "Not planned",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    press(&mut a, "j");
    let text = open(&mut a);
    assert!(
        text.contains("Saved notes") && text.contains("First notes"),
        "{text}"
    );
    press(&mut a, "j");
    let text = open(&mut a);
    assert!(text.contains("app 0.1.0  tag v0.1.0\nghost 1.0"), "{text}");
    press(&mut a, "M");
    assert!(
        a.modal.is_none() && a.message.is_some(),
        "a composite release is not made here"
    );

    // The list follows the files, on the same release.
    write(dir.path(), "releases/2026-q3.toml", "");
    a.tick();
    settle(&mut a);
    let r = a.releases.as_ref().unwrap();
    assert_eq!(
        (r.rows.len(), r.rows[r.at].1.as_str()),
        (5, "2026-q4  (composite)")
    );
}

// TUI-016, REL-006: composite releases show without a tag pattern, under the reason.
#[test]
fn releases_without_a_tag_pattern() {
    let dir = repo(true);
    write(dir.path(), "releases/q4.toml", "app = \"1.0\"\n");
    let mut a = app(dir.path());
    press(&mut a, "3");
    settle(&mut a);
    assert_eq!(rows(&a), ["q4  (composite)"]);
    assert!(screen(&mut a, 100, 20).contains("no `tag` pattern"));
}

/// Replaces the text of the open prompt, without finishing it.
fn answer_with(a: &mut App, text: &str) {
    while matches!(&a.modal, Some(Modal::Prompt(p)) if !p.text.is_empty()) {
        code(a, KeyCode::Backspace);
    }
    press(a, text);
}

fn editing(e: Effect) -> devkit_tui::app::EditRequest {
    match e {
        Effect::Edit(r) => r,
        _ => panic!("no editor"),
    }
}

// TUI-016, REL-015
#[test]
fn a_plan_is_edited_on_its_page() {
    let dir = released_repo();
    let r = dir.path();
    let plan = |v: &str| fs::read_to_string(r.join(format!("backlog/releases/{v}.md"))).unwrap();
    let mut a = app(r);
    press(&mut a, "2o");
    press(&mut a, "le"); // from planning
    settle(&mut a);
    assert!(page(&mut a).contains("app 0.2.0 (planned)"));
    press(&mut a, "t");
    answer(&mut a, "Better");
    settle(&mut a);
    assert!(plan("0.2.0").contains("title: Better") && page(&mut a).contains("Better"));
    let req = editing(code(&mut a, KeyCode::Char('E')));
    assert_eq!(req.text, "Draft notes");
    assert!(!a.finish_edit(req, "New draft\n", Path::new("tmp")));
    assert!(plan("0.2.0").contains("New draft"));
    press(&mut a, "V");
    answer(&mut a, "0.3.0");
    settle(&mut a);
    assert!(plan("0.3.0").contains("New draft") && file(r, "task-1").contains("release: 0.3.0"));
    assert!(
        page(&mut a).contains("app 0.3.0 (planned)"),
        "the page follows"
    );
    assert!(last_message(r).starts_with("chore(backlog): rename planned release 0.2.0 to 0.3.0"));

    // Changed on disk since the editor opened: refused, the text kept.
    let req = editing(code(&mut a, KeyCode::Char('E')));
    write(
        r,
        "backlog/releases/0.3.0.md",
        "---\nversion: 0.3.0\n---\n\nTheirs\n",
    );
    assert!(a.finish_edit(req, "Mine", Path::new("kept.md")));
    let why = &a.message.as_ref().unwrap().text;
    assert!(
        why.contains("changed on disk") && why.contains("kept.md"),
        "{why}"
    );
    assert!(plan("0.3.0").contains("Theirs"));
}

// TUI-016, REL-011, REL-012, REL-019
#[test]
fn a_release_is_made_after_a_question() {
    let dir = released_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "3");
    settle(&mut a);
    press(&mut a, "j");
    // An empty file stops, before anything is asked.
    let req = editing(code(&mut a, KeyCode::Char('M')));
    assert_eq!(req.text, "Draft notes");
    a.finish_edit(req, "", Path::new("tmp"));
    assert!(a.modal.is_none() && a.message.as_ref().unwrap().text.contains("empty"));

    let req = editing(code(&mut a, KeyCode::Char('M')));
    a.finish_edit(req, "Written here", Path::new("tmp"));
    let s = screen(&mut a, 100, 30);
    for part in [
        "Make release 0.2.0?",
        "as v0.2.0",
        "lose their release: TASK-1",
        "get 0.2.0: TASK-2",
        "Nothing is pushed",
        "▶ No",
    ] {
        assert!(s.contains(part), "{part}\n{s}");
    }
    code(&mut a, KeyCode::Enter); // No
    settle(&mut a);
    assert_eq!(git(r, &["tag", "--list"]), "v0.1.0");

    // The notes come back. A commit made while the question is open stops the release.
    let req = editing(code(&mut a, KeyCode::Char('M')));
    assert_eq!(req.text, "Written here");
    a.finish_edit(req, "Written here", Path::new("tmp"));
    git(r, &["commit", "-q", "--allow-empty", "-m", "chore: other"]);
    yes(&mut a);
    settle(&mut a);
    assert!(a.message.as_ref().unwrap().text.contains("changed since"));
    assert_eq!(git(r, &["tag", "--list"]), "v0.1.0");

    let req = editing(code(&mut a, KeyCode::Char('M')));
    a.finish_edit(req, "Written here", Path::new("tmp"));
    yes(&mut a);
    assert!(screen(&mut a, 100, 30).contains("tagging…"));
    settle(&mut a);
    assert!(git(r, &["tag", "-n9", "--list", "v0.2.0"]).contains("Written here"));
    assert!(!file(r, "task-1").contains("release:"));
    assert!(file(r, "task-2").contains("release: 0.2.0"));
    let text = page(&mut a);
    for part in [
        "git push <remote> v0.2.0",
        "lost their release: TASK-1",
        "app 0.2.0\n",
        "Written here",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    code(&mut a, KeyCode::Esc);
    assert!(
        rows(&a).contains(&"0.2.0  v0.2.0".to_string()),
        "{:?}",
        rows(&a)
    );

    // Unreleased asks for a version, and core's refusal comes before the editor.
    press(&mut a, "ggM");
    answer(&mut a, "0.1.5");
    assert!(a.message.as_ref().unwrap().text.contains("not higher"));
}

// TUI-016, REL-013
#[test]
fn a_new_version_is_asked_for_and_the_generated_notes_are_offered() {
    let dir = released_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "3");
    settle(&mut a);
    press(&mut a, "M");
    let Some(Modal::Prompt(p)) = &a.modal else {
        panic!("no prompt");
    };
    assert_eq!(p.text, "0.2.0", "the suggested version");
    answer_with(&mut a, "0.5.0");
    let req = editing(code(&mut a, KeyCode::Enter));
    assert!(req.text.contains("TASK-2"), "{}", req.text);
}

// TUI-016: only notes a person wrote come back, and a question says when what they were
// written on has changed since.
#[test]
fn unused_release_notes_come_back_only_when_written() {
    let dir = released_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "3");
    settle(&mut a);
    press(&mut a, "j");
    let ask = |a: &mut App, text: &str| {
        let req = editing(code(a, KeyCode::Char('M')));
        let opened = req.text.clone();
        a.finish_edit(
            req,
            if text.is_empty() { &opened } else { text },
            Path::new("tmp"),
        );
        let s = screen(a, 100, 30);
        code(a, KeyCode::Enter); // No
        settle(a);
        (opened, s)
    };
    let redraft = |a: &mut App, text: &str| {
        code(a, KeyCode::Enter);
        settle(a);
        let req = editing(code(a, KeyCode::Char('E')));
        a.finish_edit(req, text, Path::new("tmp"));
        settle(a);
        code(a, KeyCode::Esc);
    };
    ask(&mut a, "");
    redraft(&mut a, "Second draft");
    let (opened, _) = ask(&mut a, "Mine");
    assert_eq!(opened, "Second draft", "unchanged notes are not kept");
    let (opened, s) = ask(&mut a, "");
    assert!(opened == "Mine" && !s.contains("have changed since"), "{s}");
    redraft(&mut a, "Third draft");
    let (opened, s) = ask(&mut a, "");
    assert!(opened == "Mine" && s.contains("have changed since"), "{s}");
}

// TUI-016: notes are kept for each release, and a change made while they were written is told.
#[test]
fn release_notes_are_kept_for_each_release() {
    let dir = released_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "3");
    settle(&mut a);
    press(&mut a, "j");
    let req = editing(code(&mut a, KeyCode::Char('M')));
    a.finish_edit(req, "Mine", Path::new("tmp"));
    code(&mut a, KeyCode::Enter); // No
    press(&mut a, "kM");
    let req = editing(code(&mut a, KeyCode::Enter)); // 0.2.0 is suggested
    assert_eq!(req.text, "Mine", "the same version from either place");
    press(&mut a, "M");
    answer_with(&mut a, "0.9.0");
    let req = editing(code(&mut a, KeyCode::Enter));
    let text = req.text.clone();
    let t3 = file(r, "task-3").replace("status: In Progress", "status: Done");
    write(r, "backlog/tasks/task-3 - Three.md", &t3);
    write(r, "src/b.rs", "b");
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "feat: late\n\nTask: TASK-3"]);
    a.finish_edit(req, &text, Path::new("tmp"));
    let s = screen(&mut a, 100, 30);
    assert!(s.contains("have changed since"), "{text}\n{s}");
    code(&mut a, KeyCode::Enter); // No
    press(&mut a, "j");
    let req = editing(code(&mut a, KeyCode::Char('M')));
    assert_eq!(
        req.text, "Mine",
        "another release's notes do not replace them"
    );
}

// TUI-016: the question goes by the files as they are when it is asked, and scrolls when long.
#[test]
fn a_long_release_question_scrolls() {
    let dir = released_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "3");
    settle(&mut a);
    press(&mut a, "j");
    let req = editing(code(&mut a, KeyCode::Char('M')));
    for n in 10..70 {
        let id = format!("TASK-{n}");
        let text = ticket(&id, "To Do", None, "release: 0.2.0\n", "x");
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &text);
    }
    a.set_size(60, 12);
    a.finish_edit(req, "Notes", Path::new("tmp"));
    let s = screen(&mut a, 60, 12);
    for part in [
        "Nothing is pushed",
        "uncommitted",
        "more lines",
        "No",
        "Yes",
    ] {
        assert!(s.contains(part), "{part}\n{s}");
    }
    let mut seen = s;
    for _ in 0..10 {
        code(&mut a, KeyCode::PageDown);
        seen += &screen(&mut a, 60, 12);
    }
    assert!(
        seen.contains("TASK-69") && seen.contains("get 0.2.0: TASK-2"),
        "{seen}"
    );
    for _ in 0..10 {
        code(&mut a, KeyCode::PageUp);
    }
    assert!(screen(&mut a, 60, 12).contains("Tags"));
    // TUI-019: reading to the end does not change the answer.
    code(&mut a, KeyCode::End);
    let s = screen(&mut a, 60, 12);
    assert!(
        s.contains("PgUp: 0 more lines") && s.contains("▶ No"),
        "{s}"
    );
    code(&mut a, KeyCode::Home);
    assert!(screen(&mut a, 60, 12).contains("Tags"));
}

/// `planning_repo` with TASK-3 in two files, TASK-1 blocked by it, a
/// requirement with a test and one without, and all of it committed.
fn shared_repo() -> tempfile::TempDir {
    let dir = planning_repo("auto_commit: true\n");
    let r = dir.path();
    let toml = fs::read_to_string(r.join("devkit.toml")).unwrap();
    write(
        r,
        "devkit.toml",
        &format!("{toml}tests = [\"tests/*.rs\"]\n"),
    );
    let t1 = file(r, "task-1").replace("labels:", "dependencies: [TASK-3]\nlabels:");
    write(r, "backlog/tasks/task-1 - One.md", &t1);
    write(
        r,
        "backlog/tasks/task-3 - Twin.md",
        &ticket("TASK-3", "To Do", None, "", "The twin"),
    );
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Lock\nStatus: approved\nText.\n\n### AUTH-002: Unlock\nStatus: approved\nMore.\n",
    );
    write(r, "tests/auth.rs", "// AUTH-001\n");
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "shared"]);
    dir
}

fn check_rows(a: &App) -> Vec<String> {
    let list = a.check_list().expect("the list is read");
    let shown = list.rows.iter().filter(|r| a.check_shows(r));
    shown.map(|r| r.text.trim().to_string()).collect()
}

/// Moves the cursor to the row that holds `text`.
fn choose(a: &mut App, text: &str) {
    code(a, KeyCode::Home);
    for _ in 0..100 {
        let list = a.check_list().unwrap();
        if list.rows[list.at].text.contains(text) {
            return;
        }
        code(a, KeyCode::Down);
    }
    panic!("no row holds {text}: {:?}", check_rows(a));
}

// TUI-017, CHECK-001: the findings of check, each opening its item.
#[test]
fn findings_are_listed_and_opened() {
    let dir = shared_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "4");
    assert!(screen(&mut a, 80, 20).contains("reading…"));
    settle(&mut a);
    let ws = devkit_index::open(r).unwrap();
    let found = devkit_core::check::check(&ws, &Default::default());
    let rows = check_rows(&a);
    for f in &found {
        assert!(rows.contains(&f.path), "{} in {rows:?}", f.path);
        let held = |row: &String| row.contains(f.rule) && row.ends_with(&f.message);
        assert!(rows.iter().any(held), "{} in {rows:?}", f.message);
    }
    let s = screen(&mut a, 100, 30);
    assert!(
        s.contains("Findings") && s.contains("1 error, 1 warning"),
        "{s}"
    );

    choose(&mut a, "AUTH-002 has no test");
    code(&mut a, KeyCode::Enter);
    let text = page(&mut a);
    assert!(
        text.contains("AUTH-002") && !text.contains("AUTH-001"),
        "{text}"
    );
    code(&mut a, KeyCode::Esc);
    settle(&mut a);
    let list = a.check_list().unwrap();
    assert!(
        list.rows[list.at].text.contains("AUTH-002"),
        "back on the same row"
    );
    press(&mut a, "e");
    assert!(
        !check_rows(&a)
            .iter()
            .any(|t| t.contains("CHECK-007") || t.contains("auth.md"))
    );
    let list = a.check_list().unwrap();
    assert!(
        list.rows[list.at].text.contains("CHECK-003"),
        "the cursor is on a row shown"
    );
    press(&mut a, "e");

    // The one the finding is about, though another has its ID, also after a reload.
    choose(&mut a, "CHECK-003");
    code(&mut a, KeyCode::Enter);
    assert!(page(&mut a).contains("task-3 - Twin.md"));
    write(r, "notes.txt", "x");
    write(r, "tests/more.rs", "// AUTH-002\n");
    a.tick();
    settle(&mut a);
    assert!(page(&mut a).contains("task-3 - Twin.md"));
    code(&mut a, KeyCode::Esc);
    assert!(
        !check_rows(&a).iter().any(|t| t.contains("AUTH-002")),
        "the list follows"
    );

    // Commits after a revision, and a revision git does not know.
    press(&mut a, "s");
    answer(&mut a, "HEAD~1");
    settle(&mut a);
    choose(&mut a, "has no `Task:`");
    code(&mut a, KeyCode::Enter);
    assert!(page(&mut a).contains("shared"), "{}", page(&mut a));
    code(&mut a, KeyCode::Esc);
    press(&mut a, "s");
    answer_with(&mut a, "nope");
    code(&mut a, KeyCode::Enter);
    settle(&mut a);
    let list = a.check_list().unwrap();
    assert!(list.why.as_ref().unwrap().contains("nope"));
    assert!(check_rows(&a).iter().any(|t| t.contains("CHECK-003")));
}

// TUI-017, TRACE-002
#[test]
fn the_matrix_is_shown() {
    let dir = shared_repo();
    let mut a = app(dir.path());
    press(&mut a, "4");
    settle(&mut a);
    press(&mut a, "o");
    settle(&mut a);
    assert_eq!(
        check_rows(&a),
        [
            "AUTH-001 Lock",
            "tests/auth.rs  verified by",
            "AUTH-002 Unlock  none"
        ]
    );
    let s = screen(&mut a, 100, 20);
    assert!(
        s.contains("1 of 2 requirement items reach no test item."),
        "{s}"
    );
    press(&mut a, "g");
    assert_eq!(check_rows(&a), ["AUTH-002 Unlock  none"]);
    code(&mut a, KeyCode::Enter);
    assert!(page(&mut a).contains("AUTH-002"));
    code(&mut a, KeyCode::Esc);
    press(&mut a, "g");
    // Requirements of a later release are included on request.
    let spec = dir.path().join("docs/specs/auth.md");
    let more = "\n### AUTH-009: Later\nStatus: future\nText.\n";
    fs::write(&spec, fs::read_to_string(&spec).unwrap() + more).unwrap();
    a.tick();
    settle(&mut a);
    assert!(!check_rows(&a).iter().any(|r| r.contains("AUTH-009")));
    press(&mut a, "u");
    settle(&mut a);
    assert!(check_rows(&a).contains(&"AUTH-009 Later  none".to_string()));
    press(&mut a, "u");
    settle(&mut a);
    choose(&mut a, "tests/auth.rs");
    code(&mut a, KeyCode::Enter);
    assert!(page(&mut a).contains("// AUTH-001"));
    code(&mut a, KeyCode::Esc);
    press(&mut a, "f");
    code(&mut a, KeyCode::Up); // adr, milestone, ... : requirement is after milestone
    code(&mut a, KeyCode::Enter);
    settle(&mut a);
    let from = a.check.from.name();
    assert!(from != "requirement" && screen(&mut a, 100, 20).contains(&format!("{from} to test")));
}

// TUI-017, IDS-003, IDS-005: the same bytes and commit as core's renumbering.
#[test]
fn an_item_is_renumbered_after_a_question() {
    let dir = shared_repo();
    let r = dir.path();
    let copy = tempfile::tempdir().unwrap();
    let c = copy.path().join("r");
    let to = c.to_str().unwrap();
    git(r, &["clone", "-q", "-c", "core.autocrlf=false", ".", to]);
    for (k, v) in [("user.email", "t@example.com"), ("user.name", "T")] {
        git(&c, &["config", k, v]);
    }
    let twin = Path::new("backlog/tasks/task-3 - Twin.md");
    let one = Path::new("backlog/tasks/task-1 - One.md");
    let ws = devkit_index::open(&c).unwrap();
    let n = ws.items.iter().position(|i| i.path == twin).unwrap();
    let plan = devkit_core::renumber::plan(&ws, n, &[one.into()]).unwrap();
    devkit_core::renumber::apply(&ws, n, &plan).unwrap();

    let mut a = app(r);
    press(&mut a, "4");
    settle(&mut a);
    choose(&mut a, "CHECK-003");
    let head = git(r, &["rev-parse", "HEAD"]);
    press(&mut a, "I");
    let s = screen(&mut a, 100, 30);
    for part in [
        "Renumber TASK-3",
        "to TASK-4",
        "task-3 - Twin.md -> task-4 - Twin.md",
        "Left unchanged",
        "[ ] backlog/tasks/task-1 - One.md  line",
        "Space tick",
    ] {
        assert!(s.contains(part), "{part}\n{s}");
    }
    code(&mut a, KeyCode::Char(' '));
    let s = screen(&mut a, 100, 30);
    assert!(
        s.contains("[x]") && s.contains("Updated: backlog/tasks/task-1 - One.md"),
        "{s}"
    );
    code(&mut a, KeyCode::Esc);
    assert_eq!(
        git(r, &["rev-parse", "HEAD"]),
        head,
        "nothing is written before Enter"
    );

    // A file that changed meanwhile: nothing is written and the question comes back.
    press(&mut a, "I");
    code(&mut a, KeyCode::Char(' '));
    let was = file(r, "task-1");
    write(r, one.to_str().unwrap(), &format!("{was}\nMore\n"));
    code(&mut a, KeyCode::Enter);
    assert!(r.join(twin).exists() && git(r, &["rev-parse", "HEAD"]) == head);
    let s = screen(&mut a, 100, 30);
    assert!(
        s.contains("nothing was written") && s.contains("[x]"),
        "{s}"
    );
    code(&mut a, KeyCode::Esc);
    write(r, one.to_str().unwrap(), &was);
    a.tick();
    settle(&mut a);

    press(&mut a, "I");
    code(&mut a, KeyCode::Char(' '));
    code(&mut a, KeyCode::Enter);
    assert!(
        a.message
            .as_ref()
            .unwrap()
            .text
            .contains("renumbered TASK-3 to TASK-4 (committed)")
    );
    assert!(matches!(&a.view, View::Ticket { id, .. } if id == "TASK-4"));
    assert_eq!(files(r), files(&c));
    assert_eq!(last_message(r), last_message(&c));
    assert!(last_message(r).contains("Task: TASK-4"));
}

// TUI-017: from the board and an open item; what is left unchanged is listed.
#[test]
fn renumbering_from_the_board_and_a_page() {
    let dir = shared_repo();
    let r = dir.path();
    let mut a = app(r);
    press(&mut a, "jI"); // TASK-2 has its ID alone
    let s = screen(&mut a, 100, 30);
    assert!(
        s.contains("Renumber TASK-2") && !s.contains("Left unchanged"),
        "{s}"
    );
    code(&mut a, KeyCode::Enter);
    assert!(a.modal.is_none() && matches!(&a.view, View::Ticket { id, .. } if id == "TASK-4"));
    code(&mut a, KeyCode::Esc);

    press(&mut a, "4");
    settle(&mut a);
    choose(&mut a, "CHECK-003");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "I");
    code(&mut a, KeyCode::Enter);
    let s = screen(&mut a, 100, 30);
    assert!(s.contains("References to TASK-3 left unchanged"), "{s}");
    assert!(s.contains("task-1 - One.md  line"), "{s}");
    code(&mut a, KeyCode::Enter);
    assert!(a.modal.is_none());
    assert!(file(r, "task-1").contains("dependencies: [TASK-3]"));

    press(&mut a, "4");
    settle(&mut a);
    choose(&mut a, "AUTH-002");
    code(&mut a, KeyCode::Enter);
    press(&mut a, "I");
    code(&mut a, KeyCode::Enter);
    let spec = fs::read_to_string(r.join("docs/specs/auth.md")).unwrap();
    assert!(spec.contains("### AUTH-003: Unlock"), "{spec}");
    assert!(
        page(&mut a).contains("AUTH-003"),
        "the page follows the item"
    );
}

/// Opens the settings with the cursor on the row that holds `text`.
fn setting(a: &mut App, text: &str) {
    press(a, "5g");
    for _ in 0..100 {
        let s = &a.settings;
        if s.rows[s.at].text.contains(text) {
            return;
        }
        press(a, "j");
    }
    let rows: Vec<&String> = a.settings.rows.iter().map(|r| &r.text).collect();
    panic!("no row holds {text}: {rows:?}");
}

fn chosen(a: &App) -> &str {
    a.settings.rows[a.settings.at].text.as_str()
}

/// Replaces the text of the open prompt and finishes it.
fn retype(a: &mut App, text: &str) {
    answer_with(a, text);
    code(a, KeyCode::Enter);
}

fn error(a: &App) -> &str {
    let m = a.message.as_ref().expect("a message");
    assert!(m.error, "{}", m.text);
    &m.text
}

// TUI-018, WEB-009: statuses, labels and milestones.
#[test]
fn a_systems_settings_are_edited() {
    let dir = planning_repo("labels: [\"fix\"] # ours\nauto_commit: true\n");
    let r = dir.path();
    let yml = || fs::read_to_string(r.join("backlog/config.yml")).unwrap();
    let mut a = app(r);
    press(&mut a, "5");
    let s = screen(&mut a, 100, 40);
    for part in [
        "Statuses  backlog/config.yml",
        "▶  To Do  (default)",
        "m-1  MVP",
        "blocks / blocked by",
    ] {
        assert!(s.contains(part), "{part}\n{s}");
    }

    // Add, rename, order and default; the cursor stays on the status.
    press(&mut a, "c");
    answer(&mut a, "Review");
    assert_eq!(chosen(&a), "Review");
    assert!(
        yml().contains(r#"statuses: ["To Do", "In Progress", "Done", "Review"]"#),
        "{}",
        yml()
    );
    assert!(last_message(r).starts_with("chore(backlog): update settings"));
    press(&mut a, "K");
    assert!(yml().contains(r#""In Progress", "Review", "Done"]"#) && chosen(&a) == "Review");
    press(&mut a, "d");
    assert!(yml().contains(r#"default_status: "Review""#) && chosen(&a) == "Review  (default)");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "In Review");
    assert!(
        yml().contains(r#"default_status: "In Review""#)
            && yml().contains(r#""In Review", "Done"]"#)
    );
    assert!(
        a.message
            .as_ref()
            .unwrap()
            .text
            .contains("saved (committed)")
    );

    // A refusal says why and keeps the typed text.
    setting(&mut a, "To Do");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "Todo");
    assert!(error(&a).contains("TASK-1"), "{}", error(&a));
    assert!(matches!(&a.modal, Some(Modal::Prompt(p)) if p.text == "Todo"));
    code(&mut a, KeyCode::Esc);
    press(&mut a, "-");
    yes(&mut a);
    assert!(error(&a).contains("is used by") && yml().contains("To Do"));
    setting(&mut a, "In Review");
    press(&mut a, "-");
    code(&mut a, KeyCode::Enter); // No
    assert!(yml().contains("In Review"));
    press(&mut a, "-");
    yes(&mut a);
    assert!(!yml().contains("In Review") && yml().contains(r#"default_status: "To Do""#));

    // Labels.
    press(&mut a, "g]c");
    answer(&mut a, "docs");
    assert!(
        yml().contains(r#"labels: ["fix", "docs"]"#) && chosen(&a) == "docs",
        "{}",
        yml()
    );
    press(&mut a, "-");
    yes(&mut a);
    assert!(yml().contains(r#"labels: ["fix"]"#));
    setting(&mut a, "fix");
    press(&mut a, "-");
    yes(&mut a);
    assert!(error(&a).contains("label `fix` is used by TASK-1"));

    // Milestones.
    setting(&mut a, "m-2");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "Soon");
    assert_eq!(chosen(&a), "m-2  Soon");
    press(&mut a, "-");
    yes(&mut a);
    assert!(!r.join("backlog/milestones/m-2 - Later.md").exists());
    press(&mut a, "c");
    answer(&mut a, "Next");
    assert!(a.settings.rows.iter().any(|r| r.text == "m-3  Next"));
    setting(&mut a, "m-1");
    press(&mut a, "-");
    yes(&mut a);
    assert!(error(&a).contains("archived while unfinished tickets name it"));
    assert_eq!(
        git(r, &["status", "--porcelain"]),
        "",
        "everything is committed"
    );
}

// TUI-018, WEB-009: systems and relation types, with the bytes the core writes elsewhere.
#[test]
fn the_repositorys_settings_are_edited() {
    let dir = planning_repo("auto_commit: true\n");
    let r = dir.path();
    let toml = || fs::read_to_string(r.join("devkit.toml")).unwrap();
    let mut a = app(r);
    setting(&mut a, "tag v{version}");
    code(&mut a, KeyCode::Enter);
    let s = screen(&mut a, 100, 40);
    assert!(
        s.contains("Its name cannot be changed.") && s.contains("Tag pattern: v{version}"),
        "{s}"
    );
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "app-1");
    assert!(error(&a).contains("has no {version}"));
    assert!(matches!(&a.modal, Some(Modal::Prompt(p)) if p.text == "app-1"));
    let was = toml();
    retype(&mut a, "app-{version}");
    assert_eq!(toml(), was.replace("v{version}", "app-{version}"));
    assert!(last_message(r).starts_with("chore(backlog): update devkit.toml"));
    code(&mut a, KeyCode::Enter);
    press(&mut a, "jj");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "tests/*.rs, **/it/*.rs");
    assert!(
        toml().contains(r#"tests = ["tests/*.rs", "**/it/*.rs"]"#),
        "{}",
        toml()
    );

    press(&mut a, "c");
    answer(&mut a, "worker");
    answer(&mut a, "./");
    let why = error(&a).to_string();
    assert!(why.contains("app") && why.contains("worker"), "{why}");
    retype(&mut a, "worker");
    assert!(chosen(&a).starts_with("worker   worker"), "{}", chosen(&a));
    assert_eq!(a.ws.config.systems.len(), 2);

    // A new relation type, its fields and its removal.
    press(&mut a, "]c");
    answer(&mut a, "explains");
    answer(&mut a, "explained by");
    assert!(chosen(&a).starts_with("explains / explained by   any -> any"));
    code(&mut a, KeyCode::Enter);
    press(&mut a, "j");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "adr, design");
    assert!(toml().contains(r#"from = ["adr", "design"]"#), "{}", toml());
    code(&mut a, KeyCode::Enter);
    press(&mut a, "jjj");
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "clarifies");
    assert!(chosen(&a).starts_with("clarifies / explained by"));
    press(&mut a, "-");
    yes(&mut a);
    assert!(!toml().contains("[[relation]]"), "{}", toml());

    // A built-in one keeps its name, cannot be removed, and goes back when it was changed.
    setting(&mut a, "blocks / blocked by");
    press(&mut a, "-");
    assert!(error(&a).contains("built-in") && a.modal.is_none());
    code(&mut a, KeyCode::Enter);
    assert!(!screen(&mut a, 100, 40).contains("Name: "));
    code(&mut a, KeyCode::Enter);
    retype(&mut a, "waits for");
    assert!(chosen(&a).ends_with("built-in, changed"), "{}", chosen(&a));
    press(&mut a, "-");
    yes(&mut a);
    assert!(chosen(&a).starts_with("blocks / blocked by") && !toml().contains("[[relation]]"));
}

// TUI-018, TUI-007
#[test]
fn settings_changed_on_disk_are_not_overwritten() {
    let dir = planning_repo("auto_commit: false\n");
    let r = dir.path();
    let path = r.join("backlog/config.yml");
    let mut a = app(r);
    setting(&mut a, "To Do");
    press(&mut a, "c");
    let theirs = fs::read_to_string(&path).unwrap() + "labels: [\"theirs\"]\n";
    fs::write(&path, &theirs).unwrap();
    a.tick();
    answer(&mut a, "Mine");
    assert!(error(&a).contains("changed"), "{}", error(&a));
    assert!(a.modal.is_none(), "the prompt was about the old file");
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert!(
        a.settings.rows.iter().any(|r| r.text == "theirs"),
        "the list shows it"
    );

    // A file that cannot be read says so.
    fs::write(&path, "statuses: [\n").unwrap();
    a.tick();
    assert!(
        a.settings
            .reasons()
            .next()
            .unwrap()
            .starts_with("backlog/config.yml: ")
    );
    let s = screen(&mut a, 80, 20);
    assert!(
        s.contains("cannot be read") && !s.contains("none: c adds one"),
        "{s}"
    );
    press(&mut a, "5gc");
    assert!(error(&a).contains("config.yml") && a.modal.is_none());
}

// TUI-018: a system that is added or removed is one the other views know.
#[test]
fn systems_come_and_go() {
    let dir = planning_repo("auto_commit: false\n");
    let r = dir.path();
    let mut a = app(r);
    setting(&mut a, "app   .");
    press(&mut a, "c");
    // A name that is refused is asked for again, before the path.
    for bad in ["app", "my app", ""] {
        answer_with(&mut a, bad);
        code(&mut a, KeyCode::Enter);
        error(&a);
        assert!(
            matches!(&a.modal, Some(Modal::Prompt(p)) if p.text == bad),
            "{bad}"
        );
    }
    retype(&mut a, "worker");
    answer(&mut a, "worker");
    code(&mut a, KeyCode::Tab);
    assert_eq!(a.system, "worker");
    let s = screen(&mut a, 100, 40);
    assert!(s.contains("Statuses  worker/backlog/config.yml"), "{s}");
    assert!(s.contains("Milestones  worker/backlog/milestones"), "{s}");

    // The system has no file for its settings until one is changed.
    press(&mut a, "g]c");
    answer(&mut a, "slow");
    let yml = fs::read_to_string(r.join("worker/backlog/config.yml")).unwrap();
    assert_eq!(yml, "labels: [\"slow\"]\n");

    setting(&mut a, "worker   worker");
    press(&mut a, "-");
    yes(&mut a);
    assert_eq!((a.system.as_str(), a.systems.len()), ("app", 1));
    assert!(!a.settings.rows.iter().any(|r| r.text.contains("worker")));
}

// TUI-018, WEB-009: a milestone whose file changed after the question is left alone.
#[test]
fn a_milestone_changed_on_disk_is_not_overwritten() {
    let dir = planning_repo("");
    let r = dir.path();
    let path = r.join("backlog/milestones/m-2 - Later.md");
    let mut a = app(r);
    let change = |to: &str| {
        let was = fs::read_to_string(&path).unwrap();
        let title = was.lines().find(|l| l.starts_with("title:")).unwrap();
        let text = was.replace(title, &format!("title: {to}"));
        fs::write(&path, &text).unwrap();
        text
    };
    setting(&mut a, "m-2");
    // The question is about the file as it is, also when the list is older.
    change("Theirs");
    code(&mut a, KeyCode::Enter);
    assert!(matches!(&a.modal, Some(Modal::Prompt(p)) if p.text == "Theirs"));
    let theirs = change("Again");
    retype(&mut a, "Mine");
    assert!(error(&a).contains("changed") && a.modal.is_none());
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert_eq!(chosen(&a), "m-2  Again");

    press(&mut a, "-");
    let theirs = change("Kept");
    yes(&mut a);
    assert!(error(&a).contains("changed"));
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
}

// TUI-018, WEB-009: without a default among the statuses, the first one is.
#[test]
fn statuses_without_a_default_are_edited() {
    let dir = planning_repo("");
    let r = dir.path();
    let path = r.join("backlog/config.yml");
    fs::write(
        &path,
        "statuses: [\"Open\", \"To Do\", \"Done\"]\ndefault_status: Gone\n",
    )
    .unwrap();
    let mut a = app(r);
    press(&mut a, "5c");
    answer(&mut a, "Late");
    let yml = fs::read_to_string(&path).unwrap();
    assert!(
        yml.contains(r#""Late"]"#) && yml.contains(r#"default_status: "Open""#),
        "{yml}"
    );
}

// TUI-018, WEB-009: a reason longer than the screen is wide is shown to its end.
#[test]
fn a_long_reason_is_shown_whole() {
    let dir = planning_repo("");
    let mut a = app(dir.path());
    setting(&mut a, "m-1");
    press(&mut a, "-");
    yes(&mut a);
    let why = error(&a).to_string();
    let s = screen(&mut a, 60, 20);
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(why.len() > 60 && words(&s).ends_with(&why), "{s}");

    // The web address gives way, and lines stay apart.
    a.web = Some("http://127.0.0.1:7777/".into());
    let s = screen(&mut a, 40, 10);
    assert!(words(&s).ends_with(&why), "{s}");
    a.fail("hook refused:\nerror: second");
    let s = screen(&mut a, 80, 20);
    assert!(
        s.contains(" hook refused: ") && words(&s).ends_with("error: second"),
        "{s}"
    );
}

// TUI-018, TUI-007: what was open for a system that is gone does not go to another.
#[test]
fn a_system_removed_on_disk_closes_what_was_open() {
    let dir = planning_repo("");
    let r = dir.path();
    let one = fs::read_to_string(r.join("devkit.toml")).unwrap();
    let two = format!("{one}\n[[system]]\nname = \"worker\"\npath = \"worker\"\n");
    write(
        r,
        "worker/backlog/tasks/task-1 - W.md",
        &ticket("TASK-1", "To Do", None, "", "Theirs"),
    );
    write(r, "devkit.toml", &two);
    let mut a = App::open(r, Some("worker")).unwrap();
    let files_before = files(r);
    press(&mut a, "n");
    write(r, "devkit.toml", &one);
    a.tick();
    assert!(a.modal.is_none() && error(&a).contains("`worker` is gone"));
    assert_eq!(a.system, "app");

    write(r, "devkit.toml", &two);
    a.tick();
    code(&mut a, KeyCode::Tab);
    code(&mut a, KeyCode::Enter);
    assert!(matches!(a.view, View::Ticket { .. }) && a.system == "worker");
    write(r, "devkit.toml", &one);
    a.tick();
    assert!(matches!(a.view, View::Board) && error(&a).contains("is gone"));
    assert_eq!(files(r).len(), files_before.len());
}

// TUI-017: the cursor stays on its row when another holds the same text.
#[test]
fn the_matrix_keeps_its_row_when_files_change() {
    let dir = shared_repo();
    let r = dir.path();
    write(r, "tests/auth.rs", "// AUTH-001 AUTH-002\n");
    let mut a = app(r);
    press(&mut a, "4");
    settle(&mut a);
    press(&mut a, "o");
    settle(&mut a);
    code(&mut a, KeyCode::End);
    assert_eq!(a.check_list().unwrap().at, 3);
    // A row more above it.
    write(r, "tests/more.rs", "// AUTH-001\n");
    a.tick();
    settle(&mut a);
    let list = a.check_list().unwrap();
    assert_eq!((list.at, list.rows.len()), (4, 5));
}

// TUI-017: what will happen is readable on a narrow screen, however long the names.
#[test]
fn a_renumbering_with_long_names_shows_everything() {
    let dir = shared_repo();
    let r = dir.path();
    let long = "Tell-the-person-who-owns-the-account-that-it-was-locked-by-an-administrator";
    let path = format!("backlog/tasks/task-7 - {long}.md");
    let refers = ticket("TASK-7", "To Do", None, "dependencies: [TASK-3]\n", "Long");
    write(r, &path, &refers);
    let mut a = app(r);
    press(&mut a, "4");
    settle(&mut a);
    choose(&mut a, "CHECK-003");
    press(&mut a, "I");
    let s = screen(&mut a, 60, 30);
    assert!(
        s.contains("Renumber TASK-3 to TASK-8") && s.contains("│T TASK-3"),
        "{s}"
    );
    let row = s.lines().position(|l| l.contains("task-7 -")).unwrap();
    let rest: Vec<&str> = s.lines().skip(row).take(4).collect();
    assert!(rest.join(" ").contains("administrator.md  line 1"), "{s}");

    // The chosen file is gone: the other item with its ID is not offered.
    fs::remove_file(r.join("backlog/tasks/task-3 - Twin.md")).unwrap();
    code(&mut a, KeyCode::Enter);
    assert!(a.modal.is_none() && error(&a).contains("is gone"));
}

// TUI-017: an open ticket whose ID another one gets is shown as text, still its own.
#[test]
fn an_open_ticket_that_comes_to_share_its_id_is_not_edited() {
    let dir = planning_repo("");
    let r = dir.path();
    let mut a = app(r);
    code(&mut a, KeyCode::Enter);
    let View::Ticket { id, .. } = &a.view else {
        panic!("a ticket is open");
    };
    assert_eq!(id, "TASK-1");
    let other = ticket("TASK-1", "To Do", None, "", "Other");
    write(r, "backlog/tasks/task-1 - Aaa.md", &other);
    a.tick();
    assert!(matches!(a.view, View::Item { .. }));
    assert!(!page(&mut a).contains("Aaa.md"), "{}", page(&mut a));
    press(&mut a, "t");
    assert!(a.modal.is_none());
}

// TUI-019: a screen of cards at a time, on the board and in planning, where
// a line above the cards leaves room for one less.
#[test]
fn paging_keys_move_by_a_screen_of_cards() {
    let dir = planning_repo("");
    let r = dir.path();
    for n in 10..30 {
        let text = ticket(&format!("TASK-{n}"), "To Do", None, "", "x");
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &text);
    }
    let mut a = app(r);
    for (tab, height, page) in [("1", 22, 6), ("2", 22, 5)] {
        press(&mut a, tab);
        press(&mut a, "hhh");
        screen(&mut a, 120, height);
        code(&mut a, KeyCode::Home);
        let last = a.cols[a.col].cards.len() - 1;
        assert!(last > 2 * page, "{last}");
        assert_eq!(a.row, 0);
        // The page is what the screen shows: one more card scrolls it.
        let top = a.cols[a.col].cards[0];
        let top = format!("{} ", a.ws.items[top].id);
        for _ in 1..page {
            code(&mut a, KeyCode::Down);
        }
        assert!(screen(&mut a, 120, height).contains(&top));
        code(&mut a, KeyCode::Down);
        assert!(!screen(&mut a, 120, height).contains(&top));

        code(&mut a, KeyCode::PageUp);
        assert_eq!(a.row, 0);
        code(&mut a, KeyCode::PageDown);
        assert_eq!(a.row, page);
        code(&mut a, KeyCode::End);
        assert_eq!(a.row, last);
        code(&mut a, KeyCode::PageDown);
        assert_eq!(a.row, last);
        code(&mut a, KeyCode::PageUp);
        assert_eq!(a.row, last - page);
        code(&mut a, KeyCode::Home);
        code(&mut a, KeyCode::PageUp);
        assert_eq!(a.row, 0);
    }
}

// TUI-019: Home and End in the other views and in a list to choose from.
#[test]
fn home_and_end_reach_the_ends_everywhere() {
    let dir = released_repo();
    let r = dir.path();
    let text = ticket("TASK-1", "To Do", Some(1), "", &"Lock line\n\n".repeat(60));
    write(r, "backlog/tasks/task-1 - One.md", &text);
    let mut a = app(r);
    screen(&mut a, 80, 20);

    code(&mut a, KeyCode::Enter);
    let at = |a: &App| match a.view {
        View::Ticket { scroll, .. } => scroll,
        _ => panic!("a ticket is open"),
    };
    code(&mut a, KeyCode::End);
    assert!(at(&a) > 60);
    code(&mut a, KeyCode::Home);
    assert_eq!(at(&a), 0);

    let chosen = |a: &App| match &a.modal {
        Some(Modal::Choice(c)) => (c.at, c.options.len() - 1),
        _ => panic!("a list is open"),
    };
    press(&mut a, "p");
    for (key, end) in [
        (KeyCode::End, true),
        (KeyCode::Home, false),
        (KeyCode::PageDown, true),
        (KeyCode::PageUp, false),
    ] {
        code(&mut a, key);
        let (at, last) = chosen(&a);
        assert_eq!(at, if end { last } else { 0 }, "{key:?}");
    }
    code(&mut a, KeyCode::Esc);
    code(&mut a, KeyCode::Esc);

    press(&mut a, "FTASK");
    code(&mut a, KeyCode::Enter);
    let found = |a: &App| {
        let f = a.found.as_ref().unwrap();
        (f.at, f.hits.len() - 1)
    };
    code(&mut a, KeyCode::End);
    assert!(found(&a).0 > 0 && found(&a).0 == found(&a).1);
    code(&mut a, KeyCode::Home);
    assert_eq!(found(&a).0, 0);

    press(&mut a, "3");
    settle(&mut a);
    let last = rows(&a).len() - 1;
    code(&mut a, KeyCode::End);
    assert!(last > 0 && a.releases.as_ref().unwrap().at == last);
    code(&mut a, KeyCode::Home);
    assert_eq!(a.releases.as_ref().unwrap().at, 0);

    press(&mut a, "5g");
    let first = a.settings.at;
    press(&mut a, "G");
    let last = a.settings.at;
    assert!(last > first);
    code(&mut a, KeyCode::Home);
    assert_eq!(a.settings.at, first);
    code(&mut a, KeyCode::End);
    assert_eq!(a.settings.at, last);
}

// TUI-019: options that wrap over several lines are all shown while paging.
#[test]
fn paging_a_list_of_long_options_passes_none_unseen() {
    let dir = repo(true);
    let r = dir.path();
    let items: String = (1..=25)
        .map(|n| format!("- [ ] #{n} C{n}x {}\n", "word ".repeat(12 + n % 3 * 12)))
        .collect();
    let text = file(r, "task-1").replace("- [ ] #1 Works\n", &items);
    write(r, "backlog/tasks/task-1 - One.md", &text);
    let mut a = app(r);
    screen(&mut a, 60, 14);
    press(&mut a, "x");
    for key in [KeyCode::PageDown, KeyCode::PageUp] {
        let (mut seen, mut presses) = (screen(&mut a, 60, 14), 0);
        loop {
            let before = match &a.modal {
                Some(Modal::Choice(c)) => c.at,
                _ => panic!("the list is open"),
            };
            code(&mut a, key);
            seen += &screen(&mut a, 60, 14);
            presses += 1;
            if matches!(&a.modal, Some(Modal::Choice(c)) if c.at == before) {
                break;
            }
        }
        assert!((3..15).contains(&presses), "{presses}");
        for n in 1..=25 {
            assert!(seen.contains(&format!("C{n}x")), "{key:?}: {n}");
        }
    }
}

// TUI-019: an option just above the ones shown is not passed, whatever the
// number of lines of the chosen one.
#[test]
fn paging_up_from_a_long_option_shows_the_one_above_the_screen() {
    let dir = repo(true);
    let r = dir.path();
    // #14 takes two lines and #22 three; the other options take one.
    let items: String = (1..=22)
        .map(|n| {
            let words = match n {
                14 => 12,
                22 => 24,
                _ => 0,
            };
            format!("- [ ] #{n} C{n}x {}\n", "word ".repeat(words))
        })
        .collect();
    let text = file(r, "task-1").replace("- [ ] #1 Works\n", &items);
    write(r, "backlog/tasks/task-1 - One.md", &text);
    let mut a = app(r);
    screen(&mut a, 60, 12);
    press(&mut a, "x");
    code(&mut a, KeyCode::End);
    let s = screen(&mut a, 60, 12);
    assert!(s.contains("C15x") && !s.contains("C14x"), "{s}");
    code(&mut a, KeyCode::PageUp);
    let s = screen(&mut a, 60, 12);
    assert!(s.contains("C14x") && !s.contains("C12x"), "{s}");
}

/// Goes through the list shown from its end to its start and checks that it
/// scrolls only when the selection leaves the screen.
fn scrolls_only_at_the_edges(a: &mut App, name: &str) {
    let shown = |a: &mut App| screen(a, 100, 16).replace('▶', " ");
    code(a, KeyCode::Home);
    let start = shown(a);
    code(a, KeyCode::End);
    let end = shown(a);
    assert_ne!(start, end, "{name}: longer than the screen");
    let mut ups = 0;
    while shown(a) == end {
        code(a, KeyCode::Up);
        ups += 1;
        assert!(ups < 50, "{name}: never scrolls up");
    }
    assert!(ups > 2, "{name}: scrolled after {ups}\n{end}");
    let above = shown(a);
    code(a, KeyCode::Down);
    assert_eq!(shown(a), above, "{name}: down from the top");
    for _ in 0..50 {
        code(a, KeyCode::Up);
        shown(a);
    }
    assert_eq!(shown(a), start, "{name}: back at the start");
    code(a, KeyCode::Down);
    assert_eq!(shown(a), start, "{name}: down from the start");
}

// TUI-020
#[test]
fn every_list_scrolls_only_when_the_selection_leaves_the_screen() {
    let dir = released_repo();
    let r = dir.path();
    let mut spec = "---\ncode: AUTH\n---\n# Auth\n".to_string();
    let mut items = String::new();
    for n in 10..30 {
        let text = ticket(&format!("TASK-{n}"), "To Do", None, "", "x");
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &text);
        write(r, &format!("releases/r-{n}.toml"), "app = \"0.1.0\"\n");
        spec += &format!("\n### AUTH-0{n}: Lock\nStatus: approved\nText.\n");
        items += &format!("- [ ] #{} C{n}\n", n - 9);
    }
    write(r, "docs/specs/auth.md", &spec);
    let text = file(r, "task-1").replace("- [ ] #1 Works\n", &items);
    write(r, "backlog/tasks/task-1 - One.md", &text);
    let mut a = app(r);
    scrolls_only_at_the_edges(&mut a, "board");
    press(&mut a, "2hhh");
    scrolls_only_at_the_edges(&mut a, "planning");
    press(&mut a, "3");
    settle(&mut a);
    scrolls_only_at_the_edges(&mut a, "releases");
    press(&mut a, "4");
    settle(&mut a);
    scrolls_only_at_the_edges(&mut a, "findings");
    press(&mut a, "o");
    settle(&mut a);
    scrolls_only_at_the_edges(&mut a, "matrix");
    press(&mut a, "5");
    scrolls_only_at_the_edges(&mut a, "settings");
    press(&mut a, "1FTASK");
    code(&mut a, KeyCode::Enter);
    scrolls_only_at_the_edges(&mut a, "results");
    code(&mut a, KeyCode::Esc);
    let one = ids(&a, a.col).iter().position(|i| i == "TASK-1").unwrap();
    code(&mut a, KeyCode::Home);
    press(&mut a, &"j".repeat(one));
    press(&mut a, "x");
    scrolls_only_at_the_edges(&mut a, "options");
}

// TUI-020: sideways, on the board and in planning, each with three columns
// on a screen that shows two.
#[test]
fn the_board_scrolls_sideways_only_when_the_selection_leaves_the_screen() {
    let dir = planning_repo("");
    let mut a = app(dir.path());
    for (tab, names) in [
        ("1", ["To Do (", "In Progress (", "Done ("]),
        ("2", ["No milestone (", "MVP (", "Later ("]),
    ] {
        press(&mut a, tab);
        press(&mut a, "hhh");
        for (key, shown) in [
            ("", [true, true, false]),
            ("l", [true, true, false]),
            ("l", [false, true, true]),
            ("h", [false, true, true]),
            ("h", [true, true, false]),
        ] {
            press(&mut a, key);
            let s = screen(&mut a, 60, 20);
            assert_eq!(names.map(|n| s.contains(n)), shown, "{tab} {key}\n{s}");
        }
        // A wider terminal is filled.
        press(&mut a, "ll");
        screen(&mut a, 60, 20);
        let s = screen(&mut a, 120, 20);
        assert!(names.iter().all(|n| s.contains(n)), "{s}");
    }
}

// TUI-020: a column stays scrolled as it was while another one is selected.
#[test]
fn a_column_left_and_come_back_to_is_scrolled_as_it_was() {
    let dir = repo(false);
    let r = dir.path();
    for n in 10..20 {
        let text = ticket(&format!("TASK-{n}"), "To Do", None, "", "x");
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &text);
    }
    let mut a = app(r);
    code(&mut a, KeyCode::End);
    screen(&mut a, 120, 16);
    press(&mut a, "kk");
    let before = screen(&mut a, 120, 16);
    press(&mut a, "l");
    let away = screen(&mut a, 120, 16);
    let last = ids(&a, 0).last().unwrap().clone();
    assert!(before.contains(&last) && away.contains(&last), "{away}");
    press(&mut a, "h");
    assert_eq!(screen(&mut a, 120, 16), before);
    // A taller terminal is filled: no room below the last card.
    code(&mut a, KeyCode::End);
    screen(&mut a, 120, 16);
    let first = format!("{} ", ids(&a, 0)[0]);
    assert!(!screen(&mut a, 120, 16).contains(&first));
    assert!(screen(&mut a, 120, 50).contains(&first));
}

// TUI-002, TUI-015: a column is come back to where it was left.
#[test]
fn each_column_keeps_its_own_selected_card() {
    let dir = planning_repo("");
    let r = dir.path();
    let add = |n: u32, status: &str, extra: &str| {
        let text = ticket(&format!("TASK-{n}"), status, None, extra, "x");
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &text);
    };
    for n in 10..20 {
        add(n, "In Progress", "milestone: m-1\n");
        add(n + 20, "Done", "milestone: m-2\nrelease: 9.9.0\n");
    }
    let mut a = app(r);
    screen(&mut a, 120, 16);
    let at = |a: &App| (a.col, ids(a, a.col)[a.row].clone());
    let is = |c: usize, id: &str| (c, id.to_string());

    // The first card goes to the end of a longer column; its neighbour is
    // first when its column is selected again. TASK-3 is left where it is.
    press(&mut a, "l");
    assert_eq!(at(&a), is(1, "TASK-3"), "first card on the first visit");
    add(40, "In Progress", "milestone: m-1\npriority: high\n");
    a.tick();
    press(&mut a, "g");
    assert_eq!(at(&a), is(1, "TASK-40"));
    add(40, "Done", "milestone: m-1\n");
    a.tick();
    assert_eq!(at(&a), is(2, "TASK-40"), "the selection follows");
    assert_eq!(a.row, 10);
    press(&mut a, "h");
    assert_eq!(at(&a), is(1, "TASK-3"));

    // Another column's row does not matter, and each stays scrolled.
    press(&mut a, "G");
    let last = at(&a);
    press(&mut a, "lg");
    assert!(screen(&mut a, 120, 16).contains("TASK-19"));
    // A ticket added above does not change which card is selected.
    add(9, "In Progress", "priority: high\n");
    a.tick();
    press(&mut a, "h");
    assert_eq!(at(&a), last);

    // Planning has places of its own, by milestone and by release.
    press(&mut a, "2hhhlg");
    let first = at(&a);
    press(&mut a, "lGh");
    assert_eq!(at(&a), first);
    press(&mut a, "l");
    assert_eq!(a.row, ids(&a, a.col).len() - 1);
    press(&mut a, "ohhhglGh");
    assert!(a.by_release);
    assert_eq!((a.col, a.row), (0, 0));
    press(&mut a, "l");
    assert_eq!((a.col, a.row), (1, 9));
}

// TUI-002: moving the first card away with the key selects its successor on return.
#[test]
fn moving_the_first_card_away_leaves_its_column_at_the_top() {
    let dir = repo(false);
    let r = dir.path();
    for n in 10..15 {
        let text = ticket(
            &format!("TASK-{n}"),
            "In Progress",
            None,
            "priority: high\n",
            "x",
        );
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &text);
        let text = ticket(&format!("TASK-{}", n + 10), "To Do", None, "", "x");
        write(r, &format!("backlog/tasks/task-{} - X.md", n + 10), &text);
    }
    let text = ticket("TASK-1", "To Do", None, "", "x");
    write(r, "backlog/tasks/task-1 - One.md", &text);
    let mut a = app(r);
    let (moved, next) = (ids(&a, 0)[0].clone(), ids(&a, 0)[1].clone());
    press(&mut a, "L");
    assert_eq!((a.col, &ids(&a, 1)[a.row]), (1, &moved));
    assert!(a.row > 1);
    press(&mut a, "h");
    assert_eq!((a.col, a.row, &ids(&a, 0)[0]), (0, 0, &next));
}

// TUI-002, TUI-015: a selected ticket that has no column in the view opened
// does not lend its row to another column.
#[test]
fn a_ticket_without_a_column_leaves_the_others_places_alone() {
    let dir = planning_repo("");
    let r = dir.path();
    write(
        r,
        "backlog/archive/milestones/m-9 - Old.md",
        "---\nid: m-9\ntitle: \"Old\"\n---\n",
    );
    for n in 10..20 {
        let old = ticket(&format!("TASK-{n}"), "To Do", None, "milestone: m-9\n", "x");
        write(r, &format!("backlog/tasks/task-{n} - X.md"), &old);
        let id = format!("TASK-{}", n + 10);
        let text = ticket(&id, "Done", None, "", "x");
        write(r, &format!("backlog/tasks/task-{} - X.md", n + 10), &text);
    }
    let mut a = app(r);
    press(&mut a, "G");
    assert!(a.row > 5);
    let gone = ids(&a, 0)[a.row].clone();
    press(&mut a, "2");
    assert!((0..a.cols.len()).all(|c| !ids(&a, c).contains(&gone)));
    assert_eq!((a.col, a.row), (0, 0));
}

// TUI-002: a column left on a card finds its place although cards above it
// went first and the card itself later.
#[test]
fn a_place_follows_its_card_while_another_column_is_selected() {
    let dir = repo(false);
    let r = dir.path();
    let path = |n: u32| format!("backlog/tasks/task-{n} - X.md");
    for n in 10..20 {
        let text = ticket(&format!("TASK-{n}"), "To Do", None, "", "x");
        write(r, &path(n), &text);
    }
    let mut a = app(r);
    let at = ids(&a, 0).iter().position(|i| i == "TASK-15").unwrap();
    press(&mut a, &"j".repeat(at));
    press(&mut a, "l");
    for n in 10..13 {
        fs::remove_file(r.join(path(n))).unwrap();
    }
    a.tick();
    fs::remove_file(r.join(path(15))).unwrap();
    a.tick();
    press(&mut a, "h");
    assert_eq!(ids(&a, 0)[a.row], "TASK-16");
}
