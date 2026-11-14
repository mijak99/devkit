//! `devkit serve`: the local web UI and its JSON API over core
//! (WEB-001..012, ADR 0015). Every write goes through core: tickets through
//! `core::tickets`, the code the CLI uses, and settings through
//! `core::settings` (ADR 0017).

use devkit_core::item::{Item, Kind, Location, ReqStatus, TicketFields};
use devkit_core::relations::{self, RelationType};
use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use devkit_core::{
    BacklogConfig, Checklist, End, Resolution, Section, SystemDecl, TicketDoc, Workspace,
};
use devkit_core::{releases, settings};
use serde::Deserialize;
use serde_json::{Value as Json, json};
use std::collections::{BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod graph;
mod markdown;

const INDEX: &str = include_str!("ui/index.html");
const APP_JS: &str = include_str!("ui/app.js");
const APP_CSS: &str = include_str!("ui/app.css");
/// WEB-013: mermaid.js 11.17.2 from npm, loaded only by pages with a diagram (ADR 0019).
const MERMAID_JS: &str = include_str!("ui/mermaid.min.js");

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
    // WEB-010: a second guard behind the Markdown renderer; only our own script runs.
    let csp = tiny_http::Header::from_bytes(
        &b"Content-Security-Policy"[..],
        &b"script-src 'self'; object-src 'none'; base-uri 'none'"[..],
    )
    .expect("a valid header");
    let _ = req.respond(
        tiny_http::Response::from_string(body)
            .with_status_code(status)
            .with_header(header)
            .with_header(csp),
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
        (tiny_http::Method::Get, ["mermaid.js"]) => {
            Ok((200, "text/javascript", MERMAID_JS.to_string()))
        }
        (tiny_http::Method::Get, ["api", "board"]) => json_ok(200, board(ctx, query)?),
        (tiny_http::Method::Get, ["api", "planning"]) => json_ok(200, planning(ctx, query)?),
        (tiny_http::Method::Get, ["api", "release", s]) => {
            json_ok(200, release(ctx, s, None, query)?)
        }
        (tiny_http::Method::Get, ["api", "release", s, v]) => {
            json_ok(200, release(ctx, s, Some(v), query)?)
        }
        (tiny_http::Method::Get, ["api", "changes"]) => json_ok(200, changes(ctx, query)),
        (tiny_http::Method::Get, ["api", "search"]) => json_ok(200, search(ctx, query)?),
        (tiny_http::Method::Get, ["api", "facets"]) => json_ok(200, facets(ctx, query)?),
        (tiny_http::Method::Get, ["api", "items", s, k, id]) => json_ok(200, page(ctx, s, k, id)?),
        (tiny_http::Method::Get, ["api", "tickets", s, id]) => {
            let ws = open(ctx)?;
            let item = ticket(&ws, s, id)?;
            json_ok(200, detail(&ws, item, &read(&ws, item)?))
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
        (tiny_http::Method::Get, ["api", "config"]) => json_ok(200, config_view(ctx, query)?),
        (tiny_http::Method::Put, ["api", "config", section @ ..]) => {
            save_config(ctx, section, &body)?;
            json_ok(200, config_view(ctx, query)?)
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
    let filter = Filter::from_query(query);
    let mut items: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Ticket)
        .filter(|i| match i.location {
            Location::Active => true,
            Location::Completed => completed,
            Location::Archived => archived,
        })
        .filter(|i| filter.matches(i.ticket.as_ref()))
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
    let cards: Vec<Json> = items.iter().map(|i| card(i)).collect();
    let systems: Vec<&str> = ws.config.systems.iter().map(|s| s.name.as_str()).collect();
    Ok(json!({
        "systems": systems, "system": sys.name, "statuses": statuses,
        "default_status": cfg.default_status, "tickets": cards,
    }))
}

/// A ticket's fields as a board or planning card shows them.
fn card(i: &Item) -> Json {
    let t = i.ticket.clone().unwrap_or_default();
    json!({
        "system": i.system, "id": i.id, "title": i.title, "status": t.status, "priority": t.priority,
        "labels": t.labels, "assignee": t.assignee, "milestone": t.milestone,
        "ac_done": t.ac_done, "ac_total": t.ac_total, "ordinal": t.ordinal,
        "location": location(i.location),
    })
}

/// A planning column: the value a drop writes (empty for none), the active
/// milestone's ID and title, or the value as written when it names none.
struct Column {
    key: String,
    id: Option<String>,
    title: String,
}

/// WEB-011: one column for tickets without a milestone, one per active
/// milestone in ID order, then one per milestone value naming no active
/// milestone. Progress counts active and completed tickets whatever the
/// filters show; done is the last configured status.
fn planning(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let name = param(query, "system")
        .filter(|s| !s.is_empty())
        .or_else(|| ctx.home.clone())
        .unwrap_or_else(|| ws.config.systems[0].name.clone());
    let sys = system(&ws, &name)?;
    let cfg = ws.backlog_config(sys).map_err(|e| (500, e.to_string()))?;
    let done = cfg.statuses.last().cloned().unwrap_or_default();
    let flag = |k: &str| param(query, k).is_some_and(|v| v == "1" || v == "true");
    let (completed, archived) = (flag("completed"), flag("archived"));
    let filter = Filter::from_query(query);
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let mut columns = vec![Column {
        key: String::new(),
        id: None,
        title: "No milestone".into(),
    }];
    columns.extend(active_milestones(&ws, &sys.name).iter().map(|m| Column {
        key: m.id.clone(),
        id: Some(m.id.clone()),
        title: m.title.clone(),
    }));
    // A ticket's milestone names a column by its key, or by an active milestone's title.
    let column_of = |columns: &[Column], m: &str| {
        columns
            .iter()
            .position(|c| same(&c.key, m) || c.id.is_some() && same(&c.title, m))
    };
    let milestone = |i: &Item| {
        i.ticket
            .as_ref()
            .and_then(|t| t.milestone.as_deref())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let tickets: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Ticket)
        .collect();
    let counted = |i: &Item| i.location != Location::Archived;
    let shown = |i: &Item| {
        (match i.location {
            Location::Active => true,
            Location::Completed => completed,
            Location::Archived => archived,
        }) && filter.matches(i.ticket.as_ref())
    };
    for i in &tickets {
        let m = milestone(i);
        if (counted(i) || shown(i)) && column_of(&columns, &m).is_none() {
            columns.push(Column {
                key: m.clone(),
                id: None,
                title: m,
            });
        }
    }
    let status = |i: &Item| {
        i.ticket
            .as_ref()
            .and_then(|t| t.status.clone())
            .unwrap_or_default()
    };
    let rank = |i: &Item| {
        cfg.statuses
            .iter()
            .position(|s| same(s, &status(i)))
            .unwrap_or(cfg.statuses.len())
    };
    let mut out = Vec::new();
    for (n, c) in columns.iter().enumerate() {
        let mine: Vec<&Item> = tickets
            .iter()
            .copied()
            .filter(|i| column_of(&columns, &milestone(i)) == Some(n))
            .collect();
        let total = mine.iter().filter(|i| counted(i)).count();
        let finished = mine
            .iter()
            .filter(|i| counted(i) && same(&status(i), &done))
            .count();
        let mut cards: Vec<&Item> = mine.into_iter().filter(|i| shown(i)).collect();
        cards.sort_by_key(|i| (rank(i), order(i)));
        out.push(json!({
            "key": c.key, "id": c.id, "title": c.title, "done": finished, "total": total,
            "tickets": cards.iter().map(|i| card(i)).collect::<Vec<_>>(),
        }));
    }
    Ok(json!({"system": sys.name, "done_status": done, "columns": out}))
}

/// WEB-012: without a version, what the release form offers: the system's
/// released versions, newest first, and its active milestones; with one,
/// the release as `release notes` and `release diff` give it.
fn release(
    ctx: &Ctx,
    system_name: &str,
    version: Option<&str>,
    query: &str,
) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let Some(version) = version else {
        let milestones: Vec<Json> = active_milestones(&ws, &sys.name)
            .iter()
            .map(|i| json!({"id": i.id, "title": i.title}))
            .collect();
        let (versions, error) = match releases::versions(&ws, &sys.name) {
            Ok(v) => (v, None),
            Err(e) => (Vec::new(), Some(e)),
        };
        return Ok(json!({
            "system": sys.name, "versions": versions, "milestones": milestones, "error": error,
        }));
    };
    let milestone = param(query, "milestone").filter(|m| !m.trim().is_empty());
    let r =
        releases::release(&ws, &sys.name, version, milestone.as_deref()).map_err(|e| (422, e))?;
    let item = |n: usize| {
        let i = &ws.items[n];
        json!({"system": i.system, "kind": i.kind.name(), "id": i.id, "title": i.title,
               "status": i.ticket.as_ref().and_then(|t| t.status.clone())})
    };
    let list = |v: &[usize]| v.iter().map(|n| item(*n)).collect::<Vec<_>>();
    let groups: Vec<Json> = r
        .groups(&ws)
        .iter()
        .map(|(c, ts)| {
            let tickets: Vec<Json> = ts
                .iter()
                .map(|t| json!({"ticket": item(*t), "requirements": r.shipped[t].iter().map(|q| item(*q)).collect::<Vec<_>>()}))
                .collect();
            json!({"label": c, "tickets": tickets})
        })
        .collect();
    let commits: Vec<Json> = r
        .commits
        .iter()
        .map(|c| json!({"hash": c.hash, "subject": c.subject, "tickets": c.tickets.iter().map(|t| ws.items[*t].id.clone()).collect::<Vec<_>>()}))
        .collect();
    let (missing, extra) = r.diff(&ws);
    Ok(json!({
        "system": r.system, "version": r.version, "tag": r.tag, "tagged": r.tagged, "previous": r.previous,
        "groups": groups, "commits": commits,
        "planned": list(&releases::by_id(&ws, r.planned.iter().copied())),
        "shipped": list(&releases::by_id(&ws, r.shipped.keys().copied())),
        "planned_not_shipped": list(&missing), "shipped_not_planned": list(&extra),
    }))
}

/// WEB-006: the ticket filters; a ticket matches when it matches every one
/// set, ignoring case.
#[derive(Default)]
struct Filter {
    status: Option<String>,
    label: Option<String>,
    milestone: Option<String>,
    assignee: Option<String>,
    priority: Option<String>,
}

impl Filter {
    fn from_query(query: &str) -> Filter {
        let p = |k| param(query, k).filter(|v| !v.trim().is_empty());
        Filter {
            status: p("status"),
            label: p("label"),
            milestone: p("milestone"),
            assignee: p("assignee"),
            priority: p("priority"),
        }
    }

    fn is_set(&self) -> bool {
        [
            &self.status,
            &self.label,
            &self.milestone,
            &self.assignee,
            &self.priority,
        ]
        .iter()
        .any(|f| f.is_some())
    }

    fn matches(&self, t: Option<&TicketFields>) -> bool {
        let t = t.cloned().unwrap_or_default();
        let same = |w: &String, h: &String| h.trim().eq_ignore_ascii_case(w.trim());
        let one = |want: &Option<String>, have: &Option<String>| {
            want.as_ref()
                .is_none_or(|w| have.as_ref().is_some_and(|h| same(w, h)))
        };
        let any = |want: &Option<String>, have: &[String]| {
            want.as_ref()
                .is_none_or(|w| have.iter().any(|h| same(w, h)))
        };
        one(&self.status, &t.status)
            && one(&self.milestone, &t.milestone)
            && one(&self.priority, &t.priority)
            && any(&self.label, &t.labels)
            && any(&self.assignee, &t.assignee)
    }
}

/// WEB-007: the systems named by `systems=a,b`; none named means all.
fn selected(ws: &Workspace, query: &str) -> Result<Vec<String>, (u16, String)> {
    let named: Vec<String> = param(query, "systems")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if named.is_empty() {
        return Ok(ws.config.systems.iter().map(|s| s.name.clone()).collect());
    }
    for n in &named {
        system(ws, n)?;
    }
    Ok(named)
}

/// The kinds search covers, in result order (WEB-006).
const SEARCHED: [Kind; 4] = [Kind::Ticket, Kind::Requirement, Kind::Adr, Kind::Design];

/// An item's text as written: a requirement's section, a commit's message,
/// any other item's file. Files are read once per `cache`.
fn content(
    ws: &Workspace,
    item: &Item,
    cache: &mut HashMap<PathBuf, String>,
) -> Result<String, String> {
    if item.kind == Kind::Commit {
        return devkit_core::git::git(&ws.root, &["show", "-s", "--format=%B", &item.id]);
    }
    if !cache.contains_key(&item.path) {
        let text = std::fs::read_to_string(ws.root.join(&item.path))
            .map_err(|e| format!("{}: {e}", item.path.display()))?;
        cache.insert(item.path.clone(), text);
    }
    let text = &cache[&item.path];
    Ok(if item.kind == Kind::Requirement {
        section(text, item.line)
    } else {
        text.clone()
    })
}

/// The heading on 1-based `line` and what follows it up to the next heading
/// of the same or a higher level.
// ponytail: ignores code fences; a `#` line inside one ends the section early.
fn section(text: &str, line: usize) -> String {
    let level = |l: &str| {
        let n = l.chars().take_while(|c| *c == '#').count();
        (n > 0 && l[n..].starts_with(' ')).then_some(n)
    };
    let mut lines = text.lines().skip(line.saturating_sub(1));
    let Some(head) = lines.next() else {
        return String::new();
    };
    let top = level(head).unwrap_or(1);
    let mut out = vec![head];
    out.extend(lines.take_while(|l| level(l).is_none_or(|n| n > top)));
    out.join("\n").trim_end().to_string()
}

/// The line holding the first of `words` found in `text`, cut to 160
/// characters around the match.
fn snippet(text: &str, words: &[String]) -> String {
    let Some((line, at)) = text.lines().find_map(|l| {
        let low = l.to_lowercase();
        words
            .iter()
            .find_map(|w| low.find(w.as_str()))
            .map(|at| (l.trim(), low[..at].chars().count()))
    }) else {
        return String::new();
    };
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= 160 {
        return line.to_string();
    }
    let start = at.saturating_sub(60).min(chars.len() - 160);
    let cut: String = chars[start..start + 160].iter().collect();
    let more = |b: bool| if b { "…" } else { "" };
    format!(
        "{}{cut}{}",
        more(start > 0),
        more(start + 160 < chars.len())
    )
}

/// WEB-006, WEB-007: every word of `q`, in any order and ignoring case, in
/// an item's ID, title or text. Title matches first, then kind, then ID.
// ponytail: reads every searched file per query; keep text in the index when repositories outgrow it.
fn search(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let systems = selected(&ws, query)?;
    let filter = Filter::from_query(query);
    let kinds: Vec<Kind> = match param(query, "kind").filter(|k| !k.is_empty()) {
        _ if filter.is_set() => vec![Kind::Ticket],
        Some(k) => vec![
            Kind::from_name(&k)
                .filter(|k| SEARCHED.contains(k))
                .ok_or_else(|| (400, format!("cannot search kind `{k}`")))?,
        ],
        None => SEARCHED.to_vec(),
    };
    let words: Vec<String> = param(query, "q")
        .unwrap_or_default()
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    if words.is_empty() && !filter.is_set() {
        return Ok(json!({"total": 0, "results": []}));
    }
    let mut cache = HashMap::new();
    let mut hits = Vec::new();
    for item in &ws.items {
        if !kinds.contains(&item.kind)
            || !systems.contains(&item.system)
            || (item.kind == Kind::Ticket && !filter.matches(item.ticket.as_ref()))
        {
            continue;
        }
        let title = format!("{} {}", item.id, item.title).to_lowercase();
        // An unreadable file is searched by its ID and title only.
        let text = if words.is_empty() {
            String::new()
        } else {
            content(&ws, item, &mut cache).unwrap_or_default()
        };
        let low = text.to_lowercase();
        if !words.iter().all(|w| title.contains(w) || low.contains(w)) {
            continue;
        }
        let title_hit = !words.is_empty() && words.iter().all(|w| title.contains(w));
        let rank = SEARCHED.iter().position(|k| *k == item.kind);
        let (_, _, n, id) = order(item);
        let key = (!title_hit, rank, n, id, item.system.clone());
        hits.push((key, item, snippet(&text, &words)));
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0));
    let results: Vec<Json> = hits
        .iter()
        .take(200)
        .map(|(_, i, snip)| {
            json!({
                "system": i.system, "kind": i.kind.name(), "id": i.id, "title": i.title,
                "location": location(i.location), "snippet": snip,
            })
        })
        .collect();
    Ok(json!({"total": hits.len(), "results": results}))
}

