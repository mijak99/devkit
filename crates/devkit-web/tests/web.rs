//! The web server over HTTP against a temporary repository.

use serde_json::{Value, json};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn ticket(id: &str, status: &str, ordinal: Option<i64>) -> String {
    let o = ordinal
        .map(|o| format!("ordinal: {o}\n"))
        .unwrap_or_default();
    format!(
        "---\nid: {id}\ntitle: T {id}\nstatus: {status}\nlabels: []\n{o}---\n\n## Acceptance Criteria\n<!-- AC:BEGIN -->\n- [ ] #1 Works\n<!-- AC:END -->\n"
    )
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n",
    );
    write(
        r,
        "backlog/config.yml",
        "task_prefix: \"task\"\ndefault_status: \"To Do\"\nstatuses: [\"To Do\", \"In Progress\", \"Done\"]\ndefinition_of_done: [\"tests pass\"]\n",
    );
    write(
        r,
        "backlog/tasks/task-1 - One.md",
        &ticket("TASK-1", "To Do", Some(1000)),
    );
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        &ticket("TASK-2", "To Do", Some(2000)),
    );
    write(
        r,
        "backlog/tasks/task-3 - Three.md",
        &ticket("TASK-3", "In Progress", None),
    );
    write(
        r,
        "backlog/completed/task-4 - Four.md",
        &ticket("TASK-4", "Done", None),
    );
    dir
}

fn start(root: &Path) -> u16 {
    let server = devkit_web::bind(root, 0, None).unwrap();
    let port = server.port();
    std::thread::spawn(move || server.run());
    port
}

/// One HTTP request; returns the status and the body.
fn call(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&Value>,
    headers: &[(&str, &str)],
) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let body = body.map(|b| b.to_string()).unwrap_or_default();
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    if !headers.iter().any(|(k, _)| *k == "Host") {
        req += &format!("Host: 127.0.0.1:{port}\r\n");
    }
    if !body.is_empty() && !headers.iter().any(|(k, _)| *k == "Content-Type") {
        req += "Content-Type: application/json\r\n";
    }
    for (k, v) in headers {
        req += &format!("{k}: {v}\r\n");
    }
    s.write_all(format!("{req}\r\n{body}").as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let status = out[9..12].parse().unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap_or_default();
    if head.to_lowercase().contains("transfer-encoding: chunked") {
        return (status, dechunk(body));
    }
    (status, body.to_string())
}

/// The body of a chunked response: each chunk is its size in hex, a line
/// break, the bytes and a line break; a size of 0 ends it. A chunk boundary
/// inside a body would otherwise split what a test looks for.
fn dechunk(mut rest: &str) -> String {
    let mut out = String::new();
    while let Some((size, after)) = rest.split_once("\r\n") {
        let n = usize::from_str_radix(size.trim(), 16).unwrap_or(0);
        if n == 0 {
            break;
        }
        out += &after[..n];
        rest = after[n..].strip_prefix("\r\n").unwrap_or("");
    }
    out
}

fn get(port: u16, path: &str) -> Value {
    let (status, body) = call(port, "GET", path, None, &[]);
    assert_eq!(status, 200, "{path}: {body}");
    serde_json::from_str(&body).unwrap()
}

