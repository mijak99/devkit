//! `devkit serve`: the local web UI and its JSON API over core
//! (WEB-001..005, ADR 0015). Every write goes through `core::tickets`, the
//! code the CLI uses (ADR 0008).

use devkit_core::item::{Item, Kind, Location};
use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use devkit_core::{Checklist, Section, SystemDecl, TicketDoc, Workspace};
use serde::Deserialize;
use serde_json::{Value as Json, json};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const INDEX: &str = include_str!("ui/index.html");
const APP_JS: &str = include_str!("ui/app.js");
const APP_CSS: &str = include_str!("ui/app.css");

/// A bound, not yet running server.
pub struct Server {
    http: tiny_http::Server,
    ctx: Ctx,
}

#[derive(Clone)]
struct Ctx {
    root: PathBuf,
    port: u16,
    /// The system the board opens on.
    home: Option<String>,
}

/// Binds 127.0.0.1 on `port`, or the next free port above it, or any free
/// port: `serve` never stops for a busy port.
pub fn bind(root: &Path, port: u16, home: Option<String>) -> Result<Server, String> {
    let http = (port..=port.saturating_add(100))
        .find_map(|p| tiny_http::Server::http(("127.0.0.1", p)).ok())
        .map_or_else(|| tiny_http::Server::http(("127.0.0.1", 0)), Ok)
        .map_err(|e| format!("cannot listen on 127.0.0.1: {e}"))?;
    let port = http
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .ok_or("the server has no IP address")?;
    Ok(Server {
        http,
        ctx: Ctx {
            root: root.to_path_buf(),
            port,
            home,
        },
    })
}

impl Server {
    pub fn port(&self) -> u16 {
        self.ctx.port
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.ctx.port)
    }

    /// Serves until the process ends, one thread per request.
    pub fn run(self) {
        for req in self.http.incoming_requests() {
            let ctx = self.ctx.clone();
            std::thread::spawn(move || handle(req, &ctx));
        }
    }
}

type Reply = Result<(u16, &'static str, String), (u16, String)>;

fn handle(mut req: tiny_http::Request, ctx: &Ctx) {
    let reply = route(&mut req, ctx);
    let (status, ctype, body) = match reply {
        Ok(r) => r,
        Err((status, msg)) => (
            status,
            "application/json",
            json!({"error": msg}).to_string(),
        ),
    };
    let header = tiny_http::Header::from_bytes(
        &b"Content-Type"[..],
        format!("{ctype}; charset=utf-8").as_bytes(),
    )
    .expect("a valid header");
    let _ = req.respond(
        tiny_http::Response::from_string(body)
            .with_status_code(status)
            .with_header(header),
    );
}

fn header(req: &tiny_http::Request, name: &str) -> Option<String> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
}

fn route(req: &mut tiny_http::Request, ctx: &Ctx) -> Reply {
    let own = [
        format!("127.0.0.1:{}", ctx.port),
        format!("localhost:{}", ctx.port),
    ];
    if !header(req, "Host").is_some_and(|h| own.contains(&h)) {
        return Err((
            403,
            "requests must be addressed to 127.0.0.1 or localhost".into(),
        ));
    }
    let get = *req.method() == tiny_http::Method::Get;
    if !get {
        if !header(req, "Content-Type").is_some_and(|c| c.starts_with("application/json")) {
            return Err((415, "writes must be JSON".into()));
        }
        if header(req, "Origin").is_some_and(|o| !own.iter().any(|h| o == format!("http://{h}"))) {
            return Err((403, "cross-origin writes are refused".into()));
        }
    }
    let mut body = String::new();
    req.as_reader()
        .read_to_string(&mut body)
        .map_err(|e| (400, format!("cannot read the request: {e}")))?;
    let url = req.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let parts: Vec<String> = path
        .split('/')
        .filter(|p| !p.is_empty())
        .map(decode)
        .collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let json_ok = |status, j: Json| Ok((status, "application/json", j.to_string()));
    match (req.method(), parts.as_slice()) {
        (tiny_http::Method::Get, []) => Ok((200, "text/html", INDEX.to_string())),
        (tiny_http::Method::Get, ["app.js"]) => Ok((200, "text/javascript", APP_JS.to_string())),
        (tiny_http::Method::Get, ["app.css"]) => Ok((200, "text/css", APP_CSS.to_string())),
        (tiny_http::Method::Get, ["api", "board"]) => json_ok(200, board(ctx, query)?),
        (tiny_http::Method::Get, ["api", "changes"]) => json_ok(200, changes(ctx, query)),
        (tiny_http::Method::Get, ["api", "tickets", s, id]) => {
            let ws = open(ctx)?;
            let item = ticket(&ws, s, id)?;
            json_ok(200, detail(item, &read(&ws, item)?))
        }
        (tiny_http::Method::Post, ["api", "tickets", s]) => json_ok(201, create(ctx, s, &body)?),
        (tiny_http::Method::Put, ["api", "tickets", s, id]) => {
            let (status, j) = update(ctx, s, id, &body)?;
            json_ok(status, j)
        }
        (tiny_http::Method::Post, ["api", "tickets", s, id, "move"]) => {
            json_ok(200, move_ticket(ctx, s, id, &body)?)
        }
        (tiny_http::Method::Post, ["api", "tickets", s, id, "archive"]) => {
            json_ok(200, archive(ctx, s, id, true)?)
        }
        (tiny_http::Method::Post, ["api", "tickets", s, id, "unarchive"]) => {
            json_ok(200, archive(ctx, s, id, false)?)
        }
        _ => Err((404, format!("no such page: {path}"))),
    }
}