/// The values the ticket filters offer for the selected systems: configured
/// statuses first, then every value the tickets use.
fn facets(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let systems = selected(&ws, query)?;
    let mut statuses: Vec<String> = Vec::new();
    let mut add = |v: &str| {
        if !v.trim().is_empty() && !statuses.iter().any(|x| x.eq_ignore_ascii_case(v.trim())) {
            statuses.push(v.trim().to_string());
        }
    };
    for name in &systems {
        let cfg = ws
            .backlog_config(system(&ws, name)?)
            .map_err(|e| (500, e.to_string()))?;
        cfg.statuses.iter().for_each(|s| add(s));
    }
    let (mut labels, mut milestones, mut assignees, mut priorities) = (
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
    );
    let tickets = ws
        .items
        .iter()
        .filter(|i| i.kind == Kind::Ticket && systems.contains(&i.system))
        .filter_map(|i| i.ticket.as_ref());
    for t in tickets {
        t.status.iter().for_each(|s| add(s));
        labels.extend(t.labels.iter().cloned());
        assignees.extend(t.assignee.iter().cloned());
        milestones.extend(t.milestone.iter().cloned());
        priorities.extend(t.priority.iter().cloned());
    }
    Ok(json!({
        "status": statuses, "label": labels, "milestone": milestones,
        "assignee": assignees, "priority": priorities,
    }))
}

