//! The devkit command line: Backlog.md's ticket commands over devkit-core.

use clap::{Args, Parser, Subcommand};
use devkit_core::item::TicketFields;
use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use devkit_core::{
    BacklogConfig, Checklist, Item, Kind, Location, Resolution, Section, SystemDecl, TicketDoc,
    Workspace,
};
use serde_json::{Value as Json, json};
use std::path::Path;
use std::process::ExitCode;

mod agents;
mod graph;
mod release;
mod search;

/// Version of the `--json` output; see docs/schema/v1.json.
const SCHEMA: u32 = 1;
const RULE: &str = "--------------------------------------------------";

#[derive(Parser)]
#[command(
    name = "devkit",
    bin_name = "devkit",
    version,
    about = "Tickets, specs and ADRs kept in the repository"
)]
struct Cli {
    /// Act on this system instead of the one containing the working directory.
    #[arg(long, global = true)]
    system: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// View a ticket (`task 3`), or create, list and edit tickets.
    Task(Box<TaskArgs>),
    /// Find tickets, requirements, ADRs and design documents by their text.
    Search(search::SearchArgs),
    /// An item's incoming and outgoing relations, followed to --depth.
    Trace(graph::TraceArgs),
    /// Items of one kind against the items of another kind they reach.
    Matrix(graph::MatrixArgs),
    /// Check flow's rules and the references between items; exits 1 on errors.
    Check(CheckArgs),
    /// The next free ID: `next task`, `next adr`, `next req AUTH`.
    Next(NextArgs),
    /// Give an item the next ID and rewrite the references to it.
    Renumber(RenumberArgs),
    /// The commit-msg hook that checks trailers, and its installer.
    #[command(subcommand)]
    Hook(HookCmd),
    /// Release notes, planned versus shipped, and composite releases.
    #[command(subcommand)]
    Release(release::ReleaseCmd),
    /// How to use devkit, for agents: the whole guide or one topic.
    Instructions {
        /// A section such as `commands`, `references` or `commits`.
        topic: Option<String>,
    },
    /// Point AGENTS.md and CLAUDE.md to `devkit instructions`.
    Init,
    /// Bring files and devkit.toml up to this devkit's schema, and commit.
    Migrate {
        /// Print the changes as a diff and write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// The terminal board: view, search, edit and move tickets.
    Tui {
        /// Also serve the web board on 127.0.0.1 while the board runs, and
        /// show its address in the footer.
        #[arg(long)]
        serve: bool,
        /// Port for --serve (default: default_port from backlog/config.yml).
        #[arg(short, long, requires = "serve")]
        port: Option<u16>,
        /// Open the browser with --serve.
        #[arg(long, requires = "serve")]
        open: bool,
    },
    /// The web board on 127.0.0.1; prints its address.
    Serve {
        /// Port to try first (default: default_port from backlog/config.yml);
        /// a busy port moves on to a free one.
        #[arg(short, long)]
        port: Option<u16>,
        /// Do not open a browser.
        #[arg(long)]
        no_open: bool,
    },
}

#[derive(Subcommand)]
enum HookCmd {
    /// Check a commit message file's references (run by git).
    CommitMsg { file: String },
    /// Install the commit-msg hook in this repository.
    Install,
}

#[derive(Args)]
struct NextArgs {
    /// task, adr or req.
    kind: String,
    /// The capability code, for `req`.
    code: Option<String>,
}

#[derive(Args)]
struct RenumberArgs {
    /// `TASK-5`, `AUTH-003`, `0007`, `system:ID`, or the item's file path
    /// when two items share the ID.
    reference: String,
    /// When the ID is shared, also rewrite the references in this file
    /// (repeatable).
    #[arg(long)]
    rewrite: Vec<String>,
}

#[derive(Args)]
struct CheckArgs {
    /// Also check the commits after this revision for `Task:` trailers.
    #[arg(long)]
    since: Option<String>,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
struct TaskArgs {
    #[command(subcommand)]
    cmd: Option<TaskCmd>,
    /// Ticket to view: `3`, `TASK-3` or `system:TASK-3`.
    id: Option<String>,
    #[command(flatten)]
    out: Out,
}

#[derive(Subcommand)]
enum TaskCmd {
    /// Create a ticket in the current system.
    Create(CreateArgs),
    /// List active tickets grouped by status.
    List(ListArgs),
    /// Change a ticket; nothing is written if any change fails.
    Edit(EditArgs),
    /// Move a ticket to backlog/archive/tasks.
    Archive { id: String },
    /// Move an archived ticket back to backlog/tasks.
    Unarchive { id: String },
    /// View a ticket.
    View {
        id: String,
        #[command(flatten)]
        out: Out,
    },
}

#[derive(Args)]
struct Out {
    /// Stable plain text (the default).
    #[arg(long)]
    plain: bool,
    /// JSON as described by docs/schema/v1.json.
    #[arg(long, conflicts_with = "plain")]
    json: bool,
}

/// Flags shared by create and edit.
#[derive(Args)]
struct Fields {
    #[arg(short, long, visible_alias = "desc")]
    description: Option<String>,
    #[arg(short, long)]
    status: Option<String>,
    /// Replace the labels (comma-separated or repeated).
    #[arg(
        short = 'l',
        long = "label",
        visible_alias = "labels",
        value_delimiter = ','
    )]
    labels: Option<Vec<String>>,
    /// Replace the assignees; `-a ""` clears them.
    #[arg(short, long, value_delimiter = ',')]
    assignee: Option<Vec<String>>,
    /// Set the milestone; `-m ""` clears it.
    #[arg(short, long)]
    milestone: Option<String>,
    /// Set the priority (high, medium, low); `--priority ""` clears it.
    #[arg(long)]
    priority: Option<String>,
    /// Replace the dependencies; `--dep ""` clears them.
    #[arg(long = "dep", visible_alias = "depends-on", value_delimiter = ',')]
    deps: Option<Vec<String>>,
    #[arg(long)]
    plan: Option<String>,
    /// Replace the implementation notes.
    #[arg(long)]
    notes: Option<String>,
    #[arg(long)]
    final_summary: Option<String>,
    /// Add an acceptance criterion (repeatable).
    #[arg(long = "ac", visible_alias = "acceptance-criteria")]
    ac: Vec<String>,
    /// Accepted for Backlog.md compatibility; output is always plain.
    #[arg(long, hide = true)]
    plain: bool,
}

