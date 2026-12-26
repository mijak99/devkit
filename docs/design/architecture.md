# Architecture
Specs: STORE, SYS, CLI, LINK, TRACE, CHECK, IDS, GIT, REL, MIGR, WEB, TUI, AGENT, GATE, INST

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

One Rust binary ([ADR 0001](../adr/0001-rust-single-binary.md)) built from five crates, plus the agent skills:

- **core**: configuration, systems, item parsing and lossless writing, relations, ID allocation, migrations, check rules, release computation. Every write goes through it. Ticket file handling: [ticket-files.md](ticket-files.md); systems, discovery and references: [workspace.md](workspace.md); relation types and collection: [relations.md](relations.md); check rules: [check.md](check.md); ID allocation and renumbering: [ids.md](ids.md); commit references, history and the hook: [commits.md](commits.md); releases: [releases.md](releases.md); schema and migrations: [migrations.md](migrations.md).
- **index**: SQLite cache of per-file parse results, and text for search; trace and matrix queries over the relations. Derived from files and git, never authoritative ([ADR 0006](../adr/0006-index-as-cache.md)): [index.md](index.md).
- **cli**: argument parsing and `--plain`/`--json` rendering over core. It is also the interface for agents: there is deliberately no MCP server ([ADR 0009](../adr/0009-cli-before-mcp.md)). Details: [cli.md](cli.md).
- **skills**: the usage guide and the flow workflow as agent skills, embedded in the binary and installed by it ([ADR 0030](../adr/0030-workflow-skills-ship-with-devkit.md)): [cli.md](cli.md#agent-guidance).
- **web**: local HTTP API over core, change notification to open pages, and the embedded single-page UI (board, planning, releases, item pages, search, configuration): [web.md](web.md).
- **tui**: the terminal board (view, search, edit, move and create tickets) over core, with no server: [tui.md](tui.md), [tui-ux.md](tui-ux.md).
- **install scripts**: put a released binary on a user's machine; published with each release, outside the binary: [install.md](install.md).

## Data & state

- **Items**: ticket, requirement, ADR, design document, test file, release; plus commits as relation sources. An item is identified by system, kind and ID.
- **Ticket files**: Backlog.md format ([ADR 0002](../adr/0002-backlog-md-file-compatibility.md)). Parsed into a model that keeps the original bytes and spans, so an edit rewrites only the span it touches and unknown content stays as it was.
- **Requirements**: headings `### CAP-NNN: title` in `docs/specs/*.md`; the capability code comes from the file's frontmatter. One file holds many requirements.
- **Relations**: from ticket frontmatter, document header lines, commit trailers and test files ([ADR 0005](../adr/0005-ticket-relation-storage.md)). Relation types and their reverse names are a default table extended by configuration.
- **Systems**: declared in the root `devkit.toml`, each with configurable item locations; an item belongs to the system whose location for its kind holds it, other files to the deepest declared path containing them ([ADR 0004](../adr/0004-uniform-explicit-systems.md), [ADR 0013](../adr/0013-ownership-by-configured-location.md)).
- **Schema**: one integer in `devkit.toml`; migrations recognise old file shapes ([ADR 0007](../adr/0007-shape-detected-migrations.md)).

## Cross-cutting

- **Errors**: a command either completes all its writes or makes none; multi-file operations (renumber, migrate) write to temporary files and rename at the end.
- **Behaviour**: what happens when a ticket changes is decided in core and is the same in every UI; a setting configures the engine, and only settings that name one UI (the web server's port and browser opening) differ ([ADR 0023](../adr/0023-behaviour-belongs-to-the-engine.md)). Every operation is in core and is meant to be offered by the command line, the web and the terminal board alike; [ADR 0033](../adr/0033-every-operation-in-core-and-offered-by-every-ui.md) lists the exceptions.
- **Concurrency**: writes check the file's content hash against the one read; a mismatch refuses the write.
- **Configuration**: `devkit.toml` for systems, relation types, schema and tag patterns; each system's Backlog.md `config.yml` for statuses, labels and ticket defaults.
- **Output contract**: the `--json` schema (`docs/schema/v1.json`) is versioned and changes only with a migration-style notice.