/// One end of a relation as the page links it.
fn end(ws: &Workspace, e: &End) -> Json {
    match e {
        End::Item(n) => {
            let i = &ws.items[*n];
            json!({"system": i.system, "kind": i.kind.name(), "id": i.id, "title": i.title})
        }
        End::Missing(r) => json!({"missing": r}),
    }
}

/// WEB-008: an item, its text and its relations in both directions,
/// outgoing first, with the git history as `trace` reads it. `-` stands for
/// the empty system of a commit touching several systems.
fn page(ctx: &Ctx, system_name: &str, kind: &str, id: &str) -> Result<Json, (u16, String)> {
    let mut ws = open(ctx)?;
    ws.add_history().map_err(|e| (500, e))?;
    let kind = Kind::from_name(kind).ok_or_else(|| (404, format!("no item kind `{kind}`")))?;
    let sys = if system_name == "-" { "" } else { system_name };
    let n = ws
        .items
        .iter()
        // A commit is found by its hash alone: a release lists it without its system.
        .position(|i| {
            (i.system == sys || kind == Kind::Commit)
                && i.kind == kind
                && i.id.eq_ignore_ascii_case(id)
        })
        .ok_or_else(|| (404, format!("no {} {system_name}:{id}", kind.name())))?;
    let item = &ws.items[n];
    let text = content(&ws, item, &mut HashMap::new()).map_err(|e| (500, e))?;
    let html = (item.kind != Kind::Commit && item.path.extension().is_some_and(|e| e == "md"))
        .then(|| rendered(&ws, item, &text));
    let links = ws.links(n);
    let relations: Vec<Json> = links
        .iter()
        .map(|l| json!({"name": l.name, "other": end(&ws, l.other)}))
        .collect();
    let graph = graph::graph(&ws, n, &links);
    let req_status = item.req_status.as_ref().map(|s| match s {
        ReqStatus::Approved => "approved".to_string(),
        ReqStatus::Future => "future".to_string(),
        ReqStatus::Other(s) => s.clone(),
        ReqStatus::Missing => "missing".to_string(),
    });
    Ok(json!({
        "system": item.system, "kind": kind.name(), "id": item.id, "title": item.title,
        "path": item.path.to_string_lossy().replace('\\', "/"), "line": item.line,
        "location": location(item.location), "req_status": req_status,
        "status": item.ticket.as_ref().and_then(|t| t.status.clone()),
        "content": text, "html": html, "relations": relations, "graph": graph,
    }))
}