#[derive(Args)]
struct CreateArgs {
    title: String,
    #[command(flatten)]
    fields: Fields,
}

#[derive(Args)]
struct EditArgs {
    /// `3`, `TASK-3` or `system:TASK-3`.
    id: String,
    #[arg(short, long)]
    title: Option<String>,
    #[command(flatten)]
    fields: Fields,
    #[arg(long, value_delimiter = ',')]
    add_label: Vec<String>,
    #[arg(long, value_delimiter = ',')]
    remove_label: Vec<String>,
    /// Add to the implementation notes, keeping what is there (repeatable).
    #[arg(long)]
    append_notes: Vec<String>,
    #[arg(long, value_delimiter = ',')]
    check_ac: Vec<u32>,
    #[arg(long, value_delimiter = ',')]
    uncheck_ac: Vec<u32>,
    /// Delete acceptance criteria by number, as numbered before this edit;
    /// the ones after are renumbered.
    #[arg(long, value_delimiter = ',')]
    remove_ac: Vec<u32>,
}

#[derive(Args)]
struct ListArgs {
    /// Only these statuses (comma-separated or repeated).
    #[arg(short, long, value_delimiter = ',')]
    status: Vec<String>,
    /// Only tickets with every one of these labels.
    #[arg(
        short = 'l',
        long = "labels",
        visible_alias = "label",
        value_delimiter = ','
    )]
    labels: Vec<String>,
    #[arg(short, long)]
    milestone: Option<String>,
    #[arg(short, long)]
    assignee: Option<String>,
    #[command(flatten)]
    out: Out,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            if e.kind() == clap::error::ErrorKind::UnknownArgument {
                eprintln!(
                    "\nnote: devkit takes the Backlog.md flags the flow skills use; \
                     `devkit task <command> --help` lists them. Use `backlog` for the others."
                );
            }
            return ExitCode::from(e.exit_code() as u8);
        }
    };
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            // An empty message means the output already said what failed.
            if !msg.is_empty() {
                eprintln!("error: {msg}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    let cwd = std::env::current_dir().map_err(|e| format!("working directory: {e}"))?;
    // These need no devkit.toml.
    match &cli.cmd {
        Cmd::Instructions { topic } => {
            print!("{}", agents::instructions(topic.as_deref())?);
            return Ok(());
        }
        Cmd::Init => {
            let root = Workspace::find_root(&cwd).unwrap_or_else(|| cwd.clone());
            print!("{}", agents::init(&root)?);
            return Ok(());
        }
        _ => {}
    }
    let root = Workspace::find_root(&cwd)
        .ok_or("no devkit.toml in this folder or any above it; run devkit inside a repository that has one")?;
    let mut ws = devkit_index::open(&root).map_err(|e| e.to_string())?;
    // Commits are items only for the commands that walk the graph.
    if matches!(cli.cmd, Cmd::Trace(_) | Cmd::Matrix(_))
        && let Err(e) = ws.add_history()
    {
        eprintln!("warning: git history not read: {e}");
    }
    let scope = match cli.system.as_deref() {
        Some(name) => Some(
            ws.system(name)
                .ok_or_else(|| format!("unknown system `{name}`; systems: {}", names(&ws)))?,
        ),
        None => cwd
            .strip_prefix(&ws.root)
            .ok()
            .and_then(|rel| ws.system_of(rel)),
    };
    let t = match cli.cmd {
        Cmd::Task(t) => *t,
        Cmd::Trace(a) => return graph::trace(&ws, find(&ws, scope, &a.reference, None)?, &a),
        Cmd::Matrix(a) => return graph::matrix(&ws, &a),
        Cmd::Search(a) => return search::run(&ws, scope, &a),
        Cmd::Hook(HookCmd::CommitMsg { file }) => return commit_msg(&ws, &file),
        Cmd::Hook(HookCmd::Install) => return install_hook(&ws),
        Cmd::Release(c) => return release::run(&ws, &c),
        Cmd::Serve { port, no_open } => return serve(&ws, scope, port, no_open),
        Cmd::Tui { serve, port, open } => return tui(&ws, scope, serve.then_some((port, open))),
        Cmd::Check(a) => return check(&ws, scope, &a),
        Cmd::Next(a) => return next(&ws, scope.ok_or_else(|| no_system(&ws))?, &a),
        Cmd::Renumber(a) => return renumber(&ws, scope, &a),
        Cmd::Migrate { dry_run } => return migrate(&ws, dry_run),
        Cmd::Instructions { .. } | Cmd::Init => unreachable!("handled before opening"),
    };
    match t.cmd {
        None => {
            let id = t.id.ok_or(
                "give a ticket ID (`devkit task 3`) or a command: create, list, edit, view",
            )?;
            view(&ws, scope, &id, &t.out)
        }
        Some(TaskCmd::View { id, out }) => view(&ws, scope, &id, &out),
        Some(TaskCmd::List(a)) => list(&ws, scope, &a),
        Some(TaskCmd::Create(a)) => create(&ws, scope.ok_or_else(|| no_system(&ws))?, &a),
        Some(TaskCmd::Edit(a)) => edit(&ws, scope, &a),
        Some(TaskCmd::Archive { id }) => archive(&ws, scope, &id, true),
        Some(TaskCmd::Unarchive { id }) => archive(&ws, scope, &id, false),
    }
}

/// CHECK-001: findings as `path:line: severity rule: message`, or JSON; in a
/// scoped run only findings in the system's files and about commits.
fn check(ws: &Workspace, scope: Option<&SystemDecl>, a: &CheckArgs) -> Result<(), String> {
    let opts = devkit_core::check::Options {
        since: a.since.clone(),
        ..Default::default()
    };
    let mut findings = devkit_core::check::check(ws, &opts);
    if let Some(sys) = scope {
        findings.retain(|f| {
            f.path.starts_with("commit ")
                || ws
                    .system_of(Path::new(&f.path))
                    .is_none_or(|s| s.name == sys.name)
        });
    }
    let errors = findings
        .iter()
        .filter(|f| f.severity == devkit_core::check::Severity::Error)
        .count();
    let warnings = findings.len() - errors;
    if a.out.json {
        let list: Vec<Json> = findings
            .iter()
            .map(|f| {
                json!({"rule": f.rule, "severity": f.severity.name(), "path": f.path, "line": f.line, "message": f.message})
            })
            .collect();
        print_json(
            &json!({"schema": SCHEMA, "kind": "check", "errors": errors, "warnings": warnings, "findings": list}),
        )?;
    } else {
        let mut s = String::new();
        for f in &findings {
            s += &format!(
                "{}:{}: {} {}: {}\n",
                f.path,
                f.line,
                f.severity.name(),
                f.rule,
                f.message
            );
        }
        s += &format!("{errors} errors, {warnings} warnings\n");
        print!("{s}");
    }
    if errors > 0 {
        Err(String::new())
    } else {
        Ok(())
    }
}

/// GIT-003: rejects a message whose references do not resolve, or that
/// leaves them unqualified in a commit spanning systems.
fn commit_msg(ws: &Workspace, file: &str) -> Result<(), String> {
    let raw = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let message = devkit_core::commits::hook_message(&raw);
    let staged =
        devkit_core::git::git(&ws.root, &["diff", "--cached", "--name-only", "--relative"])?;
    let files: Vec<String> = staged.lines().map(String::from).collect();
    let problems: Vec<String> = devkit_core::commits::references(ws, &message, &files)
        .into_iter()
        .filter_map(|r| r.problem)
        .collect();
    if problems.is_empty() {
        return Ok(());
    }
    for p in &problems {
        eprintln!("devkit: {p}");
    }
    eprintln!("devkit: commit refused; fix the trailers (Task:, Req:, ADR:) and commit again");
    Err(String::new())
}

const HOOK_MARK: &str = "# devkit commit-msg hook";

/// GIT-003: writes `commit-msg` in the repository's hooks folder, calling
/// this binary by its path. A hook devkit did not write is left alone.
fn install_hook(ws: &Workspace) -> Result<(), String> {
    let dir = devkit_core::git::git(&ws.root, &["rev-parse", "--git-path", "hooks"])?;
    let dir = ws.root.join(dir.trim());
    let path = dir.join("commit-msg");
    if let Ok(existing) = std::fs::read_to_string(&path)
        && !existing.contains(HOOK_MARK)
    {
        return Err(format!(
            "{} exists and was not written by devkit; add this line to it: devkit hook commit-msg \"$1\"",
            path.display()
        ));
    }
    let exe = std::env::current_exe().map_err(|e| format!("cannot find the devkit binary: {e}"))?;
    let exe = exe.to_string_lossy().replace('\\', "/");
    let script = format!(
        "#!/bin/sh\n{HOOK_MARK} (GIT-003); `devkit hook install` rewrites it.\nexec \"{exe}\" hook commit-msg \"$1\"\n"
    );
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::fs::write(&path, script).map_err(|e| format!("{}: {e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!("Installed {}", path.display());
    Ok(())
}

/// WEB-001: serves until stopped, on the first free port from the
/// configured one, and always prints the address.
fn serve(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    port: Option<u16>,
    no_open: bool,
) -> Result<(), String> {
    let (server, cfg) = bind_web(ws, scope, port)?;
    let url = server.url();
    println!("devkit board: {url}  (Ctrl+C stops it)");
    if cfg.auto_open_browser && !no_open {
        let _ = open_browser(&url);
    }
    server.run();
    Ok(())
}

fn bind_web(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    port: Option<u16>,
) -> Result<(devkit_web::Server, BacklogConfig), String> {
    let sys = scope.unwrap_or(&ws.config.systems[0]);
    let cfg = config(ws, sys)?;
    let server = devkit_web::bind(
        &ws.root,
        port.unwrap_or(cfg.default_port),
        Some(sys.name.clone()),
    )?;
    Ok((server, cfg))
}

/// TUI-001, TUI-011: the terminal board; with `web` (port, open) it also
/// serves the web board on a thread that ends with the process.
fn tui(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    web: Option<(Option<u16>, bool)>,
) -> Result<(), String> {
    devkit_tui::need_terminal()?;
    let mut url = None;
    if let Some((port, open)) = web {
        let (server, _) = bind_web(ws, scope, port)?;
        let u = server.url();
        std::thread::spawn(move || server.run());
        if open {
            let _ = open_browser(&u);
        }
        url = Some(u);
    }
    devkit_tui::run(&ws.root, scope.map(|s| s.name.as_str()), url.as_deref())
}

fn open_browser(url: &str) -> std::io::Result<std::process::Child> {
    use std::process::Command;
    if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    }
}

/// IDS-001
fn next(ws: &Workspace, sys: &SystemDecl, a: &NextArgs) -> Result<(), String> {
    let kind = match a.kind.to_lowercase().as_str() {
        "task" | "ticket" => Kind::Ticket,
        "adr" => Kind::Adr,
        "req" | "requirement" => Kind::Requirement,
        other => {
            return Err(format!(
                "unknown kind `{other}`; use task, adr or req <CODE>"
            ));
        }
    };
    let id = devkit_core::renumber::next_id(ws, &sys.name, kind, a.code.as_deref())?;
    println!("{id}");
    Ok(())
}

/// IDS-003, IDS-004
/// MIGR-004: applies every migration of this binary, or prints the diff.
fn migrate(ws: &Workspace, dry_run: bool) -> Result<(), String> {
    use devkit_core::migrate;
    let plan = migrate::plan(ws, migrate::MIGRATIONS)?;
    if plan.changes.is_empty() {
        println!("Nothing to migrate; schema {} is current", ws.config.schema);
    } else if dry_run {
        print!("{}", plan.diff());
    } else {
        let committed = migrate::apply(ws, &plan)?;
        println!(
            "Migrated {} file(s): {}{}",
            plan.changes.len(),
            plan.applied.join(", "),
            if committed { "; committed" } else { "" }
        );
    }
    Ok(())
}

fn renumber(ws: &Workspace, scope: Option<&SystemDecl>, a: &RenumberArgs) -> Result<(), String> {
    let item = find(ws, scope, &a.reference, None)?;
    let n = ws
        .items
        .iter()
        .position(|i| std::ptr::eq(i, item))
        .expect("find returns an item of the workspace");
    let rewrite: Vec<std::path::PathBuf> = a
        .rewrite
        .iter()
        .map(|p| p.replace('\\', "/").into())
        .collect();
    let plan = devkit_core::renumber::plan(ws, n, &rewrite)?;
    ws.write_all(&plan.changes)
        .map_err(|e| format!("renumbering {}: {e}; nothing written", plan.old))?;
    let mut s = format!("Renumbered {} to {}\n", plan.old, plan.new);
    if let Some((from, to)) = &plan.moved {
        s += &format!("  moved {} to {}\n", slash(from), slash(to));
    }
    for p in &plan.updated {
        s += &format!("  updated {}\n", slash(p));
    }
    if !plan.ambiguous.is_empty() {
        s += &format!(
            "{} is shared, so these references were left unchanged; change the ones meaning this item to {}:\n",
            plan.old, plan.new
        );
        for (p, line) in &plan.ambiguous {
            s += &format!("  {}:{line}\n", slash(p));
        }
    }
    print!("{s}");
    Ok(())
}

fn names(ws: &Workspace) -> String {
    let n: Vec<_> = ws.config.systems.iter().map(|s| s.name.as_str()).collect();
    n.join(", ")
}

fn no_system(ws: &Workspace) -> String {
    format!(
        "the working directory is in no system; pass --system or write the ID as system:ID (systems: {})",
        names(ws)
    )
}

fn config(ws: &Workspace, sys: &SystemDecl) -> Result<BacklogConfig, String> {
    ws.backlog_config(sys).map_err(|e| e.to_string())
}

/// The item `reference` names: `system:ID` anywhere, otherwise `ID` in the
/// scoped system, or in every system when there is none; only items of
/// `kind` when given, otherwise any item, and design documents and test
/// files by their path.
fn find<'a>(
    ws: &'a Workspace,
    scope: Option<&SystemDecl>,
    reference: &str,
    kind: Option<Kind>,
) -> Result<&'a Item, String> {
    let what = kind.map_or("item", Kind::name);
    let (systems, id): (Vec<&SystemDecl>, &str) = match reference.split_once(':') {
        Some((s, id)) => (
            vec![ws.system(s.trim()).ok_or_else(|| {
                format!(
                    "unknown system `{s}` in {reference}; systems: {}",
                    names(ws)
                )
            })?],
            id,
        ),
        None => (
            scope.map_or_else(|| ws.config.systems.iter().collect(), |s| vec![s]),
            reference,
        ),
    };
    let mut found = Vec::new();
    for sys in systems {
        // `3` is TASK-3 for tickets; anything else tries `0006` as written first.
        let ticket_id = config(ws, sys)?.ticket_id(id);
        let tries = if kind == Some(Kind::Ticket) {
            vec![ticket_id]
        } else {
            vec![id.to_string(), ticket_id]
        };
        for id in tries {
            match ws.resolve(&sys.name, &id) {
                Resolution::Found(i) => found.push(i),
                Resolution::Ambiguous(v) => found.extend(v),
                _ => continue,
            }
            break;
        }
    }
    if kind.is_none() && found.is_empty() {
        let path = reference.trim().replace('\\', "/");
        found.extend(ws.items.iter().filter(|i| slash(&i.path) == path));
    }
    found.retain(|i| kind.is_none_or(|k| i.kind == k));
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("no {what} {reference}")),
        many => {
            let at: Vec<_> = many
                .iter()
                .map(|i| format!("{}:{} ({})", i.system, i.id, slash(&i.path)))
                .collect();
            Err(format!(
                "{reference} names several {what}s: {}; give system:ID or the file path, or renumber the duplicate",
                at.join(", ")
            ))
        }
    }
}