/// `%XX` and `+` decoded.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                        continue;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn param(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| decode(v))
}

fn open(ctx: &Ctx) -> Result<Workspace, (u16, String)> {
    devkit_index::open(&ctx.root).map_err(|e| (500, e.to_string()))
}

fn system<'a>(ws: &'a Workspace, name: &str) -> Result<&'a SystemDecl, (u16, String)> {
    ws.system(name)
        .ok_or_else(|| (404, format!("unknown system `{name}`")))
}

fn ticket<'a>(ws: &'a Workspace, system: &str, id: &str) -> Result<&'a Item, (u16, String)> {
    let found: Vec<&Item> = ws
        .indices(system, id)
        .map_err(|s| (404, format!("unknown system `{s}`")))?
        .into_iter()
        .map(|n| &ws.items[n])
        .filter(|i| i.kind == Kind::Ticket)
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err((404, format!("no ticket {system}:{id}"))),
        _ => Err((
            409,
            format!("{system}:{id} names several tickets; renumber one with `devkit renumber`"),
        )),
    }
}

fn read(ws: &Workspace, item: &Item) -> Result<String, (u16, String)> {
    std::fs::read_to_string(ws.root.join(&item.path))
        .map_err(|e| (500, format!("{}: {e}", item.path.display())))
}

/// A hash of a file's content: what an edit says it was based on.
fn version(text: &str) -> String {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn location(l: Location) -> &'static str {
    match l {
        Location::Active => "active",
        Location::Completed => "completed",
        Location::Archived => "archived",
    }
}

/// Board order within a column: ordinal, then priority, then ID number,
/// as Backlog.md orders its board.
fn order(item: &Item) -> (i64, u8, u64, String) {
    let t = item.ticket.clone().unwrap_or_default();
    let prio = match t.priority.as_deref().map(str::to_lowercase).as_deref() {
        Some("high") => 0,
        Some("medium") => 1,
        Some("low") => 2,
        _ => 3,
    };
    let n = item
        .id
        .rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(u64::MAX);
    (t.ordinal.unwrap_or(i64::MAX), prio, n, item.id.clone())
}

fn board(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let name = param(query, "system")
        .filter(|s| !s.is_empty())
        .or_else(|| ctx.home.clone())
        .unwrap_or_else(|| ws.config.systems[0].name.clone());
    let sys = system(&ws, &name)?;
    let cfg = ws.backlog_config(sys).map_err(|e| (500, e.to_string()))?;
    let flag = |k: &str| param(query, k).is_some_and(|v| v == "1" || v == "true");
    let (completed, archived) = (flag("completed"), flag("archived"));
    let mut items: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Ticket)
        .filter(|i| match i.location {
            Location::Active => true,
            Location::Completed => completed,
            Location::Archived => archived,
        })
        .collect();
    items.sort_by_key(|i| order(i));
    let mut statuses = cfg.statuses.clone();
    for i in &items {
        if let Some(s) = i.ticket.as_ref().and_then(|t| t.status.clone())
            && !statuses.iter().any(|x| x.eq_ignore_ascii_case(&s))
        {
            statuses.push(s);
        }
    }
    let cards: Vec<Json> = items
        .iter()
        .map(|i| {
            let t = i.ticket.clone().unwrap_or_default();
            json!({
                "id": i.id, "title": i.title, "status": t.status, "priority": t.priority,
                "labels": t.labels, "assignee": t.assignee, "milestone": t.milestone,
                "ac_done": t.ac_done, "ac_total": t.ac_total, "ordinal": t.ordinal,
                "location": location(i.location),
            })
        })
        .collect();
    let systems: Vec<&str> = ws.config.systems.iter().map(|s| s.name.as_str()).collect();
    Ok(json!({
        "systems": systems, "system": sys.name, "statuses": statuses,
        "default_status": cfg.default_status, "tickets": cards,
    }))
}