/// WEB-010: `text` of `item` as HTML, IDs of other items resolved as `item`
/// would resolve them and relative links to item files leading to those
/// items' pages.
fn rendered(ws: &Workspace, item: &Item, text: &str) -> String {
    let dir = item.path.parent().unwrap_or(Path::new(""));
    markdown::render(
        text,
        |word| match ws.resolve(&item.system, word) {
            Resolution::Found(i) if !std::ptr::eq(i, item) => Some(href(i)),
            _ => None,
        },
        |link| {
            let mut path = PathBuf::new();
            for c in dir.join(decode(link)).components() {
                match c {
                    std::path::Component::ParentDir => _ = path.pop(),
                    std::path::Component::Normal(p) => path.push(p),
                    _ => {}
                }
            }
            ws.items
                .iter()
                .find(|i| i.path == path && !matches!(i.kind, Kind::Requirement | Kind::Commit))
                .map(href)
        },
    )
}

/// The page address of `i`.
fn href(i: &Item) -> String {
    let sys = if i.system.is_empty() { "-" } else { &i.system };
    format!("#/item/{}/{}/{}", encode(sys), i.kind.name(), encode(&i.id))
}

/// `s` percent-encoded as one URL path segment, as the page's `encodeURIComponent`.
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Every field of a ticket, read from the file's `text`, with its text sections rendered (WEB-010).
fn detail(ws: &Workspace, item: &Item, text: &str) -> Json {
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
    let r = |s: Section| body.section(s).map(|t| rendered(ws, item, &t));
    let html = json!({
        "description": r(Section::Description), "plan": r(Section::Plan),
        "notes": r(Section::Notes), "final_summary": r(Section::FinalSummary),
    });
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
        "html": html,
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
    Ok(detail(&ws, item, &text))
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
            json!({"error": "the ticket changed on disk after it was opened", "current": detail(&ws, item, current)}),
        )
    };
    if version(&src) != u.version {
        return Ok(stale(&src));
    }
    let text = tickets::edit(&ws, sys, &src, &u.edit).map_err(|e| (400, e))?;
    match ws.write(&item.path, Some(&src), &text) {
        Ok(()) => Ok((200, detail(&ws, item, &text))),
        Err(devkit_core::Error::Changed(_)) => Ok(stale(&read(&ws, item)?)),
        Err(e) => Err((500, e.to_string())),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    status: String,
    /// Within the column: the ticket it now follows, if any.
    after: Option<String>,
    /// Within the column: the ticket it now precedes, when `after` is not
    /// given.
    before: Option<String>,
}