fn load(ws: &Workspace, item: &Item) -> Result<(String, TicketDoc), String> {
    let src = std::fs::read_to_string(ws.root.join(&item.path))
        .map_err(|e| format!("{}: cannot read: {e}", slash(&item.path)))?;
    let doc = TicketDoc::parse(&src);
    Ok((src, doc))
}

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

// ---- reading ----

/// A ticket's summary from its discovered fields, so listing reads no file.
fn summary(item: &Item) -> Json {
    let t = item.ticket.clone().unwrap_or_default();
    json!({
        "system": item.system,
        "id": item.id,
        "title": item.title,
        "status": t.status,
        "location": match item.location {
            Location::Active => "active",
            Location::Completed => "completed",
            Location::Archived => "archived",
        },
        "path": slash(&item.path),
        "labels": t.labels,
        "assignee": t.assignee,
        "milestone": t.milestone,
        "dependencies": t.dependencies,
        "priority": t.priority,
        "created_date": t.created_date,
        "updated_date": t.updated_date,
        "ac_done": t.ac_done,
        "ac_total": t.ac_total,
    })
}

fn detail(item: &Item, doc: &TicketDoc) -> Json {
    let body = doc.body();
    let items = |c| {
        body.checklist(c)
            .iter()
            .map(|i| json!({"index": i.index, "checked": i.checked, "text": i.text}))
            .collect::<Vec<_>>()
    };
    let mut j = summary(item);
    let m = j.as_object_mut().expect("summary is an object");
    for (k, s) in [
        ("description", Section::Description),
        ("plan", Section::Plan),
        ("notes", Section::Notes),
        ("final_summary", Section::FinalSummary),
    ] {
        m.insert(k.into(), json!(body.section(s)));
    }
    m.insert(
        "acceptance_criteria".into(),
        json!(items(Checklist::AcceptanceCriteria)),
    );
    m.insert(
        "definition_of_done".into(),
        json!(items(Checklist::DefinitionOfDone)),
    );
    j
}

