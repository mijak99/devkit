//! `devkit serve`: the local web UI and its JSON API over core
//! (WEB-001..012, ADR 0015). Every write goes through core: tickets through
//! `core::tickets`, the code the CLI uses, and settings through
//! `core::settings` (ADR 0033).

use devkit_core::Workspace;
use serde_json::{Value as Json, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod board;
mod check;
mod config;
mod find;
mod graph;
mod markdown;
mod pages;
mod request;
mod writes;

use board::{board, create_release, plan_write, planning, promote_milestone, release};
use config::{config_view, milestone_action, save_config};
use find::{facets, search};
use pages::{detail, href, page};
use request::{decode, open, param, read, ticket};
use writes::{archive, create, move_ticket, update};

const INDEX: &str = include_str!("ui/index.html");
/// The script is kept as several files by area and served as one.
const APP_JS: &str = concat!(
    include_str!("ui/js/01-core.js"),
    include_str!("ui/js/02-routes.js"),
    include_str!("ui/js/03-board.js"),
    include_str!("ui/js/04-planning.js"),
    include_str!("ui/js/05-search.js"),
    include_str!("ui/js/06-item.js"),
    include_str!("ui/js/07-reader.js"),
    include_str!("ui/js/08-settings.js"),
    include_str!("ui/js/09-check.js"),
    include_str!("ui/js/10-start.js"),
);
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
    devkit_core::workspace::remember_walks(Duration::from_secs(3));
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
        (tiny_http::Method::Get, ["api", "release", s]) => json_ok(200, release(ctx, s, None)?),
        (tiny_http::Method::Get, ["api", "release", s, v]) => {
            json_ok(200, release(ctx, s, Some(v))?)
        }
        (tiny_http::Method::Post, ["api", "release", s]) => {
            json_ok(201, create_release(ctx, s, &body)?)
        }
        (tiny_http::Method::Post, ["api", "milestones", s]) => {
            json_ok(201, milestone_action(ctx, s, None, &body)?)
        }
        (tiny_http::Method::Post, ["api", "milestones", s, id, "close"]) => {
            json_ok(200, milestone_action(ctx, s, Some(id), &body)?)
        }
        (tiny_http::Method::Post, ["api", "plans", s]) => {
            let (status, j) = plan_write(ctx, s, None, &body)?;
            json_ok(status, j)
        }
        (tiny_http::Method::Put, ["api", "plans", s, v]) => {
            let (status, j) = plan_write(ctx, s, Some(v), &body)?;
            json_ok(status, j)
        }
        (tiny_http::Method::Post, ["api", "milestones", s, id, "promote"]) => {
            json_ok(201, promote_milestone(ctx, s, id, &body)?)
        }
        (tiny_http::Method::Get, ["api", "changes"]) => json_ok(200, changes(ctx, query)),
        (tiny_http::Method::Get, ["api", "search"]) => json_ok(200, search(ctx, query)?),
        (tiny_http::Method::Get, ["api", "check"]) => json_ok(200, check::findings(ctx, query)?),
        (tiny_http::Method::Get, ["api", "matrix"]) => json_ok(200, check::matrix(ctx, query)?),
        (tiny_http::Method::Post, ["api", "renumber", "plan"]) => {
            json_ok(200, check::renumber_plan(ctx, &body)?)
        }
        (tiny_http::Method::Post, ["api", "renumber"]) => {
            let (status, j) = check::renumber(ctx, &body)?;
            json_ok(status, j)
        }
        (tiny_http::Method::Get, ["api", "facets"]) => json_ok(200, facets(ctx, query)?),
        (tiny_http::Method::Get, ["api", "items", s, k, id]) => {
            json_ok(200, page(ctx, s, k, id, query)?)
        }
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
            let saved = save_config(ctx, section, &body)?;
            json_ok(200, writes::with_saved(config_view(ctx, query)?, &saved))
        }
        _ => Err((404, format!("no such page: {path}"))),
    }
}

/// WEB-005: waits up to 25 seconds for the repository to differ from
/// `since`, then returns its stamp.
fn changes(ctx: &Ctx, query: &str) -> Json {
    let since = param(query, "since").unwrap_or_default();
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        let now = Workspace::change_stamp(&ctx.root);
        if now != since || Instant::now() >= deadline {
            return json!({"stamp": now});
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}