/// WEB-002: to another column, the status alone; within the column, a new
/// place, writing only the tickets whose ordinal must change, as one batch.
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
    let same_column = fields(moved)
        .status
        .is_some_and(|s| s.eq_ignore_ascii_case(&status));
    let edits: Vec<(usize, TicketEdit)> = if !same_column {
        // Another column: the status alone; core drops the ordinal, so the
        // ticket takes its natural place there.
        vec![(
            moved,
            TicketEdit {
                status: Some(status.clone()),
                ..TicketEdit::default()
            },
        )]
    } else {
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
        let mut before = column.clone();
        before.push(moved);
        before.sort_by_key(|n| order(&ws.items[*n]));
        column.insert(at, moved);
        // Dropped where it already was: nothing to write.
        let with_ordinals: Vec<(usize, Option<i64>)> = if column == before {
            Vec::new()
        } else {
            column.iter().map(|n| (*n, fields(*n).ordinal)).collect()
        };
        tickets::place(&with_ordinals, moved)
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
            .collect()
    };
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
        // Settings live outside the item files.
        for s in &config.systems {
            let yml = root.join(&s.locations.backlog).join("config.yml");
            std::fs::read_to_string(yml)
                .unwrap_or_default()
                .hash(&mut h);
        }
        for s in Workspace::sources(root, &config) {
            (&s.path, s.modified, s.len).hash(&mut h);
        }
    }
    format!("{:016x}", h.finish())
}