fn view(ws: &Workspace, scope: Option<&SystemDecl>, id: &str, out: &Out) -> Result<(), String> {
    let item = find(ws, scope, id, Some(Kind::Ticket))?;
    let (_, doc) = load(ws, item)?;
    let t = detail(item, &doc);
    if out.json {
        return print_json(&json!({"schema": SCHEMA, "kind": "task", "task": t}));
    }
    let str_of = |k: &str| t[k].as_str().unwrap_or_default().to_string();
    let list_of = |k: &str| {
        let v: Vec<_> = t[k]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_str)
            .collect();
        v.join(", ")
    };
    let mut s = format!(
        "File: {}\n\nTask {} - {}\n{}\n\n",
        str_of("path"),
        str_of("id"),
        str_of("title"),
        RULE.replace('-', "=")
    );
    for (label, value) in [
        ("System", str_of("system")),
        ("Status", str_of("status")),
        ("Priority", str_of("priority")),
        ("Assignee", list_of("assignee")),
        ("Labels", list_of("labels")),
        ("Milestone", str_of("milestone")),
        ("Dependencies", list_of("dependencies")),
        ("Created", str_of("created_date")),
        ("Updated", str_of("updated_date")),
    ] {
        if !value.is_empty() {
            s += &format!("{label}: {value}\n");
        }
    }
    let checklist = |k: &str| {
        let lines: Vec<_> = t[k]
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| {
                let mark = if i["checked"] == true { "x" } else { " " };
                format!(
                    "- [{mark}] #{} {}",
                    i["index"],
                    i["text"].as_str().unwrap_or_default()
                )
            })
            .collect();
        lines.join("\n")
    };
    for (label, text) in [
        ("Description", str_of("description")),
        ("Acceptance Criteria", checklist("acceptance_criteria")),
        ("Definition of Done", checklist("definition_of_done")),
        ("Implementation Plan", str_of("plan")),
        ("Implementation Notes", str_of("notes")),
        ("Final Summary", str_of("final_summary")),
    ] {
        if !text.is_empty() {
            s += &format!("\n{label}:\n{RULE}\n{text}\n");
        }
    }
    print!("{s}");
    Ok(())
}