/// Every field the edit panel shows, read from the file's `text`.
fn detail(item: &Item, text: &str) -> Json {
    let doc = TicketDoc::parse(text);
    let fm = doc.frontmatter();
    let s = |k: &str| fm.and_then(|f| f.get_str(k).ok().flatten());
    let l = |k: &str| fm.and_then(|f| f.get_list(k).ok()).unwrap_or_default();
    let mut blockers = l("dependencies");
    blockers.extend(l("relations").iter().filter_map(|e| {
        e.trim()
            .strip_prefix("blocked by ")
            .map(|r| r.trim().to_string())
    }));
    let body = doc.body();
    let items = |c| {
        body.checklist(c)
            .iter()
            .map(|i| json!({"index": i.index, "checked": i.checked, "text": i.text}))
            .collect::<Vec<_>>()
    };
    json!({
        "system": item.system, "id": item.id, "location": location(item.location),
        "path": item.path.to_string_lossy().replace('\\', "/"), "version": version(text),
        "title": s("title").unwrap_or_default(), "status": s("status"), "priority": s("priority"),
        "labels": l("labels"), "assignee": l("assignee"), "milestone": s("milestone"),
        "dependencies": blockers,
        "description": body.section(Section::Description), "plan": body.section(Section::Plan),
        "notes": body.section(Section::Notes), "final_summary": body.section(Section::FinalSummary),
        "acceptance_criteria": items(Checklist::AcceptanceCriteria),
        "definition_of_done": items(Checklist::DefinitionOfDone),
    })
}

fn parse<'a, T: Deserialize<'a>>(body: &'a str) -> Result<T, (u16, String)> {
    serde_json::from_str(body).map_err(|e| (400, format!("bad request: {e}")))
}

