//! The devkit command line: Backlog.md's ticket commands over devkit-core.

use clap::{Args, Parser, Subcommand};
use devkit_core::Workspace;
use std::process::ExitCode;

mod adr;
mod agents;
mod common;
mod graph;
mod maintain;
mod milestone;
mod release;
mod search;
mod serve;
mod skills;
mod task;

use common::{find, names, no_system};
use maintain::{check, commit_msg, install_hook, migrate, next, renumber};
use serve::{serve, tui};
use task::{archive, create, edit, list, move_ticket, view};

/// Version of the `--json` output; see docs/schema/v1.json.
const SCHEMA: u32 = 1;
const NO_ROOT: &str =
    "no devkit.toml in this folder or any above it; run devkit inside a repository that has one";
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
    /// The ADRs with their status: `adr list`.
    #[command(subcommand)]
    Adr(adr::AdrCmd),
    /// Milestones: `milestone list`, `create` and `close`.
    #[command(subcommand)]
    Milestone(milestone::MilestoneCmd),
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
    /// Releases (git tags): list, notes, create, and composite releases.
    #[command(subcommand)]
    Release(release::ReleaseCmd),
    /// How to use devkit, for agents: the whole guide or one topic.
    Instructions {
        /// A section such as `commands`, `references` or `commits`.
        topic: Option<String>,
    },
    /// Point AGENTS.md and CLAUDE.md to `devkit instructions`.
    Init,
    /// The agent skills (devkit's usage and the flow workflow): `skills install`.
    #[command(subcommand)]
    Skills(skills::SkillsCmd),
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
    Create(Box<CreateArgs>),
    /// List active tickets grouped by status.
    List(ListArgs),
    /// Change a ticket; nothing is written if any change fails.
    Edit(Box<EditArgs>),
    /// Order a ticket on the board: put it before or after another ticket of its column.
    /// `task edit -s` moves it to another column.
    Move(MoveArgs),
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
    /// Put the ticket in a planned release (see `release plan`); `--release ""` clears it.
    #[arg(long)]
    release: Option<String>,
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
    /// Add a Definition of Done item (repeatable).
    #[arg(long)]
    dod: Vec<String>,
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
    #[arg(long, value_delimiter = ',')]
    check_dod: Vec<u32>,
    #[arg(long, value_delimiter = ',')]
    uncheck_dod: Vec<u32>,
    /// Delete Definition of Done items by number, as --remove-ac does.
    #[arg(long, value_delimiter = ',')]
    remove_dod: Vec<u32>,
}

#[derive(Args)]
#[command(group = clap::ArgGroup::new("place").required(true))]
struct MoveArgs {
    /// `3`, `TASK-3` or `system:TASK-3`.
    id: String,
    /// Put it directly above this ticket.
    #[arg(long, group = "place")]
    before: Option<String>,
    /// Put it directly below this ticket.
    #[arg(long, group = "place")]
    after: Option<String>,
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
        Cmd::Skills(skills::SkillsCmd::Install { project, force }) => {
            let root = Workspace::find_root(&cwd);
            if *project && root.is_none() {
                return Err(NO_ROOT.into());
            }
            return skills::install(root.as_deref().filter(|_| *project), *force);
        }
        _ => {}
    }
    let root = Workspace::find_root(&cwd).ok_or(NO_ROOT)?;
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
        Cmd::Adr(c) => return adr::run(&ws, scope, &c),
        Cmd::Milestone(c) => return milestone::run(&ws, scope, &c),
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
        Cmd::Instructions { .. } | Cmd::Init | Cmd::Skills(_) => {
            unreachable!("handled before opening")
        }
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
        Some(TaskCmd::Move(a)) => move_ticket(&ws, scope, &a),
        Some(TaskCmd::Archive { id }) => archive(&ws, scope, &id, true),
        Some(TaskCmd::Unarchive { id }) => archive(&ws, scope, &id, false),
    }
}