fn list(ws: &Workspace, scope: Option<&SystemDecl>, a: &ListArgs) -> Result<(), String> {
    let systems: Vec<&SystemDecl> =
        scope.map_or_else(|| ws.config.systems.iter().collect(), |s| vec![s]);
    let mut statuses: Vec<String> = Vec::new();
    let mut rows = Vec::new();
    for sys in &systems {
        let cfg = config(ws, sys)?;
        for st in cfg.statuses {
            if !statuses.contains(&st) {
                statuses.push(st);
            }
        }
        for item in ws.items_of(&sys.name) {
            if item.kind == Kind::Ticket && item.location == Location::Active {
                let t = item.ticket.as_ref().expect("tickets carry their fields");
                if keep(t, a) {
                    rows.push((item, t));
                }
            }
        }
    }
    rows.sort_by_key(|(i, _)| (&i.system, number(&i.id)));
    if a.out.json {
        let tasks: Vec<Json> = rows.iter().map(|(i, _)| summary(i)).collect();
        return print_json(&json!({"schema": SCHEMA, "kind": "task-list", "tasks": tasks}));
    }
    for (_, t) in &rows {
        if let Some(st) = &t.status
            && !statuses.contains(st)
        {
            statuses.push(st.clone());
        }
    }
    let qualify = systems.len() > 1;
    let mut groups = Vec::new();
    for st in &statuses {
        let mut s = format!("{st}:\n");
        let mut any = false;
        for (i, t) in rows.iter().filter(|(_, t)| t.status.as_ref() == Some(st)) {
            any = true;
            if let Some(p) = &t.priority {
                s += &format!("  [{}] ", p.to_uppercase());
            } else {
                s += "  ";
            }
            if qualify {
                s += &format!("{}:", i.system);
            }
            s += &format!("{} - {}", i.id, i.title);
            if t.ac_total > 0 {
                s += &format!(" (ac: {}/{})", t.ac_done, t.ac_total);
            }
            s.push('\n');
        }
        if any {
            groups.push(s);
        }
    }
    print!("{}", groups.join("\n"));
    Ok(())
}