// ---- configuration (WEB-009) ----

fn file_text(ws: &Workspace, path: &Path) -> Result<String, (u16, String)> {
    match std::fs::read_to_string(ws.root.join(path)) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err((500, format!("{}: {e}", path.display()))),
    }
}

fn config_yml(ws: &Workspace, sys: &SystemDecl) -> PathBuf {
    settings::backlog_dir(ws, sys).join("config.yml")
}

fn active_milestones<'a>(ws: &'a Workspace, sys: &'a str) -> Vec<&'a Item> {
    let mut m: Vec<&Item> = ws
        .items_of(sys)
        .filter(|i| i.kind == Kind::Milestone && i.location == Location::Active)
        .collect();
    m.sort_by_key(|i| order(i));
    m
}

/// One version over the active milestones' paths and texts.
fn milestones_version(ws: &Workspace, sys: &str) -> Result<String, (u16, String)> {
    let mut all = String::new();
    for i in active_milestones(ws, sys) {
        all.push_str(&i.path.to_string_lossy());
        all.push('\0');
        all.push_str(&read(ws, i)?);
        all.push('\0');
    }
    Ok(version(&all))
}

/// The settings of the system `?system=` names (the first one when it names
/// none), and the repository's.
fn config_view(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let name = param(query, "system").unwrap_or_default();
    let sys = ws.system(&name).unwrap_or(&ws.config.systems[0]);
    let yml = file_text(&ws, &config_yml(&ws, sys))?;
    let cfg = BacklogConfig::parse(&yml).map_err(|e| (500, e))?;
    let toml = file_text(&ws, Path::new(devkit_core::config::FILE_NAME))?;
    let milestones: Vec<Json> = active_milestones(&ws, &sys.name)
        .iter()
        .map(|i| json!({"id": i.id, "title": i.title}))
        .collect();
    let systems: Vec<Json> = ws
        .config
        .systems
        .iter()
        .map(|s| {
            json!({"name": s.name, "path": s.path.to_string_lossy().replace('\\', "/"),
                   "tag": s.tag, "tests": s.tests})
        })
        .collect();
    Ok(json!({
        "system": sys.name,
        "backlog": {"statuses": cfg.statuses, "default_status": cfg.default_status,
                    "labels": cfg.labels, "version": version(&yml)},
        "milestones": {"list": milestones, "version": milestones_version(&ws, &sys.name)?},
        "devkit": {"systems": systems, "relations": ws.config.relations,
                   "builtins": relations::default_types(), "version": version(&toml)},
    }))
}