fn column(board: &Value, status: &str) -> Vec<String> {
    board["tickets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["status"] == status)
        .map(|t| t["id"].as_str().unwrap().to_string())
        .collect()
}

// WEB-001: the page and its assets come from the binary.
#[test]
fn serves_the_page() {
    let r = repo();
    let port = start(r.path());
    let (status, html) = call(port, "GET", "/", None, &[]);
    assert_eq!(status, 200);
    assert!(html.contains("<script src=\"/app.js\"></script>"));
    assert_eq!(call(port, "GET", "/app.js", None, &[]).0, 200);
    assert_eq!(call(port, "GET", "/app.css", None, &[]).0, 200);
    assert_eq!(call(port, "GET", "/nope", None, &[]).0, 404);
}

// WEB-002: a move and the board reload after it stay quick on a repository of
// 400 tickets and 300 test files; a generous bound that only a reading of
// every file, or a walk per request, would break.
#[test]
fn a_move_on_a_large_repository_is_quick() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntests = [\"**/*.test.ts\"]\n",
    );
    for n in 1..=400 {
        let status = ["To Do", "In Progress", "Done"][n % 3];
        write(
            r,
            &format!("backlog/tasks/task-{n} - T.md"),
            &ticket(&format!("TASK-{n}"), status, None),
        );
    }
    for n in 0..300 {
        write(r, &format!("src/m{n}/a.test.ts"), "// AUTH-001\n");
    }
    let port = start(r);
    // The board is too large for this helper's reader (chunked); only its status counts.
    let board = |port| call(port, "GET", "/api/board", None, &[]).0;
    assert_eq!(board(port), 200);
    let began = std::time::Instant::now();
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-4/move",
        Some(&json!({"status": "Done"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(board(port), 200);
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(get(port, "/api/tickets/app/TASK-4")["status"], "Done");
}

// WEB-017, WEB-019: in a real browser, so it is ignored by default. Run it with
// `cargo test -p devkit-web -- --ignored`; it needs Node 22 or newer and Chrome
// or Edge (DEVKIT_CHROME names the program when it is not in a usual place).
#[test]
#[ignore = "needs node and a browser"]
fn the_page_in_a_browser() {
    let usual = [
        "C:/Program Files/Google/Chrome/Application/chrome.exe",
        "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ];
    let chrome = std::env::var("DEVKIT_CHROME")
        .ok()
        .or_else(|| {
            usual
                .iter()
                .find(|p| Path::new(p).exists())
                .map(|p| p.to_string())
        })
        .expect("no browser found: set DEVKIT_CHROME");
    let r = repo();
    let d = r.path();
    write(
        d,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n",
    );
    write(d, "backlog/releases/0.2.0.md", "---\nversion: 0.2.0\n---\n");
    git(d, &["init", "-q"]);
    git(d, &["config", "user.email", "t@example.com"]);
    git(d, &["config", "user.name", "T"]);
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "chore: start"]);
    // The page is told of these by its watch: two tickets with one ID, and a reference to it.
    write(
        d,
        "backlog/tasks/task-3 - Twin.md",
        "---\nid: TASK-3\ntitle: Twin\nstatus: Done\n---\n",
    );
    let one = fs::read_to_string(d.join("backlog/tasks/task-1 - One.md")).unwrap();
    let one = one.replace("labels: []", "labels: []\ndependencies: [TASK-3]");
    write(d, "backlog/tasks/task-1 - One.md", &one);
    let port = start(d);
    let out = std::process::Command::new("node")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ui/board.mjs"))
        .args([port.to_string(), chrome])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    println!("{text}");
}

// A busy port moves on to a free one.
#[test]
fn busy_port_moves_on() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = taken.local_addr().unwrap().port();
    let r = repo();
    let server = devkit_web::bind(r.path(), busy, None).unwrap();
    assert_ne!(server.port(), busy);
    assert!(server.url().starts_with("http://127.0.0.1:"));
}

// Only this machine's pages can write.
#[test]
fn foreign_requests_are_refused() {
    let r = repo();
    let port = start(r.path());
    let edit = json!({"status": "Done"});
    let path = "/api/tickets/app/TASK-1/move";
    assert_eq!(
        call(
            port,
            "GET",
            "/api/board",
            None,
            &[("Host", "evil.example:80")]
        )
        .0,
        403
    );
    assert_eq!(
        call(
            port,
            "POST",
            path,
            Some(&edit),
            &[("Content-Type", "text/plain")]
        )
        .0,
        415
    );
    assert_eq!(
        call(
            port,
            "POST",
            path,
            Some(&edit),
            &[("Origin", "http://evil.example")]
        )
        .0,
        403
    );
    let ok = call(
        port,
        "POST",
        path,
        Some(&edit),
        &[("Origin", &format!("http://localhost:{port}"))],
    );
    assert_eq!(ok.0, 200, "{}", ok.1);
}

// WEB-002: columns per status, ordered by ordinal; completed on request.
#[test]
fn board_and_moves() {
    let r = repo();
    let port = start(r.path());
    let b = get(port, "/api/board");
    assert_eq!(b["statuses"], json!(["To Do", "In Progress", "Done"]));
    assert_eq!(column(&b, "To Do"), ["TASK-1", "TASK-2"]);
    assert!(column(&b, "Done").is_empty());
    assert_eq!(
        column(&get(port, "/api/board?completed=1"), "Done"),
        ["TASK-4"]
    );

    // Within a column: order only.
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-2/move",
        Some(&json!({"status": "To Do", "before": "TASK-1"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(
        column(&get(port, "/api/board"), "To Do"),
        ["TASK-2", "TASK-1"]
    );
    let two = fs::read_to_string(r.path().join("backlog/tasks/task-2 - Two.md")).unwrap();
    assert!(
        two.contains(
            "status: To Do
"
        ) && two.contains(
            "ordinal: 500
"
        ),
        "{two}"
    );
    assert!(
        !two.contains("updated_date"),
        "placing alone leaves updated_date: {two}"
    );

    // To another column: the status alone, whatever the drop position; the
    // ordinal goes, so the ticket takes its natural place (by ID here).
    let three_path = r.path().join("backlog/tasks/task-3 - Three.md");
    let three = fs::read_to_string(&three_path).unwrap();
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-1/move",
        Some(&json!({"status": "in progress", "after": "TASK-3"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["written"], 1);
    let b = get(port, "/api/board");
    assert_eq!(column(&b, "In Progress"), ["TASK-1", "TASK-3"]);
    assert_eq!(column(&b, "To Do"), ["TASK-2"]);
    let one = fs::read_to_string(r.path().join("backlog/tasks/task-1 - One.md")).unwrap();
    assert!(
        one.contains(
            "status: In Progress
"
        ) && !one.contains("ordinal:")
            && one.contains("updated_date"),
        "{one}"
    );
    assert_eq!(fs::read_to_string(&three_path).unwrap(), three);

    // Dropped where it already is, at the bottom of a column without
    // ordinals: nothing is written.
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-3/move",
        Some(&json!({"status": "In Progress", "after": "TASK-1"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["written"], 0);
    assert_eq!(fs::read_to_string(&three_path).unwrap(), three);

    // Within a column without ordinals: the moved ticket and the ones above
    // it get ordinals, nothing below.
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-3/move",
        Some(&json!({"status": "In Progress", "before": "TASK-1"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["written"], 1);
    assert_eq!(
        column(&get(port, "/api/board"), "In Progress"),
        ["TASK-3", "TASK-1"]
    );
    assert!(fs::read_to_string(&three_path).unwrap().contains(
        "ordinal: 1000
"
    ));

    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-1/move",
        Some(&json!({"status": "Bogus"})),
        &[],
    );
    assert_eq!(s, 400);
    assert!(body.contains("unknown status `Bogus`"), "{body}");
}

// WEB-019, WEB-005: a checklist edit is the core's, and a stale one is refused.
#[test]
fn checklist_items_are_ticked_added_and_removed() {
    let r = repo();
    let d = r.path();
    let port = start(d);
    let path = "/api/tickets/app/TASK-1";
    let put = |version: &Value, edit: Value| {
        let body = json!({"version": version, "edit": edit});
        let (s, body) = call(port, "PUT", path, Some(&body), &[]);
        (s, serde_json::from_str::<Value>(&body).unwrap())
    };
    let first = get(port, path)["version"].clone();
    let (s, t) = put(&first, json!({"add_dod": ["A", "B"], "check_ac": [1]}));
    assert_eq!(s, 200, "{t}");
    let (s, t) = put(&t["version"], json!({"check_dod": [2]}));
    assert_eq!(s, 200, "{t}");
    let (s, t) = put(&t["version"], json!({"remove_dod": [1], "uncheck_ac": [1]}));
    assert_eq!(s, 200, "{t}");
    let file = d.join("backlog/tasks/task-1 - One.md");
    let text = fs::read_to_string(&file).unwrap();
    let dod = "\n## Definition of Done\n<!-- DOD:BEGIN -->\n- [x] #1 B\n<!-- DOD:END -->\n";
    assert!(
        text.contains("- [ ] #1 Works\n") && text.ends_with(dod),
        "{text}"
    );
    let (s, t) = put(&first, json!({"uncheck_dod": [1]}));
    assert_eq!(s, 409);
    assert_eq!(t["current"]["definition_of_done"][0]["checked"], true);
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

// WEB-003, WEB-005: edit every field; a stale edit is refused with the current version.
#[test]
fn edit_create_and_conflicts() {
    let r = repo();
    let d = r.path();
    let port = start(d);
    let t = get(port, "/api/tickets/app/TASK-1");
    let version = t["version"].as_str().unwrap().to_string();
    let edit = json!({
        "title": "Renamed", "status": "Done", "labels": ["feat"], "assignee": ["@me"], "milestone": "m-1",
        "dependencies": ["2"], "description": "Why.", "plan": "How.", "notes": "Old.", "append_notes": ["New."],
        "final_summary": "Done.", "add_ac": ["More"], "check_ac": [1], "remove_ac": [1]
    });
    let (s, body) = call(
        port,
        "PUT",
        "/api/tickets/app/TASK-1",
        Some(&json!({"version": version, "edit": edit})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    let t: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(t["title"], "Renamed");
    assert_eq!(t["dependencies"], json!(["TASK-2"]));
    assert_eq!(t["notes"], "Old.\n\nNew.");
    // CLI-011: criterion 1 was checked, then removed; the new one is #1.
    assert_eq!(t["acceptance_criteria"].as_array().unwrap().len(), 1);
    assert_eq!(t["acceptance_criteria"][0]["text"], "More");
    assert_eq!(t["acceptance_criteria"][0]["index"], 1);
    assert_ne!(t["version"].as_str().unwrap(), version);

    // Someone else edits the file; the stale save is refused, with the current ticket.
    let stamp = get(port, "/api/changes")["stamp"]
        .as_str()
        .unwrap()
        .to_string();
    let path = d.join("backlog/tasks/task-1 - One.md");
    let changed = fs::read_to_string(&path)
        .unwrap()
        .replace("title: Renamed", "title: Theirs");
    fs::write(&path, &changed).unwrap();
    assert_ne!(
        get(port, &format!("/api/changes?since={stamp}"))["stamp"]
            .as_str()
            .unwrap(),
        stamp
    );
    let (s, body) = call(
        port,
        "PUT",
        "/api/tickets/app/TASK-1",
        Some(&json!({"version": t["version"], "edit": {"title": "Mine"}})),
        &[],
    );
    assert_eq!(s, 409);
    let refused: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(refused["current"]["title"], "Theirs");
    assert_eq!(fs::read_to_string(&path).unwrap(), changed);

    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app",
        Some(&json!({"title": "From the web", "labels": ["fix"]})),
        &[],
    );
    assert_eq!(s, 201, "{body}");
    let created: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(created["id"], "TASK-5");
    assert_eq!(created["definition_of_done"][0]["text"], "tests pass");
    assert!(d.join("backlog/tasks/task-5 - From-the-web.md").is_file());
    assert_eq!(
        call(
            port,
            "POST",
            "/api/tickets/app",
            Some(&json!({"title": " "})),
            &[]
        )
        .0,
        400
    );
}

// CLI-007 through the web API.
#[test]
fn archive_through_the_api() {
    let r = repo();
    let port = start(r.path());
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-2/archive",
        Some(&json!({})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert!(
        r.path()
            .join("backlog/archive/tasks/task-2 - Two.md")
            .is_file()
    );
    assert_eq!(column(&get(port, "/api/board"), "To Do"), ["TASK-1"]);
    assert_eq!(
        column(&get(port, "/api/board?archived=1"), "To Do"),
        ["TASK-1", "TASK-2"]
    );
    assert_eq!(
        call(
            port,
            "POST",
            "/api/tickets/app/TASK-2/unarchive",
            Some(&json!({})),
            &[]
        )
        .0,
        200
    );
    assert!(r.path().join("backlog/tasks/task-2 - Two.md").is_file());
}

/// Two systems with tickets, requirements, an ADR, a design document and a
/// test, related to each other.
fn linked() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\n",
    );
    let t = |id: &str, title: &str, extra: &str, body: &str| {
        format!("---\nid: {id}\ntitle: {title}\n{extra}---\n\n## Description\n\n{body}\n")
    };
    write(
        r,
        "backlog/tasks/task-1 - Lockout.md",
        &t(
            "TASK-1",
            "Lockout screen",
            "status: To Do\npriority: high\nlabels: [ui]\nassignee: ['@ana']\ndependencies: [TASK-2]\nrelations:\n  - changes AUTH-001\n  - relates NOPE-9\n",
            "Show the lockout banner.",
        ),
    );
    write(
        r,
        "backlog/tasks/task-2 - Sessions.md",
        &t(
            "TASK-2",
            "Sessions",
            "status: In Progress\nlabels: [api]\nrelations:\n  - relates TASK-3\n",
            "Expire them.",
        ),
    );
    write(
        r,
        "backlog/tasks/task-3 - Polish.md",
        &t(
            "TASK-3",
            "Polish",
            "status: In Progress\nlabels: [ui]\n",
            "Nothing yet.",
        ),
    );
    write(
        r,
        "worker/backlog/tasks/task-1 - Job.md",
        &t(
            "TASK-1",
            "Worker banner job",
            "status: To Do\nlabels: [ui]\n",
            "Runs.",
        ),
    );
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Lockout\nStatus: approved\nThe system SHALL show a banner.\n\n#### Scenario: locked\n- THEN a banner\n\n### AUTH-002: Sessions\nStatus: approved\nThe system SHALL expire sessions.\n",
    );
    write(
        r,
        "docs/adr/0001-banner.md",
        "# 0001. Banner placement\nStatus: Accepted\nSpecs: AUTH-001\n\nOn top.\n",
    );
    write(
        r,
        "docs/design/login.md",
        "# Login\nSpecs: AUTH-001\n\nThe banner is red.\n",
    );
    write(r, "tests/auth.rs", "// AUTH-001\n");
    dir
}

fn hits(v: &Value) -> Vec<String> {
    v["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| {
            format!(
                "{}:{}:{}",
                h["system"].as_str().unwrap(),
                h["kind"].as_str().unwrap(),
                h["id"].as_str().unwrap()
            )
        })
        .collect()
}

// WEB-006, WEB-007: every searched kind is found; title matches come first,
// then tickets, requirements, ADRs and design documents.
#[test]
fn search_finds_every_kind_in_order() {
    let dir = linked();
    let port = start(dir.path());
    let all = get(port, "/api/search?q=BANNER");
    assert_eq!(
        hits(&all),
        [
            "worker:ticket:TASK-1",
            "app:adr:0001",
            "app:ticket:TASK-1",
            "app:requirement:AUTH-001",
            "app:design:login",
        ]
    );
    assert_eq!(all["total"], 5);
    let ticket = &all["results"][2];
    assert_eq!(ticket["snippet"], "Show the lockout banner.");
    // A requirement's text is its own section only.
    assert_eq!(
        hits(&get(port, "/api/search?q=expire+sessions")),
        ["app:ticket:TASK-2", "app:requirement:AUTH-002"]
    );
    assert_eq!(
        hits(&get(port, "/api/search?q=banner&kind=adr")),
        ["app:adr:0001"]
    );
    assert_eq!(
        hits(&get(port, "/api/search?q=banner&systems=worker")),
        ["worker:ticket:TASK-1"]
    );
    assert_eq!(
        get(port, "/api/search?q=banner&systems=app,worker")["total"],
        5
    );
    assert_eq!(get(port, "/api/search?q=")["total"], 0);
    let (status, _) = call(port, "GET", "/api/search?q=x&systems=nope", None, &[]);
    assert_eq!(status, 404);
}

// WEB-006, WEB-007: filters combine on the board and in search; cards
// carry their system.
#[test]
fn filters_combine() {
    let dir = linked();
    let port = start(dir.path());
    let board = get(port, "/api/board?system=app&label=UI");
    assert_eq!(column(&board, "To Do"), ["TASK-1"]);
    assert_eq!(column(&board, "In Progress"), ["TASK-3"]);
    assert_eq!(board["tickets"][0]["system"], "app");
    let board = get(port, "/api/board?system=app&label=ui&status=in+progress");
    assert_eq!(column(&board, "In Progress"), ["TASK-3"]);
    assert_eq!(column(&board, "To Do"), Vec::<String>::new());
    let board = get(
        port,
        "/api/board?system=app&assignee=@ana&priority=high&label=api",
    );
    assert!(board["tickets"].as_array().unwrap().is_empty());
    // An empty search with a filter lists the matching tickets, and only tickets.
    assert_eq!(
        hits(&get(port, "/api/search?label=ui")),
        [
            "app:ticket:TASK-1",
            "worker:ticket:TASK-1",
            "app:ticket:TASK-3"
        ]
    );
    assert_eq!(
        hits(&get(port, "/api/search?q=banner&label=ui&systems=app")),
        ["app:ticket:TASK-1"]
    );
    let f = get(port, "/api/facets?systems=app");
    assert_eq!(f["status"], json!(["To Do", "In Progress", "Done"]));
    assert_eq!(f["label"], json!(["api", "ui"]));
    assert_eq!(f["assignee"], json!(["@ana"]));
}

// WEB-006: releases are offered from the highest version down, and one narrows
// the board, planning and search, together with the other filters.
#[test]
fn filters_on_release() {
    let dir = repo();
    for (file, id, status, release) in [
        ("task-1 - One.md", "TASK-1", "To Do", "0.9.0"),
        ("task-2 - Two.md", "TASK-2", "To Do", "0.10.0"),
        ("task-5 - Five.md", "TASK-5", "In Progress", "0.10.0"),
    ] {
        let text = ticket(id, status, None)
            .replace("labels: []", &format!("labels: []\nrelease: {release}"));
        write(dir.path(), &format!("backlog/tasks/{file}"), &text);
    }
    let port = start(dir.path());
    let f = get(port, "/api/facets?systems=app");
    assert_eq!(f["release"], json!(["0.10.0", "0.9.0"]));
    let board = get(port, "/api/board?system=app&release=0.10.0");
    assert_eq!(column(&board, "To Do"), ["TASK-2"]);
    assert_eq!(column(&board, "In Progress"), ["TASK-5"]);
    assert_eq!(
        hits(&get(port, "/api/search?release=0.10.0&status=to+do")),
        ["app:ticket:TASK-2"]
    );
    let planning = get(port, "/api/planning?system=app&release=0.9.0").to_string();
    assert!(planning.contains("\"TASK-1\""), "{planning}");
    assert!(!planning.contains("\"TASK-2\""), "{planning}");
}

// WEB-008: relations by name from the source, reverse name from the target,
// each end naming the item to link to; missing references are kept.
#[test]
fn item_pages() {
    let dir = linked();
    let port = start(dir.path());
    let rels = |v: &Value| -> Vec<String> {
        v["relations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let o = &r["other"];
                match o["missing"].as_str() {
                    Some(m) => format!("{} ?{m}", r["name"].as_str().unwrap()),
                    None => format!(
                        "{} {}:{}:{}",
                        r["name"].as_str().unwrap(),
                        o["system"].as_str().unwrap(),
                        o["kind"].as_str().unwrap(),
                        o["id"].as_str().unwrap()
                    ),
                }
            })
            .collect()
    };
    let t1 = get(port, "/api/items/app/ticket/task-1");
    assert_eq!(t1["title"], "Lockout screen");
    assert_eq!(t1["status"], "To Do");
    assert!(
        t1["content"]
            .as_str()
            .unwrap()
            .contains("Show the lockout banner.")
    );
    // Outgoing first, then incoming: `dependencies` is stored as TASK-2 blocks TASK-1.
    assert_eq!(
        rels(&t1),
        [
            "changes app:requirement:AUTH-001",
            "relates ?NOPE-9",
            "blocked by app:ticket:TASK-2",
        ]
    );
    let mut r = rels(&get(port, "/api/items/app/ticket/TASK-2"));
    r.sort();
    assert_eq!(r, ["blocks app:ticket:TASK-1", "relates app:ticket:TASK-3"]);
    assert_eq!(
        rels(&get(port, "/api/items/app/ticket/TASK-3")),
        ["relates app:ticket:TASK-2"]
    );
    let req = get(port, "/api/items/app/requirement/AUTH-001");
    assert_eq!(req["req_status"], "approved");
    let text = req["content"].as_str().unwrap();
    assert!(text.starts_with("### AUTH-001: Lockout") && text.ends_with("- THEN a banner"));
    let mut r = rels(&req);
    r.sort();
    assert_eq!(
        r,
        [
            "changed by app:ticket:TASK-1",
            "covered by app:adr:0001",
            "covered by app:design:login",
            "verified by app:test:tests/auth.rs",
        ]
    );
    // An ID holding a slash travels as one encoded segment.
    let test = get(port, "/api/items/app/test/tests%2Fauth.rs");
    assert_eq!(rels(&test), ["verifies app:requirement:AUTH-001"]);
    let (status, _) = call(port, "GET", "/api/items/app/ticket/TASK-99", None, &[]);
    assert_eq!(status, 404);
}

// WEB-010: Markdown items come rendered, IDs and links to item files leading
// to item pages, the file's HTML as text; other items come as text only.
#[test]
fn item_content_is_rendered() {
    let dir = linked();
    write(
        dir.path(),
        "docs/design/more.md",
        "# More\n\nSee TASK-3, worker:TASK-1, 0001 and NOPE-9 <script>x()</script>.\n\n\
         [login](./login.md) [banner](../adr/0001-banner.md#x) [spec](../specs/auth.md)\n",
    );
    let port = start(dir.path());
    let html = get(port, "/api/items/app/design/more")["html"]
        .as_str()
        .unwrap()
        .to_string();
    for want in [
        r##"<a href="#/item/app/ticket/TASK-3">TASK-3</a>"##,
        r##"<a href="#/item/worker/ticket/TASK-1">worker:TASK-1</a>"##,
        r##"<a href="#/item/app/adr/0001">0001</a> and NOPE-9 &lt;script&gt;"##,
        r##"<a href="#/item/app/design/login">login</a>"##,
        r##"<a href="#/item/app/adr/0001">banner</a>"##,
        r##"<a href="../specs/auth.md">spec</a>"##,
    ] {
        assert!(html.contains(want), "{want} in {html}");
    }
    assert!(
        get(port, "/api/items/app/requirement/AUTH-001")["html"]
            .as_str()
            .unwrap()
            .starts_with("<h3>AUTH-001: Lockout</h3>")
    );
    assert!(get(port, "/api/items/app/test/tests%2Fauth.rs")["html"].is_null());
}

// WEB-013: a mermaid block reaches the page as code for the page to draw,
// with the renderer served from the binary and loaded by the page itself
// (ADR 0019).
#[test]
fn mermaid_diagrams_are_drawn_by_the_page() {
    let dir = linked();
    write(
        dir.path(),
        "docs/design/more.md",
        "# More

```mermaid
flowchart LR
  a --> b
```
",
    );
    let port = start(dir.path());
    let html = get(port, "/api/items/app/design/more")["html"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        html.contains(
            "<pre><code class=\"language-mermaid\">flowchart LR
  a --&gt; b
</code></pre>"
        ),
        "{html}"
    );
    let (status, lib) = call(port, "GET", "/mermaid.js", None, &[]);
    assert_eq!(status, 200);
    assert!(lib.contains(
        "globalThis[\"mermaid\"] = globalThis.__esbuild_esm_mermaid_nm[\"mermaid\"].default;"
    ));
    let (_, js) = call(port, "GET", "/app.js", None, &[]);
    for want in [
        "el(\"script\", { src: \"/mermaid.js\"",
        "securityLevel: \"strict\"",
        "el(\"img\", { class: \"t-light\", src: light, alt: text })",
        "el(\"img\", { class: \"t-dark\", src: dark, alt: text })",
        "el(\"p\", { class: \"diagram-error\" }",
    ] {
        assert!(js.contains(want), "{want}");
    }
}

// WEB-014: the relations as mermaid source: one node per related end, one
// ticket status per ticket node, done ones marked, one
// arrow per relation, named by its type and drawn from the earlier artifact to the
// later (incoming ones point at the item from the left), links only on found items,
// file text only as entity codes, at most 25 ends (ADR 0020).
#[test]
fn relationship_graph() {
    let dir = linked();
    let r = dir.path();
    write(
        r,
        "backlog/tasks/task-4 - Evil.md",
        "---\nid: TASK-4\ntitle: 'x\"] --> evil[\"<img src=x onerror=alert(1)>'\nstatus: To Do\ndependencies: [TASK-3]\n---\n",
    );
    let many: String = (10..40)
        .map(|n| format!("  - relates TASK-{n}\n"))
        .collect();
    write(
        r,
        "backlog/tasks/task-5 - Hub.md",
        &format!("---\nid: TASK-5\ntitle: Hub\nstatus: To Do\nrelations:\n{many}---\n"),
    );
    for n in 10..40 {
        write(
            r,
            &format!("backlog/tasks/task-{n} - T.md"),
            &format!("---\nid: TASK-{n}\ntitle: T{n}\nstatus: To Do\n---\n"),
        );
    }
    // Done is the last status: TASK-1's blocker no longer blocks it.
    write(
        r,
        "backlog/config.yml",
        "statuses: [\"To Do\", \"In Progress\", \"Done\"]\n",
    );
    write(
        r,
        "backlog/tasks/task-2 - Sessions.md",
        "---\nid: TASK-2\ntitle: Sessions\nstatus: Done\nrelations:\n  - relates TASK-3\n---\n",
    );
    write(
        r,
        "docs/adr/0002-newer.md",
        "# 0002. Newer\nStatus: Accepted\nSupersedes: 0001\n\nInstead.\n",
    );
    let port = start(r);
    let g = get(port, "/api/items/app/ticket/TASK-1")["graph"].clone();
    assert_eq!(g["omitted"], 0);
    assert_eq!(
        g["source"],
        "flowchart LR
  n0[\"app#58;TASK#45;1#58; Lockout screen<br>#91;To Do#93;\"]
  n1[\"app#58;AUTH#45;001#58; Lockout\"]
  click n1 href \"#/item/app/requirement/AUTH-001\"
  n2[\"NOPE#45;9 #40;not found#41;\"]
  n3[\"app#58;TASK#45;2#58; Sessions<br>#91;Done#93;\"]
  click n3 href \"#/item/app/ticket/TASK-2\"
  n0 -->|\"changes\"| n1
  n0 -->|\"relates\"| n2
  n3 -->|\"blocks\"| n0
  class n3 done
  classDef done stroke:#2e7d32,stroke-width:3px
"
    );
    // The later artifact sits right of the earlier one, named by the reverse:
    // a requirement is covered by an ADR and a design and verified by a test.
    let edges = |path: &str| -> Vec<String> {
        let s = get(port, path)["graph"]["source"]
            .as_str()
            .unwrap()
            .to_string();
        s.lines()
            .filter(|l| l.contains("-->"))
            .map(|l| l.trim().to_string())
            .collect()
    };
    let req = edges("/api/items/app/requirement/AUTH-001");
    for name in ["covered by", "verified by"] {
        let n = req
            .iter()
            .filter(|e| e.starts_with(&format!("n0 -->|\"{name}\"|")))
            .count();
        assert_eq!(n, if name == "covered by" { 2 } else { 1 }, "{req:?}");
    }
    assert!(
        req.iter().any(|e| e.ends_with("|\"changes\"| n0")),
        "{req:?}"
    );
    // An ADR's own page: its requirement is on its left, its successor on its right.
    let adr = edges("/api/items/app/adr/0001");
    assert_eq!(adr.len(), 2, "{adr:?}");
    assert!(
        adr.iter().any(|e| e.contains("|\"covered by\"| n0")),
        "{adr:?}"
    );
    assert!(
        adr.iter()
            .any(|e| e.starts_with("n0 -->|\"superseded by\"|")),
        "{adr:?}"
    );
    // A hostile title adds no node, edge or markup.
    let src = get(port, "/api/items/app/ticket/TASK-3")["graph"]["source"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(src.contains("  n1[\"app#58;TASK#45;4#58; x#34;#93; #45;#45;#62; evil#91;#34;#60;img src#61;x onerror#61;alert#40;1#8230;<br>#91;To Do#93;\"]\n"), "{src}");
    assert_eq!(src.lines().filter(|l| l.contains("-->")).count(), 2);
    assert!(!src.replace("<br>", "").contains('<'));
    let hub = get(port, "/api/items/app/ticket/TASK-5")["graph"].clone();
    assert_eq!(hub["omitted"], 5);
    let src = hub["source"].as_str().unwrap();
    assert!(src.contains("n25[") && !src.contains("n26["));
    assert_eq!(src.matches("-->").count(), 25);
    // No relations, no graph.
    assert!(get(port, "/api/items/worker/ticket/TASK-1")["graph"].is_null());
    let (_, js) = call(port, "GET", "/app.js", None, &[]);
    assert!(js.contains("relationGraph(it.graph)"));
    // The labels' entity codes are shown as characters, as text.
    assert!(js.contains("decodeEntities(d);"));
    // A code mermaid split across two lines is joined before decoding.
    assert!(js.contains("let v = carry + n.nodeValue;"));
}

// WEB-009: settings are shown with versions; invalid and stale saves are
// refused without writing.
#[test]
fn settings_through_the_api() {
    let r = repo();
    let d = r.path();
    let port = start(d);
    let c = get(port, "/api/config?system=app");
    assert_eq!(
        c["backlog"]["statuses"],
        json!(["To Do", "In Progress", "Done"])
    );
    assert_eq!(c["devkit"]["systems"][0]["name"], "app");
    assert!(c["devkit"]["builtins"].as_array().unwrap().len() > 1);
    let version = c["backlog"]["version"].as_str().unwrap().to_string();
    let config = fs::read_to_string(d.join("backlog/config.yml")).unwrap();

    let put = |path: &str, body: Value| call(port, "PUT", path, Some(&body), &[]);
    let (s, body) = put(
        "/api/config/app/backlog?system=app",
        json!({"version": version, "statuses": ["To Do", "Done"], "default_status": "To Do", "labels": []}),
    );
    assert_eq!(s, 422, "{body}");
    assert!(body.contains("`In Progress` is used by TASK-3"), "{body}");
    let (s, _) = put(
        "/api/config/app/backlog",
        json!({"version": "stale", "statuses": ["To Do", "In Progress", "Done"], "default_status": "To Do", "labels": []}),
    );
    assert_eq!(s, 409);
    assert_eq!(
        fs::read_to_string(d.join("backlog/config.yml")).unwrap(),
        config
    );

    let (s, body) = put(
        "/api/config/app/backlog?system=app",
        json!({"version": version, "statuses": ["To Do", "In Progress", "Review", "Done"], "default_status": "To Do", "labels": ["feat"]}),
    );
    assert_eq!(s, 200, "{body}");
    let c: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(c["backlog"]["statuses"][2], "Review");
    assert!(
        fs::read_to_string(d.join("backlog/config.yml"))
            .unwrap()
            .contains("statuses: [\"To Do\", \"In Progress\", \"Review\", \"Done\"]\ndefinition_of_done: [\"tests pass\"]\nlabels: [\"feat\"]\n")
    );

    let devkit = &c["devkit"];
    let mut systems = devkit["systems"].clone();
    systems
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "two", "path": "./", "tag": null, "tests": []}));
    let (s, body) = put(
        "/api/config/devkit",
        json!({"version": devkit["version"], "systems": systems, "relations": devkit["relations"]}),
    );
    assert_eq!(s, 422, "{body}");
    assert!(
        body.contains("systems `app` and `two` have the same path"),
        "{body}"
    );

    let (s, body) = put(
        "/api/config/app/milestones",
        json!({"version": c["milestones"]["version"], "list": [{"id": null, "title": "MVP"}]}),
    );
    assert_eq!(s, 200, "{body}");
    assert!(d.join("backlog/milestones/m-0 - mvp.md").is_file());
}

// WEB-009: the settings sections keep the order web-ux.md gives them.
#[test]
fn settings_sections_in_order() {
    let r = repo();
    let port = start(r.path());
    let (_, js) = call(port, "GET", "/app.js", None, &[]);
    assert!(js.contains(
        "const SECTIONS = [\"Statuses\", \"Labels\", \"Milestones\", \"Systems\", \"Relation types\"];"
    ));
    let (_, html) = call(port, "GET", "/", None, &[]);
    let at = |id: &str| {
        html.find(&format!("id=\"nav-{id}\""))
            .unwrap_or_else(|| panic!("nav-{id}"))
    };
    let ids = ["search", "settings"];
    assert!(ids.windows(2).all(|w| at(w[0]) < at(w[1])));
}

/// `ticket` assigned to `milestone`.
fn planned(id: &str, status: &str, milestone: &str) -> String {
    ticket(id, status, None).replace(
        "labels: []\n",
        &format!("labels: []\nmilestone: {milestone}\n"),
    )
}

/// `repo` with milestones `m-1` (MVP) and `m-2`, and tickets assigned by
/// ID, by title, to nothing, and to a milestone that is not active.
fn milestones() -> tempfile::TempDir {
    let dir = repo();
    let r = dir.path();
    write(
        r,
        "backlog/milestones/m-1 - mvp.md",
        "---\nid: m-1\ntitle: \"MVP\"\n---\n",
    );
    write(
        r,
        "backlog/milestones/m-2 - later.md",
        "---\nid: m-2\ntitle: \"Later\"\n---\n",
    );
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        &planned("TASK-2", "To Do", "m-1"),
    );
    write(
        r,
        "backlog/tasks/task-3 - Three.md",
        &planned("TASK-3", "In Progress", "MVP"),
    );
    write(
        r,
        "backlog/completed/task-4 - Four.md",
        &planned("TASK-4", "Done", "m-1"),
    );
    write(
        r,
        "backlog/archive/tasks/task-5 - Five.md",
        &planned("TASK-5", "Done", "m-1"),
    );
    write(
        r,
        "backlog/tasks/task-6 - Six.md",
        &planned("TASK-6", "To Do", "old"),
    );
    dir
}

/// The planning columns as (key, done, total, card IDs).
fn columns(v: &Value) -> Vec<(String, u64, u64, Vec<String>)> {
    v["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let ids = c["tickets"].as_array().unwrap().iter();
            (
                c["key"].as_str().unwrap().to_string(),
                c["done"].as_u64().unwrap(),
                c["total"].as_u64().unwrap(),
                ids.map(|t| t["id"].as_str().unwrap().to_string()).collect(),
            )
        })
        .collect()
}

// WEB-011: columns in the order planning-ux.md gives them, progress over
// active and completed tickets whatever is shown, and assigning by moving.
#[test]
fn planning_columns_and_assigning() {
    let r = milestones();
    let port = start(r.path());
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let p = get(port, "/api/planning");
    assert_eq!(p["done_status"], "Done");
    assert_eq!(
        columns(&p),
        [
            ("".into(), 0, 1, s(&["TASK-1"])),
            ("m-1".into(), 1, 3, s(&["TASK-2", "TASK-3"])),
            ("m-2".into(), 0, 0, s(&[])),
            ("old".into(), 0, 1, s(&["TASK-6"])),
        ],
        "m-1 holds TASK-3 by its title and counts the completed TASK-4, not the archived TASK-5"
    );
    assert_eq!(p["columns"][1]["title"], "MVP");
    let shown = get(port, "/api/planning?completed=1&status=Done");
    assert_eq!(columns(&shown)[1], ("m-1".into(), 1, 3, s(&["TASK-4"])));

    let path = r.path().join("backlog/tasks/task-1 - One.md");
    let before = fs::read_to_string(&path).unwrap();
    let t = get(port, "/api/tickets/app/TASK-1");
    let edit = json!({"version": t["version"], "edit": {"milestone": "m-2"}});
    let (status, body) = call(port, "PUT", "/api/tickets/app/TASK-1", Some(&edit), &[]);
    assert_eq!(status, 200, "{body}");
    let after = fs::read_to_string(&path).unwrap();
    let rest: String = after
        .lines()
        .filter(|l| *l != "milestone: m-2" && !l.starts_with("updated_date:"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(rest, before, "only the milestone changes");
    let p = get(port, "/api/planning");
    assert_eq!(columns(&p)[2], ("m-2".into(), 0, 1, s(&["TASK-1"])));
}

// WEB-009, WEB-011: New milestone, All done and Close, and what a closed milestone leaves in the view.
#[test]
fn adding_and_closing_milestones() {
    let r = milestones();
    let d = r.path();
    let port = start(d);
    let post = |path: &str, body: Value| call(port, "POST", path, Some(&body), &[]);
    let keys = |q: &str| {
        get(port, &format!("/api/planning{q}"))["columns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["key"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let p = get(port, "/api/planning");
    assert_eq!(p["columns"][1]["all_done"], false, "m-1 has open tickets");
    assert_eq!(p["columns"][2]["all_done"], false, "m-2 has no tickets");
    assert_eq!(
        p["columns"][0]["all_done"], false,
        "no milestone is no milestone"
    );
    let (s, body) = post("/api/milestones/app/m-1/close", json!({}));
    assert_eq!(s, 422, "{body}");
    assert!(body.contains("unfinished"), "{body}");
    assert!(d.join("backlog/milestones/m-1 - mvp.md").is_file());

    for (id, file) in [
        ("TASK-2", "task-2 - Two.md"),
        ("TASK-3", "task-3 - Three.md"),
    ] {
        let m = if id == "TASK-2" { "m-1" } else { "MVP" };
        write(d, &format!("backlog/tasks/{file}"), &planned(id, "Done", m));
    }
    assert_eq!(get(port, "/api/planning")["columns"][1]["all_done"], true);
    let (s, body) = post("/api/milestones/app/m-1/close", json!({}));
    assert_eq!(s, 200, "{body}");
    assert!(d.join("backlog/archive/milestones/m-1 - mvp.md").is_file());
    assert!(!d.join("backlog/milestones/m-1 - mvp.md").exists());
    assert!(
        fs::read_to_string(d.join("backlog/tasks/task-2 - Two.md"))
            .unwrap()
            .contains("milestone: m-1"),
        "its tickets keep their value"
    );
    assert_eq!(
        keys(""),
        ["", "m-2", "old"],
        "a closed milestone has no column"
    );
    assert!(
        keys("?archived=1").contains(&"m-1".to_string()),
        "unless archived items are shown"
    );

    let (s, body) = post("/api/milestones/app", json!({"title": "Next"}));
    assert_eq!(s, 201, "{body}");
    assert!(d.join("backlog/milestones/m-3 - next.md").is_file());
    assert_eq!(keys(""), ["", "m-2", "m-3", "old"]);
    let (s, _) = post("/api/milestones/app", json!({"title": " "}));
    assert_eq!(s, 422);
}

fn git(r: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(r)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// WEB-012, REL-008, REL-009, REL-011, REL-012, REL-013, REL-014: the releases offered, the
// unreleased changes, a release with its saved message as `release notes` gives them, and
// creating one.
#[test]
fn release_view() {
    let r = milestones();
    let d = r.path();
    let port = start(d);
    let form = get(port, "/api/release/app");
    assert!(
        form["error"].as_str().unwrap().contains("no `tag` pattern"),
        "{form}"
    );
    write(
        d,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n",
    );
    write(
        d,
        "backlog/tasks/task-2 - Two.md",
        &planned("TASK-2", "Done", "m-1"),
    );
    git(d, &["init", "-q"]);
    git(d, &["config", "user.email", "t@example.com"]);
    git(d, &["config", "user.name", "T"]);
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "feat: one\n\nTask: TASK-1"]);
    git(d, &["tag", "-a", "v0.1.0", "-m", "Saved by hand"]);
    write(d, "src/a.rs", "a");
    git(d, &["add", "-A"]);
    git(
        d,
        &[
            "commit",
            "-q",
            "-m",
            "fix: two\n\nTask: TASK-2\nTask: TASK-1",
        ],
    );
    write(d, "src/b.rs", "b");
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "docs: loose"]);

    let form = get(port, "/api/release/app");
    assert_eq!(form["versions"], json!(["0.1.0"]));
    assert!(form.get("milestones").is_none(), "milestones play no part");
    // `-` names the unreleased changes.
    let rel = get(port, "/api/release/app/-");
    assert!(rel["version"].is_null() && rel["tag"].is_null());
    assert_eq!(rel["previous"], "v0.1.0");
    assert_eq!(rel["suggested_version"], "0.1.1");
    assert!(rel["message"].is_null());
    assert_eq!(rel["groups"][0]["label"], "other");
    assert_eq!(rel["groups"][0]["tickets"][0]["ticket"]["id"], "TASK-2");
    assert_eq!(rel["partly_included"][0]["ticket"]["id"], "TASK-1");
    assert_eq!(rel["commits"].as_array().unwrap().len(), 2);
    let loose = rel["commits"][1]["hash"].as_str().unwrap();
    assert_eq!(rel["commits"][1]["subject"], "docs: loose");
    let commit = get(port, &format!("/api/items/-/commit/{loose}"));
    assert_eq!(
        commit["title"], "docs: loose",
        "a release's commit opens without its system"
    );
    let tagged = get(port, "/api/release/app/0.1.0");
    assert_eq!(tagged["version"], "0.1.0");
    assert_eq!(tagged["message"], "Saved by hand");
    assert!(tagged["suggested_version"].is_null());
    assert_eq!(tagged["commits"].as_array().unwrap().len(), 1);
    let (status, _) = call(port, "GET", "/api/release/app/9.9.9", None, &[]);
    assert_eq!(status, 422);

    // Creating a release: the page edits the generated notes, the tag keeps them.
    assert!(rel["generated"].as_str().unwrap().contains("TASK-2"));
    assert!(tagged["generated"].is_null());
    let post = |body: Value| call(port, "POST", "/api/release/app", Some(&body), &[]);
    for (version, notes, said) in [
        ("0.0.9", "x", "not higher"),
        ("0.1.0", "x", "exists"),
        ("one", "x", "not a version"),
        ("0.2.0", "  ", "empty"),
    ] {
        let (s, body) = post(json!({"version": version, "notes": notes}));
        assert_eq!(s, 422, "{body}");
        assert!(body.contains(said), "{body}");
    }
    assert_eq!(get(port, "/api/release/app")["versions"], json!(["0.1.0"]));
    let (s, body) = post(json!({"version": " 0.2.0 ", "notes": "Edited notes"}));
    assert_eq!(s, 201, "{body}");
    let made: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        (made["tag"].as_str(), made["version"].as_str()),
        (Some("v0.2.0"), Some("0.2.0"))
    );
    assert!(made["warnings"].as_array().unwrap().is_empty(), "{made}");
    let created = get(port, "/api/release/app/0.2.0");
    assert_eq!(created["message"], "Edited notes");
    assert_eq!(created["commits"].as_array().unwrap().len(), 2);
    let (s, body) = post(json!({"version": "0.3.0", "notes": "x"}));
    assert_eq!(s, 422, "{body}");
    assert!(body.contains("no unreleased changes"), "{body}");
}

// WEB-011, WEB-012, REL-015, REL-016, REL-019, REL-020: planned releases through the API: a plan
// is made, tickets are planned into it from Planning, it is reviewed, renamed and released, and a
// milestone is promoted to one.
#[test]
fn planned_releases_through_the_api() {
    let r = milestones();
    let d = r.path();
    write(
        d,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n",
    );
    write(
        d,
        "backlog/tasks/task-2 - Two.md",
        &planned("TASK-2", "Done", "m-1"),
    );
    write(
        d,
        "backlog/tasks/task-9 - Nine.md",
        &ticket("TASK-9", "Done", None),
    );
    git(d, &["init", "-q"]);
    git(d, &["config", "user.email", "t@example.com"]);
    git(d, &["config", "user.name", "T"]);
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "start"]);
    write(d, "src/a.rs", "a");
    git(d, &["add", "-A"]);
    git(
        d,
        &[
            "commit",
            "-q",
            "-m",
            "fix: two\n\nTask: TASK-2\nTask: TASK-1\nTask: TASK-9",
        ],
    );
    let port = start(d);
    let post = |path: &str, body: Value| call(port, "POST", path, Some(&body), &[]);
    let put = |path: &str, body: Value| call(port, "PUT", path, Some(&body), &[]);

    // REL-021: the version offered for a plan.
    let next = || get(port, "/api/release/app")["next_version"].clone();
    assert_eq!(next(), "0.1.0");
    // New release: refused for a bad version, created otherwise.
    let (s, body) = post("/api/plans/app", json!({"version": "1.2", "title": "x"}));
    assert_eq!(s, 422, "{body}");
    let (s, body) = post(
        "/api/plans/app",
        json!({"version": "0.2.0", "title": "Goal"}),
    );
    assert_eq!(s, 201, "{body}");
    assert!(d.join("backlog/releases/0.2.0.md").is_file());
    let list = get(port, "/api/release/app");
    assert_eq!(list["planned"][0]["version"], "0.2.0");
    assert_eq!(list["planned"][0]["title"], "Goal");
    assert_eq!(next(), "0.3.0");
    assert_eq!(get(port, "/api/planning")["next_version"], "0.3.0");
    assert_eq!(list["versions"], json!([]));

    // Planning by release: its own column, a drop is a ticket edit with `release`.
    let p = get(port, "/api/planning?by=release");
    assert_eq!(p["by"], "release");
    let keys: Vec<&str> = p["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["", "0.2.0"]);
    assert_eq!(p["columns"][0]["title"], "No release");
    assert_eq!(p["columns"][1]["id"], "0.2.0");
    for id in ["TASK-1", "TASK-2"] {
        let t = get(port, &format!("/api/tickets/app/{id}"));
        let edit = json!({"version": t["version"], "edit": {"release": "0.2.0"}});
        let (s, body) = call(
            port,
            "PUT",
            &format!("/api/tickets/app/{id}"),
            Some(&edit),
            &[],
        );
        assert_eq!(s, 200, "{body}");
    }
    let t = get(port, "/api/tickets/app/TASK-3");
    let bad = json!({"version": t["version"], "edit": {"release": "9.9.9"}});
    let (s, body) = call(port, "PUT", "/api/tickets/app/TASK-3", Some(&bad), &[]);
    assert!(
        s >= 400 && body.contains("no planned release"),
        "{s} {body}"
    );
    let p = get(port, "/api/planning?by=release");
    let ids = ["TASK-1", "TASK-2"].map(String::from).to_vec();
    assert_eq!(columns(&p)[1], ("0.2.0".into(), 1, 2, ids));
    assert_eq!(get(port, "/api/planning")["by"], "milestone");

    // The plan page: review against the commits.
    let v = get(port, "/api/release/app/0.2.0");
    let plan = &v["plan"];
    assert_eq!(plan["title"], "Goal");
    assert_eq!(plan["ready"][0]["id"], "TASK-2");
    assert_eq!(plan["unfinished"][0]["id"], "TASK-1");
    assert!(plan["generated"].as_str().unwrap().contains("TASK-2"));
    assert_eq!(plan["suggested_version"], "0.1.0");
    let (s, body) = put(
        "/api/plans/app/0.2.0",
        json!({"notes": "Draft", "title": ""}),
    );
    assert_eq!(s, 200, "{body}");
    let v = get(port, "/api/release/app/0.2.0");
    assert_eq!(v["plan"]["notes"], "Draft");
    assert!(v["plan"]["title"].is_null());
    let (s, _) = put("/api/plans/app/7.7.7", json!({"notes": "x"}));
    assert_eq!(s, 404, "a plan is not created by changing it");
    let (s, _) = post("/api/plans/app", json!({"version": "0.2.0", "title": ""}));
    assert_eq!(s, 409, "planning an existing release leaves it alone");
    assert_eq!(
        get(port, "/api/release/app/0.2.0")["plan"]["notes"],
        "Draft"
    );

    // Rename moves the tickets; releasing tags and clears the unfinished one.
    let (s, body) = put("/api/plans/app/0.2.0", json!({"rename": "0.3.0"}));
    assert_eq!(s, 200, "{body}");
    assert!(body.contains("0.3.0"));
    assert!(d.join("backlog/releases/0.3.0.md").is_file());
    let (s, body) = post(
        "/api/release/app",
        json!({"version": "0.3.0", "notes": "Draft"}),
    );
    assert_eq!(s, 201, "{body}");
    let made: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(made["cleared"], json!(["TASK-1"]));
    assert_eq!(made["added"], json!(["TASK-9"]));
    assert_eq!(get(port, "/api/release/app/0.3.0")["message"], "Draft");
    assert!(
        get(port, "/api/release/app")["planned"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let after = columns(&get(port, "/api/planning?by=release"));
    assert_eq!(after.len(), 1, "a made release has no column: {after:?}");
    // TASK-2 still names 0.3.0, which is a release by its tag alone.
    fs::remove_file(d.join("backlog/releases/0.3.0.md")).unwrap();
    let after = columns(&get(port, "/api/planning?by=release"));
    assert_eq!(after.len(), 1, "nor one made without a plan: {after:?}");

    let shown = columns(&get(port, "/api/planning?by=release&archived=1"));
    assert!(
        shown.iter().any(|c| c.0 == "0.3.0"),
        "unless archived items are shown: {shown:?}"
    );

    // Promote m-1: TASK-3 and TASK-4 join, TASK-2 stays in the release that was made.
    let (s, body) = post(
        "/api/milestones/app/m-1/promote",
        json!({"version": "0.5.0"}),
    );
    assert_eq!(s, 201, "{body}");
    let p = get(port, "/api/planning?by=release");
    let col = columns(&p).into_iter().find(|c| c.0 == "0.5.0").unwrap();
    assert_eq!((col.1, col.2), (1, 2), "TASK-4 is completed and counted");
    assert_eq!(col.3, ["TASK-3"]);
    assert!(
        fs::read_to_string(d.join("backlog/tasks/task-2 - Two.md"))
            .unwrap()
            .contains("release: 0.3.0")
    );

    // Promote milestone m-2 (no tickets) to a plan.
    let (s, body) = post(
        "/api/milestones/app/m-2/promote",
        json!({"version": "0.4.0"}),
    );
    assert_eq!(s, 201, "{body}");
    assert_eq!(
        get(port, "/api/release/app/0.4.0")["plan"]["title"],
        "Later"
    );
    let (s, _) = post(
        "/api/milestones/app/m-2/promote",
        json!({"version": "0.4.0"}),
    );
    assert_eq!(s, 422);
    let (s, _) = post(
        "/api/milestones/app/m-9/promote",
        json!({"version": "0.5.0"}),
    );
    assert_eq!(s, 422);
}

// WEB-020, REL-006: composite releases as `release show` gives them; a system without tags has them too.
#[test]
fn composite_releases_are_listed() {
    let r = repo();
    let d = r.path();
    let port = start(d);
    assert_eq!(get(port, "/api/release/app")["composites"], json!([]));
    write(
        d,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\ntag = \"w{version}\"\n",
    );
    write(d, "worker/backlog/config.yml", "task_prefix: \"task\"\n");
    git(d, &["init", "-q"]);
    git(d, &["config", "user.email", "t@example.com"]);
    git(d, &["config", "user.name", "T"]);
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "chore: start"]);
    git(d, &["tag", "w1.0.0"]);
    let before = devkit_core::Workspace::change_stamp(d);
    write(
        d,
        "releases/2026-q4.toml",
        "worker = \"1.0.0\"\nghost = \"0.1\"\n",
    );
    assert_ne!(devkit_core::Workspace::change_stamp(d), before);
    assert_eq!(
        get(port, "/api/release/app")["composites"],
        json!([{"name": "2026-q4", "path": "releases/2026-q4.toml", "entries": [
            {"system": "worker", "version": "1.0.0", "tag": "w1.0.0", "made": true},
            {"system": "ghost", "version": "0.1", "tag": null, "made": false},
        ]}])
    );
    fs::write(d.join("releases/bad.toml"), [0xff, 0xfe]).unwrap();
    let shown = &get(port, "/api/release/app")["composites"];
    assert_eq!(shown[0]["name"], "2026-q4");
    assert!(
        shown[1]["error"].as_str().unwrap().contains("bad.toml"),
        "{shown}"
    );
}

// WEB-005: a plan file is watched like the item files.
#[test]
fn the_change_stamp_follows_plan_files() {
    let r = repo();
    let d = r.path();
    let before = devkit_core::Workspace::change_stamp(d);
    write(d, "backlog/releases/0.2.0.md", "---\nversion: 0.2.0\n---\n");
    assert_ne!(devkit_core::Workspace::change_stamp(d), before);
}

// WEB-011, WEB-012: the nav and release sections keep the order planning-ux.md gives them.
#[test]
fn planning_order_in_the_page() {
    let r = repo();
    let port = start(r.path());
    let (_, js) = call(port, "GET", "/app.js", None, &[]);
    assert!(js.contains(
        "const RELEASE_SECTIONS = [\"Saved notes\", \"Release notes\", \"Create release\"];"
    ));
    // Partly included tickets follow the shipped groups, before loose commits.
    let at_js = |s: &str| js.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(
        at_js("...r.groups.map(") < at_js("\"Partly included\"")
            && at_js("\"Partly included\"") < at_js("\"Commits without a ticket\"")
    );
    assert!(js.contains("const PLAN_SECTIONS = [\"Plan\", \"Review\", \"Release this plan\"];"));
    // WEB-020: on the unreleased page, a made version linking to its page.
    assert!(js.contains("if (version === \"-\" && f.data.composites.length)"));
    assert!(js.contains("e.made ? el(\"a\", { href }, name) : name"));
    // WEB-012: the page says the new tag is not pushed, and how to push it.
    assert!(js.contains("Nothing is pushed: git push <remote> "));
    // Milestones and releases are unrelated: no column links to a release.
    assert!(!js.contains("Release view"));
    let (_, html) = call(port, "GET", "/", None, &[]);
    let at = |id: &str| {
        html.find(&format!("id=\"nav-{id}\""))
            .unwrap_or_else(|| panic!("nav-{id}"))
    };
    let ids = ["board", "planning", "release", "search", "settings"];
    assert!(ids.windows(2).all(|w| at(w[0]) < at(w[1])));
}

// WEB-003, WEB-010: a ticket's text sections come with their Markdown rendered,
// so the reader can show them and edit the text as written.
#[test]
fn ticket_sections_come_rendered() {
    let r = repo();
    write(
        r.path(),
        "backlog/tasks/task-5 - Five.md",
        "---\nid: TASK-5\ntitle: T TASK-5\nstatus: To Do\nlabels: []\n---\n\n## Description\n\n<!-- SECTION:DESCRIPTION:BEGIN -->\nSee **TASK-2** <script>x</script>\n<!-- SECTION:DESCRIPTION:END -->\n",
    );
    let port = start(r.path());
    let t = get(port, "/api/tickets/app/TASK-5");
    let html = t["html"]["description"].as_str().unwrap();
    assert!(html.contains("<strong>TASK-2</strong>") || html.contains("#/item/app/ticket/TASK-2"));
    assert!(!html.contains("<script>"));
    assert_eq!(t["description"], "See **TASK-2** <script>x</script>");
    assert!(t["html"]["plan"].is_null());
}

// WEB-015: the page carries the palette, which narrows by `kind:` and lists recent items.
#[test]
fn palette_in_the_page() {
    let r = repo();
    let port = start(r.path());
    let (_, html) = call(port, "GET", "/", None, &[]);
    assert!(html.contains("<dialog id=\"palette\""));
    let (_, js) = call(port, "GET", "/app.js", None, &[]);
    assert!(js.contains(r"/^kind:(\w+)\s*/i"));
    assert!(js.contains("devkit.recent"));
}

// A theme choice (System, Light, Dark) is kept per browser and applied before the page paints;
// the stylesheet follows the system unless the page says otherwise.
#[test]
fn theme_choice_in_the_page() {
    let r = repo();
    let port = start(r.path());
    let (_, html) = call(port, "GET", "/", None, &[]);
    assert!(html.contains("id=\"theme\""));
    assert!(html.contains("localStorage.getItem(\"devkit.theme\")"));
    let (_, css) = call(port, "GET", "/app.css", None, &[]);
    assert!(css.contains(":root:not([data-theme=\"light\"])"));
    assert!(css.contains(":root[data-theme=\"dark\"] {"));
    // Mermaid gives its own nodes the class `default`: the theme must not hide by that name.
    assert!(css.contains(".t-dark") && !css.contains(".graph .default"));
}

// WEB-016: the last column is folded unless the browser chose otherwise.
#[test]
fn done_column_folds_by_default() {
    let r = repo();
    let port = start(r.path());
    let (_, js) = call(port, "GET", "/app.js", None, &[]);
    assert!(js.contains("remember(\"devkit.doneOpen\") !== \"1\""));
    assert!(js.contains("hidden ticket"));
    let (_, css) = call(port, "GET", "/app.css", None, &[]);
    assert!(css.contains(".column.folded"));
}

fn gitout(r: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(r)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// repo() under git with one commit and `config` appended to config.yml.
fn git_repo(config: &str) -> tempfile::TempDir {
    let dir = repo();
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

fn commits(r: &Path) -> usize {
    gitout(r, &["rev-list", "--count", "HEAD"]).parse().unwrap()
}

// WEB-018: a write through the web board is committed like the CLI's.
#[test]
fn web_writes_are_committed_when_auto_commit_is_on() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    write(r, "other.txt", "staged by someone else");
    git(r, &["add", "other.txt"]);
    let port = start(r);
    let subject = |n: usize| {
        assert_eq!(commits(r), n);
        gitout(r, &["log", "-1", "--format=%B"])
    };

    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-1/move",
        Some(&json!({"status": "In Progress"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["committed"], "chore(backlog): update TASK-1");
    assert!(v.get("warning").is_none());
    let m = subject(2);
    assert!(
        m.starts_with("chore(backlog): update TASK-1") && m.contains("Task: TASK-1"),
        "{m}"
    );
    assert_eq!(
        gitout(r, &["show", "--name-only", "--format=", "HEAD"]),
        "backlog/tasks/task-1 - One.md"
    );
    assert_eq!(
        gitout(r, &["diff", "--cached", "--name-only"]),
        "other.txt",
        "only the ticket is committed"
    );

    let version = get(port, "/api/tickets/app/TASK-2")["version"]
        .as_str()
        .unwrap()
        .to_string();
    let (s, body) = call(
        port,
        "PUT",
        "/api/tickets/app/TASK-2",
        Some(&json!({"version": version, "edit": {"title": "Renamed"}})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert!(subject(3).starts_with("chore(backlog): update TASK-2"));

    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app",
        Some(&json!({"title": "Brand new"})),
        &[],
    );
    assert_eq!(s, 201, "{body}");
    assert!(subject(4).starts_with("chore(backlog): create TASK-5"));

    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-5/archive",
        Some(&json!({})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    assert!(subject(5).starts_with("chore(backlog): archive TASK-5"));
    let (s, _) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-5/unarchive",
        Some(&json!({})),
        &[],
    );
    assert_eq!(s, 200);
    assert!(subject(6).starts_with("chore(backlog): unarchive TASK-5"));
    assert_eq!(
        gitout(r, &["status", "--porcelain", "--", "backlog"]),
        "",
        "nothing left uncommitted"
    );
}

/// Adds and closes a milestone, then saves every settings section; `after`
/// gets each response and the subject its commit should have.
fn milestone_and_settings_writes(port: u16, mut after: impl FnMut(Value, &str)) {
    let mut send = |method: &str, path: &str, body: Value, subject: &str| {
        let (s, body) = call(port, method, path, Some(&body), &[]);
        assert!(s == 200 || s == 201, "{path}: {body}");
        after(serde_json::from_str(&body).unwrap(), subject);
    };
    let config = || get(port, "/api/config?system=app");
    send(
        "POST",
        "/api/milestones/app",
        json!({"title": "Next"}),
        "chore(backlog): add milestone m-0",
    );
    send(
        "POST",
        "/api/milestones/app/m-0/close",
        json!({}),
        "chore(backlog): close milestone m-0",
    );
    send(
        "PUT",
        "/api/config/app/milestones",
        json!({"version": config()["milestones"]["version"], "list": [{"id": null, "title": "MVP"}]}),
        "chore(backlog): update milestones",
    );
    send(
        "PUT",
        "/api/config/app/backlog",
        json!({"version": config()["backlog"]["version"], "default_status": "To Do",
               "statuses": ["To Do", "In Progress", "Review", "Done"], "labels": ["feat"]}),
        "chore(backlog): update settings",
    );
    let c = config();
    let mut systems = c["devkit"]["systems"].clone();
    systems[0]["tag"] = json!("rel-{version}");
    send(
        "PUT",
        "/api/config/devkit",
        json!({"version": c["devkit"]["version"], "systems": systems,
               "relations": c["devkit"]["relations"]}),
        "chore(backlog): update devkit.toml",
    );
}

// WEB-018: milestone and settings writes are committed like ticket writes.
#[test]
fn milestone_and_settings_writes_are_committed() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    write(r, "other.txt", "staged by someone else");
    git(r, &["add", "other.txt"]);
    let mut files = Vec::new();
    let mut n = 1;
    milestone_and_settings_writes(start(r), |v, subject| {
        n += 1;
        assert_eq!(v["committed"], subject);
        assert_eq!(commits(r), n);
        assert_eq!(gitout(r, &["log", "-1", "--format=%s"]), subject);
        let show = ["show", "--no-renames", "--name-only", "--format=", "HEAD"];
        files.push(gitout(r, &show));
    });
    assert_eq!(
        files,
        [
            "backlog/milestones/m-0 - next.md",
            "backlog/archive/milestones/m-0 - next.md\nbacklog/milestones/m-0 - next.md",
            "backlog/milestones/m-1 - mvp.md",
            "backlog/config.yml",
            "devkit.toml",
        ]
    );
    assert_eq!(gitout(r, &["diff", "--cached", "--name-only"]), "other.txt");
}

// WEB-018: git's refusal reaches the page, and `bypass_git_hooks` skips the hook.
#[test]
fn milestone_and_settings_writes_when_a_hook_refuses() {
    for bypass in [false, true] {
        let dir = git_repo(&format!("auto_commit: true\nbypass_git_hooks: {bypass}\n"));
        let r = dir.path();
        let hook = r.join(".git/hooks/pre-commit");
        fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
        }
        milestone_and_settings_writes(start(r), |v, subject| {
            if bypass {
                assert_eq!(v["committed"], subject);
            } else {
                let w = v["warning"].as_str().unwrap();
                assert!(
                    w.starts_with("written but not committed: "),
                    "{subject}: {w}"
                );
            }
        });
        assert_eq!(commits(r), if bypass { 6 } else { 1 });
    }
}

// WEB-018: devkit.toml belongs to no system; the first declared one decides, not the one shown.
#[test]
fn the_first_system_decides_for_devkit_toml() {
    for (first, expected) in [("true", 2), ("false", 1)] {
        let dir = git_repo(&format!("auto_commit: {first}\n"));
        let r = dir.path();
        let toml = fs::read_to_string(r.join("devkit.toml")).unwrap();
        write(
            r,
            "devkit.toml",
            &format!("{toml}[[system]]\nname = \"worker\"\npath = \"worker\"\n"),
        );
        let second = if first == "true" { "false" } else { "true" };
        write(
            r,
            "worker/backlog/config.yml",
            &format!("statuses: [\"To Do\", \"Done\"]\nauto_commit: {second}\n"),
        );
        git(r, &["add", "-A"]);
        git(r, &["commit", "-q", "--amend", "-m", "init"]);
        let port = start(r);
        let c = get(port, "/api/config?system=worker");
        let mut systems = c["devkit"]["systems"].clone();
        systems[0]["tag"] = json!("rel-{version}");
        let (s, body) = call(
            port,
            "PUT",
            "/api/config/devkit?system=worker",
            Some(
                &json!({"version": c["devkit"]["version"], "systems": systems,
                           "relations": c["devkit"]["relations"]}),
            ),
            &[],
        );
        assert_eq!(s, 200, "{body}");
        assert_eq!(commits(r), expected);
    }
}

// WEB-018
#[test]
fn milestone_and_settings_writes_stay_uncommitted_when_auto_commit_is_off() {
    let dir = git_repo("");
    let r = dir.path();
    milestone_and_settings_writes(start(r), |v, _| {
        assert!(v.get("committed").is_none() && v.get("warning").is_none());
        assert_eq!(commits(r), 1);
    });
}

// WEB-018
#[test]
fn nothing_is_committed_when_auto_commit_is_off() {
    let dir = git_repo("");
    let r = dir.path();
    let port = start(r);
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-1/move",
        Some(&json!({"status": "In Progress"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert!(v.get("committed").is_none() && v.get("warning").is_none());
    assert_eq!(commits(r), 1);
}

// WEB-018: the page is told when git refuses; the write stands.
#[test]
fn a_refused_commit_is_reported_to_the_page() {
    let dir = git_repo("auto_commit: true\n");
    let r = dir.path();
    let hook = r.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let port = start(r);
    let (s, body) = call(
        port,
        "POST",
        "/api/tickets/app/TASK-1/move",
        Some(&json!({"status": "In Progress"})),
        &[],
    );
    assert_eq!(s, 200, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert!(
        v["warning"]
            .as_str()
            .unwrap()
            .starts_with("written but not committed: "),
        "{body}"
    );
    assert_eq!(commits(r), 1);
    assert!(
        fs::read_to_string(r.join("backlog/tasks/task-1 - One.md"))
            .unwrap()
            .contains("status: In Progress")
    );
    assert!(
        include_str!("../src/ui/js/01-core.js").contains("data.warning"),
        "the page shows it"
    );
}

/// `linked()` under git, with TASK-3 and AUTH-002 in two places each and
/// references to both.
fn shared_ids(config: &str) -> tempfile::TempDir {
    let dir = linked();
    let r = dir.path();
    write(
        r,
        "backlog/config.yml",
        &format!("task_prefix: \"task\"\nstatuses: [\"To Do\", \"Done\"]\n{config}"),
    );
    write(r, ".gitignore", ".devkit/\n");
    let twin = "---\nid: TASK-3\ntitle: Twin\nstatus: To Do\ndependencies: [TASK-2]\n---\n";
    write(r, "backlog/tasks/task-3 - Twin.md", twin);
    write(
        r,
        "docs/specs/more.md",
        "---\ncode: AUTH\n---\n# More\n\n### AUTH-002: Again\nStatus: approved\nText.\n",
    );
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

// WEB-021, CHECK-001: the findings are those of the core's check, each with its item.
#[test]
fn findings_through_the_api() {
    let dir = shared_ids("");
    let r = dir.path();
    let port = start(r);
    let v = get(port, "/api/check");
    let ws = devkit_index::open(r).unwrap();
    let want = devkit_core::check::check(&ws, &Default::default());
    let list = v["findings"].as_array().unwrap();
    assert_eq!(list.len(), want.len());
    for (got, f) in list.iter().zip(&want) {
        assert_eq!(got["message"], json!(f.message));
        assert_eq!(
            (&got["path"], &got["line"]),
            (&json!(f.path), &json!(f.line))
        );
    }
    let errors = list.iter().filter(|f| f["severity"] == "error").count();
    assert_eq!(v["errors"], json!(errors));
    assert_eq!(v["warnings"], json!(list.len() - errors));
    let of = |rule: &str| -> Vec<&Value> { list.iter().filter(|f| f["rule"] == rule).collect() };
    let shared = of("CHECK-003");
    assert_eq!(shared.len(), 2, "{v}");
    assert!(shared.iter().all(|f| f["renumber"] == true));
    let nope = of("CHECK-002");
    assert_eq!(nope[0]["item"]["id"], "TASK-1");
    assert_eq!(nope[0]["renumber"], false);
    assert_eq!(of("CHECK-007")[0]["item"]["kind"], "requirement");
    // A search result names its file too.
    let found = get(port, "/api/search?q=twin");
    assert_eq!(
        found["results"][0]["file"],
        "backlog/tasks/task-3 - Twin.md"
    );

    // The address of a shared ID opens the item the finding is about.
    let req = shared
        .iter()
        .find(|f| f["item"]["id"] == "AUTH-002")
        .unwrap();
    let query = format!(
        "file={}&line={}",
        req["path"].as_str().unwrap(),
        req["line"]
    );
    let page = get(
        port,
        &format!("/api/items/app/requirement/AUTH-002?{query}"),
    );
    assert_eq!((&page["path"], &page["line"]), (&req["path"], &req["line"]));

    // So does that of any other finding about one: here the first has no test.
    let untested = of("CHECK-007");
    assert!(untested.len() > 1);
    for f in untested {
        let (file, line) = (&f["item"]["file"], &f["item"]["line"]);
        assert_eq!(file, &f["path"]);
        let query = format!("file={}&line={line}", file.as_str().unwrap());
        let page = get(
            port,
            &format!("/api/items/app/requirement/AUTH-002?{query}"),
        );
        assert_eq!(page["path"], f["path"]);
    }
    assert_eq!(
        nope[0]["item"]["file"],
        Value::Null,
        "an ID of its own is enough"
    );

    // SYS-005: the systems of the page's filter.
    let worker = get(port, "/api/check?systems=worker");
    let about = |p: &Value| p["path"].as_str().unwrap().starts_with("docs/");
    assert!(!worker["findings"].as_array().unwrap().iter().any(about));

    // CHECK-008: commits after a revision, and git's reason for an unknown one.
    git(r, &["commit", "-q", "--allow-empty", "-m", "untraced"]);
    let v = get(port, "/api/check?since=HEAD~1");
    let found = v["findings"].as_array().unwrap();
    assert!(
        found
            .iter()
            .any(|f| f["path"].as_str().unwrap().starts_with("commit "))
    );
    assert_eq!(v["since_error"], Value::Null);
    let v = get(port, "/api/check?since=nope");
    assert!(v["since_error"].as_str().unwrap().contains("nope"));
    assert!(!v["findings"].to_string().contains("CHECK-008"));
    // Never an option of git.
    let v = get(port, "/api/check?since=--output%3Downed");
    assert!(
        v["since_error"]
            .as_str()
            .unwrap()
            .contains("not a revision")
    );
    assert!(!r.join("owned..HEAD").exists());
}

// WEB-021, TRACE-002: the matrix with its gaps.
#[test]
fn matrix_through_the_api() {
    let dir = linked();
    let port = start(dir.path());
    let v = get(port, "/api/matrix?from=requirement&to=test");
    let rows = v["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["source"]["id"], "AUTH-001");
    assert_eq!(rows[0]["targets"][0]["item"]["id"], "tests/auth.rs");
    assert_eq!(rows[0]["targets"][0]["path"].as_array().unwrap().len(), 1);
    assert!(rows[1]["targets"].as_array().unwrap().is_empty());
    let spec = dir.path().join("docs/specs/auth.md");
    let text = fs::read_to_string(&spec).unwrap();
    let (first, second) = text.split_once("### AUTH-002").unwrap();
    let second = second.replace("Status: approved", "Status: future");
    fs::write(&spec, format!("{first}### AUTH-002{second}")).unwrap();
    let count = |q: &str| {
        let v = get(port, &format!("/api/matrix?from=requirement&to=test{q}"));
        v["rows"].as_array().unwrap().len()
    };
    assert_eq!(
        (count(""), count("&future="), count("&future=1")),
        (1, 1, 2)
    );
    let v = get(port, "/api/matrix?from=requirement&to=test&systems=worker");
    assert!(v["rows"].as_array().unwrap().is_empty());
    let (status, body) = call(port, "GET", "/api/matrix?from=nope&to=test", None, &[]);
    assert!(status == 400 && body.contains("nope"), "{body}");
}

fn all_files(r: &Path) -> Vec<(String, String)> {
    let listed = gitout(r, &["ls-files", "-co", "--exclude-standard"]);
    let mut out: Vec<(String, String)> = listed
        .lines()
        .filter_map(|p| Some((p.to_string(), fs::read_to_string(r.join(p)).ok()?)))
        .collect();
    out.sort();
    out
}

// WEB-022, IDS-003, IDS-005: what is shown is what is written, as the core writes it.
#[test]
fn renumbering_through_the_api() {
    let dir = shared_ids("auto_commit: true\n");
    let r = dir.path();
    let port = start(r);
    let post = |path: &str, body: Value| {
        let (status, text) = call(port, "POST", path, Some(&body), &[]);
        (status, serde_json::from_str::<Value>(&text).unwrap())
    };
    let twin = "backlog/tasks/task-3 - Twin.md";
    let refers = "backlog/tasks/task-2 - Sessions.md";
    let before = all_files(r);
    let (status, plan) = post("/api/renumber/plan", json!({"path": twin, "id": "TASK-3"}));
    assert_eq!(status, 200, "{plan}");
    assert_eq!(
        (&plan["old"], &plan["new"]),
        (&json!("TASK-3"), &json!("TASK-4"))
    );
    assert_eq!(
        plan["moved"],
        json!([twin, "backlog/tasks/task-4 - Twin.md"])
    );
    assert_eq!(plan["updated"], json!([]));
    assert_eq!(plan["shared"][0]["path"], refers);
    assert_eq!(plan["shared"][0]["rewrite"], false);
    let ask = json!({"path": twin, "id": "TASK-3", "rewrite": [refers]});
    let (_, ticked) = post("/api/renumber/plan", ask.clone());
    assert_eq!(ticked["updated"], json!([refers]));
    assert_eq!(ticked["shared"][0]["rewrite"], true, "it can be unticked");
    assert_eq!(all_files(r), before, "a plan writes nothing");

    // Without the plan's version, or after a change, nothing is written.
    let mut go = ask.clone();
    assert_eq!(post("/api/renumber", go.clone()).0, 409);
    go["version"] = ticked["version"].clone();
    let text = fs::read_to_string(r.join(refers)).unwrap();
    write(r, refers, &format!("{text}\nMore.\n"));
    let changed = all_files(r);
    let (status, stale) = post("/api/renumber", go.clone());
    assert_eq!(status, 409, "{stale}");
    assert!(stale["error"].as_str().unwrap().contains("changed"));
    assert_eq!(all_files(r), changed);

    // The plan as it is can be written, and gives what the core gives elsewhere.
    git(r, &["commit", "-q", "-am", "more"]);
    let copy = tempfile::tempdir().unwrap();
    let c = copy.path().join("r");
    git(
        r,
        &[
            "clone",
            "-q",
            "-c",
            "core.autocrlf=false",
            ".",
            c.to_str().unwrap(),
        ],
    );
    for (k, v) in [("user.email", "t@example.com"), ("user.name", "T")] {
        git(&c, &["config", k, v]);
    }
    let ws = devkit_index::open(&c).unwrap();
    let n = ws
        .items
        .iter()
        .position(|i| i.path == Path::new(twin))
        .unwrap();
    let want = devkit_core::renumber::plan(&ws, n, &[refers.into()]).unwrap();
    devkit_core::renumber::apply(&ws, n, &want).unwrap();
    go["version"] = stale["current"]["version"].clone();
    let count = commits(r);
    let (status, done) = post("/api/renumber", go);
    assert_eq!(status, 200, "{done}");
    assert_eq!(all_files(r), all_files(&c));
    assert_eq!(commits(r), count + 1);
    let message = gitout(r, &["log", "-1", "--format=%B"]);
    assert_eq!(message, gitout(&c, &["log", "-1", "--format=%B"]));
    assert!(message.contains("renumber TASK-3 to TASK-4") && message.contains("Task: TASK-4"));
    assert!(done["committed"].is_string(), "{done}");

    // A requirement in a file that holds others.
    let ask = json!({"path": "docs/specs/more.md", "id": "AUTH-002", "line": 6});
    let (_, plan) = post("/api/renumber/plan", ask);
    assert_eq!(plan["new"], "AUTH-003");
    let (status, _) = post("/api/renumber/plan", json!({"path": twin, "id": "TASK-3"}));
    assert_eq!(status, 404, "the item is gone");
}