fn keep(t: &TicketFields, a: &ListArgs) -> bool {
    let eq = |x: &str, y: &str| {
        x.trim_start_matches('@')
            .eq_ignore_ascii_case(y.trim().trim_start_matches('@'))
    };
    let has = |l: &[String], v: &str| l.iter().any(|x| eq(x, v));
    (a.status.is_empty()
        || a.status
            .iter()
            .any(|s| t.status.as_deref().is_some_and(|x| eq(x, s))))
        && a.labels.iter().all(|l| has(&t.labels, l))
        && a.milestone
            .as_deref()
            .is_none_or(|m| t.milestone.as_deref().is_some_and(|x| eq(x, m)))
        && a.assignee.as_deref().is_none_or(|p| has(&t.assignee, p))
}

/// The number after the last `-`, for ordering `TASK-2` before `TASK-10`.
fn number(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(u64::MAX)
}

fn print_json(j: &Json) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(j).map_err(|e| e.to_string())?
    );
    Ok(())
}

// ---- writing ----

impl Fields {
    /// The flags as a core ticket edit.
    fn edit(&self) -> TicketEdit {
        TicketEdit {
            description: self.description.clone(),
            status: self.status.clone(),
            labels: self.labels.clone(),
            assignee: self.assignee.clone(),
            milestone: self.milestone.clone(),
            priority: self.priority.clone(),
            dependencies: self.deps.clone(),
            plan: self.plan.clone(),
            notes: self.notes.clone(),
            final_summary: self.final_summary.clone(),
            add_ac: self.ac.clone(),
            ..TicketEdit::default()
        }
    }
}

