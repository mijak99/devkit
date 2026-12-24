# Architecture
Specs: STORE, SYS, CLI, LINK, TRACE, CHECK, IDS, GIT, REL, MIGR, WEB, TUI, AGENT, GATE

## Context

devkit runs inside a git repository. Its inputs are markdown files written by people, agents (through the flow skills), Backlog.md and editors, plus git history and tags. Its outputs are the same markdown files and reports. It has no server-side state and no network dependency.

```mermaid
flowchart LR
  person[Person] --> cli[devkit CLI]
  agent[Agent via flow skills] --> cli
  person --> web[Browser]
  web <--> serve[devkit serve]
  person --> tui[devkit tui]
  cli --> core
  serve --> core
  tui --> core
  core <--> files[(Markdown + devkit.toml)]
  core --> git[(git: commits, tags)]
  core <--> index[(.devkit index)]
  backlog[Backlog.md] <--> files
```

## Components

One binary built from five crates, plus the agent plugin:

- **core**: configuration, systems, item parsing and lossless writing, relations, ID allocation, migrations, check rules, release computation. Every write goes through it. Ticket file handling: [ticket-files.md](ticket-files.md); systems, discovery and references: [workspace.md](workspace.md); relation types and collection: [relations.md](relations.md); check rules: [check.md](check.md); ID allocation and renumbering: [ids.md](ids.md); commit references, history and the hook: [commits.md](commits.md); releases: [releases.md](releases.md); schema and migrations: [migrations.md](migrations.md).
- **index**: SQLite cache of per-file parse results, and text for search; trace and matrix queries over the relations. Derived from files and git, never authoritative ([ADR 0006](../adr/0006-index-as-cache.md)): [index.md](index.md).
- **cli**: argument parsing and `--plain`/`--json` rendering over core: [cli.md](cli.md).
- **plugin**: the `devkit` Claude Code plugin; its skill and the `instructions` command share one source ([ADR 0011](../adr/0011-tool-skill-with-tool-workflow-in-flow.md)).
- **web**: local HTTP API over core, change notification to open pages, and the embedded single-page UI (board, planning, releases, item pages, search, configuration): [web.md](web.md).
- **tui**: the terminal board (view, search, edit, move and create tickets) over core, with no server: [tui.md](tui.md), [tui-ux.md](tui-ux.md).

## Data & state

- **Items**: ticket, requirement, ADR, design document, test file, release; plus commits as relation sources. An item is identified by system, kind and ID.
- **Ticket files**: Backlog.md format ([ADR 0002](../adr/0002-backlog-md-file-compatibility.md)). Parsed into a model that keeps the original bytes and spans, so an edit rewrites only the span it touches and unknown content stays as it was.
- **Requirements**: headings `### CAP-NNN: title` in `docs/specs/*.md`; the capability code comes from the file's frontmatter. One file holds many requirements.
- **Relations**: from ticket frontmatter, document header lines, commit trailers and test files ([ADR 0005](../adr/0005-ticket-relation-storage.md)). Relation types and their reverse names are a default table extended by configuration.
- **Systems**: declared in the root `devkit.toml`, each with configurable item locations; an item belongs to the system whose location for its kind holds it, other files to the deepest declared path containing them ([ADR 0004](../adr/0004-uniform-explicit-systems.md), [ADR 0013](../adr/0013-ownership-by-configured-location.md)).
- **Schema**: one integer in `devkit.toml`; migrations recognise old file shapes ([ADR 0007](../adr/0007-shape-detected-migrations.md)).

## Cross-cutting

- **Errors**: a command either completes all its writes or makes none; multi-file operations (renumber, migrate) write to temporary files and rename at the end.
- **Behaviour**: what happens when a ticket changes is decided in core and is the same in every UI; a setting configures the engine, and only settings that name one UI (the web server's port and browser opening) differ ([ADR 0023](../adr/0023-behaviour-belongs-to-the-engine.md)).
- **Concurrency**: writes check the file's content hash against the one read; a mismatch refuses the write.
- **Configuration**: `devkit.toml` for systems, relation types, schema and tag patterns; each system's Backlog.md `config.yml` for statuses, labels and ticket defaults.
- **Output contract**: the `--json` schema (`docs/schema/v1.json`) is versioned and changes only with a migration-style notice.

## Decisions

- [0001 Rust, single binary](../adr/0001-rust-single-binary.md)
- [0002 Backlog.md file compatibility](../adr/0002-backlog-md-file-compatibility.md)
- [0003 Commit references as git trailers](../adr/0003-commit-refs-as-trailers.md)
- [0004 Uniform, explicitly declared systems](../adr/0004-uniform-explicit-systems.md)
- [0005 Ticket relations in Backlog.md fields first](../adr/0005-ticket-relation-storage.md)
- [0006 The index is a disposable cache](../adr/0006-index-as-cache.md)
- [0007 Migrations recognise file shapes](../adr/0007-shape-detected-migrations.md)
- [0008 The web UI writes through the core](../adr/0008-web-writes-through-core.md) (superseded by 0017)
- [0009 CLI first, no MCP server](../adr/0009-cli-before-mcp.md)
- [0010 Duplicate IDs detected from files](../adr/0010-duplicates-detected-from-files.md)
- [0011 Usage skill ships with devkit; workflow stays in flow](../adr/0011-tool-skill-with-tool-workflow-in-flow.md)
- [0012 ID allocation reads files only](../adr/0012-id-allocation-from-files.md)
- [0013 Items belong to the system whose location holds them](../adr/0013-ownership-by-configured-location.md)
- [0014 Backlog.md compatibility covers files and flags, not output](../adr/0014-own-output-backlog-files-and-flags.md)
- [0015 Small blocking server, plain embedded UI, polled change detection](../adr/0015-web-stack.md)
- [0016 Board order stays in ticket ordinals, written sparingly](../adr/0016-board-order-in-ticket-ordinals.md)
- [0017 The web UI writes through the core; configuration has no CLI command](../adr/0017-web-writes-through-core-config-without-cli.md)
- [0021 Terminal UI: ratatui over crossterm, one thread, shared move logic in core](../adr/0021-terminal-ui-on-ratatui.md)
- [0022 The relationship graph is a model in core that each UI draws](../adr/0022-relationship-graph-model-in-core.md)
- [0023 Behaviour belongs to the engine; settings configure the engine; a UI only presents](../adr/0023-behaviour-belongs-to-the-engine.md)
- [0028 A release claims the unplanned tickets it ships](../adr/0028-a-release-claims-the-unplanned-tickets-it-ships.md)