fn create(ctx: &Ctx, system_name: &str, body: &str) -> Result<Json, (u16, String)> {
    let edit: TicketEdit = parse(body)?;
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let (id, path, text) = tickets::create(&ws, sys, &edit).map_err(|e| (400, e))?;
    ws.write(&path, None, &text)
        .map_err(|e| (409, e.to_string()))?;
    let ws = open(ctx)?;
    let item = ticket(&ws, system_name, &id)?;
    Ok(detail(item, &text))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Update {
    version: String,
    edit: TicketEdit,
}

/// WEB-003, WEB-005: an edit based on an older version is refused (409)
/// with the current ticket.
fn update(
    ctx: &Ctx,
    system_name: &str,
    id: &str,
    body: &str,
) -> Result<(u16, Json), (u16, String)> {
    let u: Update = parse(body)?;
    let ws = open(ctx)?;
    let item = ticket(&ws, system_name, id)?;
    let sys = system(&ws, system_name)?;
    let src = read(&ws, item)?;
    let stale = |current: &str| {
        (
            409,
            json!({"error": "the ticket changed on disk after it was opened", "current": detail(item, current)}),
        )
    };
    if version(&src) != u.version {
        return Ok(stale(&src));
    }
    let text = tickets::edit(&ws, sys, &src, &u.edit).map_err(|e| (400, e))?;
    match ws.write(&item.path, Some(&src), &text) {
        Ok(()) => Ok((200, detail(item, &text))),
        Err(devkit_core::Error::Changed(_)) => Ok(stale(&read(&ws, item)?)),
        Err(e) => Err((500, e.to_string())),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    status: String,
    /// The ticket it now follows in the column, if any.
    after: Option<String>,
    /// The ticket it now precedes, when `after` is not given.
    before: Option<String>,
}

/// WEB-002: a new status and a place in the column, as one batch.
fn move_ticket(ctx: &Ctx, system_name: &str, id: &str, body: &str) -> Result<Json, (u16, String)> {
    let m: Move = parse(body)?;
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let item = ticket(&ws, system_name, id)?;
    let moved = ws
        .items
        .iter()
        .position(|i| std::ptr::eq(i, item))
        .expect("an item of the workspace");
    let cfg = ws.backlog_config(sys).map_err(|e| (500, e.to_string()))?;
    let status = cfg
        .status(&m.status)
        .ok_or_else(|| {
            (
                400,
                format!(
                    "unknown status `{}`; statuses: {}",
                    m.status,
                    cfg.statuses.join(", ")
                ),
            )
        })?
        .to_string();
    let fields = |n: usize| ws.items[n].ticket.clone().unwrap_or_default();
    let in_column = |n: usize| {
        let i = &ws.items[n];
        n != moved
            && i.kind == Kind::Ticket
            && i.system == sys.name
            && i.location == item.location
            && fields(n)
                .status
                .is_some_and(|s| s.eq_ignore_ascii_case(&status))
    };
    let mut column: Vec<usize> = (0..ws.items.len()).filter(|n| in_column(*n)).collect();
    column.sort_by_key(|n| order(&ws.items[*n]));
    let pos_of = |id: &str| {
        column
            .iter()
            .position(|n| ws.items[*n].id.eq_ignore_ascii_case(id))
    };
    let at = match (&m.after, &m.before) {
        (Some(a), _) => pos_of(a).map(|p| p + 1),
        (None, Some(b)) => pos_of(b),
        (None, None) => None,
    }
    .unwrap_or(column.len());
    column.insert(at, moved);
    let with_ordinals: Vec<(usize, Option<i64>)> = column
        .iter()
        .map(|n| {
            (
                *n,
                if *n == moved {
                    None
                } else {
                    fields(*n).ordinal
                },
            )
        })
        .collect();
    let mut edits: Vec<(usize, TicketEdit)> = tickets::place(&with_ordinals, moved)
        .into_iter()
        .map(|(n, o)| {
            (
                n,
                TicketEdit {
                    ordinal: Some(o),
                    ..TicketEdit::default()
                },
            )
        })
        .collect();
    match edits.iter_mut().find(|(n, _)| *n == moved) {
        Some((_, e)) => e.status = Some(status.clone()),
        None => edits.push((
            moved,
            TicketEdit {
                status: Some(status.clone()),
                ..TicketEdit::default()
            },
        )),
    }
    let mut changes = Vec::new();
    for (n, edit) in &edits {
        let it = &ws.items[*n];
        let src = read(&ws, it)?;
        let text =
            tickets::edit(&ws, sys, &src, edit).map_err(|e| (400, format!("{}: {e}", it.id)))?;
        changes.push(Change {
            path: it.path.clone(),
            expected: Some(src),
            text: Some(text),
        });
    }
    ws.write_all(&changes).map_err(|e| (409, e.to_string()))?;
    Ok(json!({"moved": item.id, "status": status, "written": changes.len()}))
}

/// CLI-007 through the web: the ticket's file moves to or from the archive.
fn archive(ctx: &Ctx, system_name: &str, id: &str, archived: bool) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let item = ticket(&ws, system_name, id)?;
    let (to, changes) = tickets::archive(&ws, sys, item, archived).map_err(|e| (400, e))?;
    ws.write_all(&changes).map_err(|e| (409, e.to_string()))?;
    Ok(json!({"id": item.id, "path": to.to_string_lossy().replace('\\', "/")}))
}

/// WEB-005: waits up to 25 seconds for the repository to differ from
/// `since`, then returns its stamp.
fn changes(ctx: &Ctx, query: &str) -> Json {
    let since = param(query, "since").unwrap_or_default();
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        let now = stamp(&ctx.root);
        if now != since || Instant::now() >= deadline {
            return json!({"stamp": now});
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// A hash over `devkit.toml` and every source file's path, modification
/// time and size: the listing the index uses, read without opening files.
pub fn stamp(root: &Path) -> String {
    let mut h = DefaultHasher::new();
    if let Ok((config, text)) = Workspace::read_config(root) {
        text.hash(&mut h);
        for s in Workspace::sources(root, &config) {
            (&s.path, s.modified, s.len).hash(&mut h);
        }
    }
    format!("{:016x}", h.finish())
}