#[derive(Deserialize)]
struct ConfigEdit<T> {
    version: String,
    #[serde(flatten)]
    edit: T,
}

#[derive(Deserialize)]
struct MilestonesEdit {
    list: Vec<settings::Milestone>,
}

#[derive(Deserialize)]
struct DevkitEdit {
    systems: Vec<settings::System>,
    relations: Vec<RelationType>,
}

const STALE: &str = "the file changed on disk after it was shown; reload to see it";

/// WEB-009: a section's save, refused with 409 when its file changed since
/// it was shown and with 422 when the change is invalid.
fn save_config(ctx: &Ctx, section: &[&str], body: &str) -> Result<(), (u16, String)> {
    let ws = open(ctx)?;
    let refused = |e: String| (422, e);
    let changed = |e: devkit_core::Error| match e {
        devkit_core::Error::Changed(_) | devkit_core::Error::Exists(_) => (409, STALE.to_string()),
        e => (500, e.to_string()),
    };
    match section {
        ["devkit"] => {
            let e: ConfigEdit<DevkitEdit> = parse(body)?;
            let path = Path::new(devkit_core::config::FILE_NAME);
            let text = file_text(&ws, path)?;
            if version(&text) != e.version {
                return Err((409, STALE.into()));
            }
            let out = settings::devkit(&ws, &text, &e.edit.systems, &e.edit.relations)
                .map_err(refused)?;
            if out != text {
                ws.write(path, Some(&text), &out).map_err(changed)?;
            }
        }
        [s, "backlog"] => {
            let e: ConfigEdit<settings::BacklogSettings> = parse(body)?;
            let sys = system(&ws, s)?;
            let path = config_yml(&ws, sys);
            let exists = ws.root.join(&path).is_file();
            let text = file_text(&ws, &path)?;
            if version(&text) != e.version {
                return Err((409, STALE.into()));
            }
            let out = settings::backlog(&ws, sys, &text, &e.edit).map_err(refused)?;
            if out != text {
                ws.write(&path, exists.then_some(text.as_str()), &out)
                    .map_err(changed)?;
            }
        }
        [s, "milestones"] => {
            let e: ConfigEdit<MilestonesEdit> = parse(body)?;
            let sys = system(&ws, s)?;
            if milestones_version(&ws, s)? != e.version {
                return Err((409, STALE.into()));
            }
            let changes = settings::milestones(&ws, sys, &e.edit.list).map_err(refused)?;
            ws.write_all(&changes).map_err(changed)?;
        }
        _ => return Err((404, "no such settings section".into())),
    }
    Ok(())
}