fn create(ws: &Workspace, sys: &SystemDecl, a: &CreateArgs) -> Result<(), String> {
    let edit = TicketEdit {
        title: Some(a.title.clone()),
        ..a.fields.edit()
    };
    let (id, path, text) =
        tickets::create(ws, sys, &edit).map_err(|e| format!("{e}; nothing written"))?;
    let change = Change {
        path: path.clone(),
        expected: None,
        text: Some(text),
    };
    let saved = tickets::save(ws, sys, &[change], &format!("create {id}"), &id)
        .map_err(|e| format!("creating {id}: {e}; nothing written"))?;
    println!("Created {id} ({})", slash(&path));
    report(&saved);
    Ok(())
}

/// CLI-010: says what `tickets::save` committed; a refused commit is a
/// warning, not an error, because the files are written.
fn report(saved: &tickets::Saved) {
    if let Some(subject) = &saved.committed {
        println!("Committed: {subject}");
    }
    if let Some(warning) = &saved.warning {
        eprintln!("warning: {warning}");
    }
}

/// CLI-007
fn archive(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    id: &str,
    archived: bool,
) -> Result<(), String> {
    if scope.is_none() && !id.contains(':') {
        return Err(no_system(ws));
    }
    let item = find(ws, scope, id, Some(Kind::Ticket))?;
    let sys = ws
        .system(&item.system)
        .expect("items belong to declared systems");
    let ctx = |e: String| format!("{} ({}): {e}; nothing written", item.id, slash(&item.path));
    let (to, changes) = tickets::archive(ws, sys, item, archived).map_err(ctx)?;
    let what = format!(
        "{} {}",
        if archived { "archive" } else { "unarchive" },
        item.id
    );
    let saved =
        tickets::save(ws, sys, &changes, &what, &item.id).map_err(|e| ctx(e.to_string()))?;
    let verb = if archived { "Archived" } else { "Unarchived" };
    println!("{verb} {} ({})", item.id, slash(&to));
    report(&saved);
    Ok(())
}

fn edit(ws: &Workspace, scope: Option<&SystemDecl>, a: &EditArgs) -> Result<(), String> {
    if scope.is_none() && !a.id.contains(':') {
        return Err(no_system(ws));
    }
    let item = find(ws, scope, &a.id, Some(Kind::Ticket))?;
    let sys = ws
        .system(&item.system)
        .expect("items belong to declared systems");
    let ctx = |e: String| format!("{} ({}): {e}; nothing written", item.id, slash(&item.path));
    let (src, _) = load(ws, item)?;
    let edit = TicketEdit {
        title: a.title.clone(),
        add_labels: a.add_label.clone(),
        remove_labels: a.remove_label.clone(),
        append_notes: a.append_notes.clone(),
        check_ac: a.check_ac.clone(),
        uncheck_ac: a.uncheck_ac.clone(),
        remove_ac: a.remove_ac.clone(),
        ..a.fields.edit()
    };
    let text = tickets::edit(ws, sys, &src, &edit).map_err(ctx)?;
    let change = Change {
        path: item.path.clone(),
        expected: Some(src),
        text: Some(text),
    };
    let what = format!("update {}", item.id);
    let saved =
        tickets::save(ws, sys, &[change], &what, &item.id).map_err(|e| ctx(e.to_string()))?;
    println!("Updated {} ({})", item.id, slash(&item.path));
    report(&saved);
    Ok(())
}
