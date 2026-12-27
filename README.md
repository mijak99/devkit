# devkit

devkit keeps a project's tickets, specs, architecture decisions (ADRs) and design documents as Markdown files in the git repository, next to the code, and knows how they relate to each other and to the commits.

It is for developers, alone or in small teams, who build software together with AI coding agents. An agent works better when it can read what to build and why, and a person needs to see afterwards what was done and whether it matches. When tickets live in one tool, specs in another and decisions in a chat, both are guesswork. With devkit it is all in the repository: agents and people read and change the same files, every change is in git, and `devkit check` reports references that no longer hold.

**The specs describe the product, not the ticket.** Many spec-driven workflows write a spec and a plan for each piece of work and leave them behind when it is done. devkit, like [OpenSpec](https://github.com/Fission-AI/OpenSpec), takes the whole system's view: each change updates one lasting set of specs and design documents, which describe the system as it is, while the ticket, the ADRs and git keep how and why it got there. After a hundred tickets you have current documentation, not a hundred old plans.

devkit is one program with a command line, a web board and a terminal board. It needs no server or account, and it reads and writes the ticket format of [Backlog.md](https://github.com/MrLesk/Backlog.md).

## How work flows

```mermaid
flowchart LR
  ticket[Ticket] --> triage[Triage] --> spec[Spec] --> design[Design + ADR] --> code[Code + tests] --> review[Review] --> release[Release]
```

1. **Ticket.** Someone writes down what is needed.
2. **Triage** gives it a class (`feat`, `fix`, `docs`, ...) and decides which of the next steps it needs. A small fix goes straight to code.
3. **Spec.** What the system shall do, as requirements with IDs such as `AUTH-003`.
4. **Design and ADR.** How it does it, and why that way, when the structure changes.
5. **Code and tests.** Tests name the requirements they verify.
6. **Review** against the ticket, the spec and the design. A person sets the ticket to Done.
7. **Release.** A git tag, with notes made from the tickets it ships.

You can do each step by hand or let an agent do it: devkit comes with the workflow as [agent skills](#agent-skills), which stop and ask you when a decision is risky or unclear.

The steps are linked by the files and commits themselves. A commit names its ticket, requirements and decisions in trailers:

```
feat(auth): lock accounts after failed logins

Task: TASK-12
Req: AUTH-003
ADR: 0009
```

From these, and the references in the documents and tests, devkit can answer which tests verify a requirement, why a component looks as it does, or what a release contains.

## Features

- **Tickets**: create, edit, search and archive them, with acceptance criteria, dependencies, milestones and planned releases.
- **Specs, ADRs and design documents**: plain Markdown; devkit gives out the next free ID, and renumbers with all references.
- **Trace and matrix**: `devkit trace AUTH-003` follows an item's relations, `devkit matrix requirement test` shows what is covered and what is not.
- **Check**: finds dangling references, duplicate IDs, edited decisions, requirements without tests and more, locally or in CI.
- **Releases**: plan one, compare the plan with the commits, and tag it with its notes.
- **Boards**: `devkit serve` opens a web board with planning, search, item pages and relationship graphs; `devkit tui` is a board in the terminal.
- **Agent skills**: the workflow and a usage guide for Claude Code, Codex, Cursor, GitHub Copilot, Gemini CLI and OpenCode.
- **Several systems in one repository**: each with its own tickets, documents and releases.

## Install

One command installs the latest release for your user, without administrator rights (from release 0.3.0; earlier releases have no binaries).

macOS and Linux, to `~/.local/bin`:

```sh
curl -fsSL https://github.com/mijak99/devkit/releases/latest/download/install.sh | sh
```

Windows, in PowerShell, to `%LOCALAPPDATA%\Programs\devkit`, which it adds to your `PATH`:

```powershell
irm https://github.com/mijak99/devkit/releases/latest/download/install.ps1 | iex
```

Run it again to upgrade (see [Upgrading](#upgrading)). It checks the download against the release's checksum, and replaces an installed devkit only when the new one runs. To choose a version, set `DEVKIT_VERSION`: `curl ... | DEVKIT_VERSION=0.3.0 sh`, or `$env:DEVKIT_VERSION = '0.3.0'` before the PowerShell command (it holds until you close that window). To read the scripts first: [install.sh](install/install.sh), [install.ps1](install/install.ps1).

**Or download** the archive for your platform from [Releases](https://github.com/mijak99/devkit/releases), unpack it and put `devkit` (`devkit.exe`) in a folder on your `PATH`:

| Platform | Archive |
|---|---|
| Windows | `devkit-<version>-x86_64-pc-windows-msvc.zip` |
| Linux (x86_64) | `devkit-<version>-x86_64-unknown-linux-musl.tar.gz` |
| macOS, Apple silicon | `devkit-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `devkit-<version>-x86_64-apple-darwin.tar.gz` |

`SHA256SUMS` holds their checksums. With the [GitHub CLI](https://cli.github.com), `gh attestation verify <file> --repo mijak99/devkit` checks that this repository's release workflow built an archive or install script. The binaries are not signed, so Windows and macOS may warn about them; on macOS, `xattr -d com.apple.quarantine devkit` lifts the block.

**Or build it**, with Rust and a C compiler (see [Build](#build)):

```sh
cargo install --git https://github.com/mijak99/devkit devkit-cli
```

devkit also needs `git` on the `PATH`.

## Upgrading

Read the notes of the [releases](https://github.com/mijak99/devkit/releases) since yours first. devkit does not look for new versions itself.

On each machine:

1. Stop any running `devkit serve` and `devkit tui`.
2. Run the [install command](#install) again, or repeat the download or build you used.
3. If you used `cargo install` before and now use the install command, remove the old binary with `cargo uninstall devkit-cli`; it may come first on your `PATH`.
4. Open a new terminal and check that `devkit --version` shows the new version.
5. Run `devkit skills install` to update your agent skills. It skips and names skills you have edited. If you have the older `devkit` or `flow@ai-skills` plugin in Claude Code, disable it.
6. If the binary is now in another folder, run `devkit hook install` in each clone that uses the commit hook. The hook holds the path of the binary that installed it, and rejects every commit when that is gone.

In each repository, one person does this, with their other changes committed, and the others pull:

1. Run `devkit init` to update devkit's block in `AGENTS.md` and `CLAUDE.md`. It creates these files if they are missing, may add `.devkit/` to your `.gitignore`, and leaves your configuration and other text as they are.
2. If `statuses` in `backlog/config.yml` has no `Review`, add it as shown under [Agent skills](#agent-skills); `init` does not change an existing repository's statuses.
3. If the skills are installed in the repository, run `devkit skills install --project`.
4. Commit what these changed.
5. Run `devkit migrate --dry-run` to see whether the file formats have changed, then `devkit migrate` to update the files and commit them. Let everyone upgrade devkit first: an older one refuses to write to a migrated repository.
6. Run `devkit check`.

## Quick start

In your own git repository:

```sh
devkit init                # writes devkit.toml, backlog/config.yml and a pointer for agents in AGENTS.md and CLAUDE.md
devkit hook install        # checks the references in commit messages
devkit skills install      # the workflow, for your coding agent
devkit task create "Lock accounts after failed logins" --ac "Five failed logins lock the account"
devkit task list
devkit serve               # the web board; Ctrl+C stops it
```

`devkit init` adds devkit's cache folder, `.devkit/`, to your `.gitignore`. If the repository has none, create one with that line before you commit.

Then ask your agent to "deliver TASK-1", or do it yourself: `devkit task edit 1 -s "In Progress"`, commit with a `Task: TASK-1` trailer, and see `devkit trace TASK-1` list the commit. `devkit --help` shows all commands, and `devkit instructions` explains them.

## Agent skills

```sh
devkit skills install             # for you, in every repository
devkit skills install --project   # in this repository, to commit for a team or cloud agents
```

This writes the skills to `.claude/skills/` (Claude Code) and `.agents/skills/` (Codex, Cursor, GitHub Copilot, Gemini CLI, OpenCode). Run it again after upgrading devkit. With `--project`, commit the `.devkit-skill` files too: they tell devkit which files it wrote. Skills you have edited are skipped; `--force` replaces them. If you have the older `flow@ai-skills` plugin in Claude Code, disable it, or both sets show up.

The workflow hands tickets over in a `Review` status. `devkit init` sets it up in a new repository. In one that already had a `devkit.toml` or a `backlog/config.yml`, add it to `backlog/config.yml` yourself, creating the file if needed:

```yaml
statuses: ["To Do", "In Progress", "Review", "Done"]
```

## Configuration

`devkit.toml` at the repository root; `devkit init` creates a minimal one. Unknown keys are errors.

```toml
schema = 1                    # required
profile = "flow@1"            # optional: the workflow profile

[[system]]                    # at least one; one per independently released thing
name = "app"                  # letters, digits, - and _
path = "."                    # relative to the repository root
tag = "v{version}"            # release tag pattern; omit for an unreleased system
tests = ["tests", "src/**/*.test.ts"]
# backlog = "backlog"         # item locations, relative to `path`; `..` allowed,
# specs   = "docs/specs"      # but never outside the repository. Two systems
# adr     = "docs/adr"        # cannot keep the same kind of item in one folder.
# design  = "docs/design"

[check]
adr_baseline = "44f5081"      # ADR edits up to this git revision are not checked
# end_state_words = ["now", "previously"]   # replaces the default list

# [[relation]]                # adds a relation type, or replaces a default one of that name
# name = "tests"
# reverse = "tested by"
# from = ["ticket"]
# to = ["requirement"]        # kinds: ticket, draft, milestone, requirement, adr, design, commit, test, any
```

**`tests`** lists the test files `devkit check` searches for requirement IDs. A requirement with no test naming it gets `CHECK-007`.

- Patterns are relative to the system's `path`, use `/`, and are not searched for: `tests` means the folder `<path>/tests` and nothing else, and does not match a `tests` folder deeper down.
- `*` matches within one path segment, `**` across segments (`**/*.test.ts` is every such file under `path`; a `**` does not enter a folder named `.git`, `.devkit`, `node_modules` or `target`, at any depth; write the path out, as in `node_modules/**/*.test.ts`, to include one). A pattern that names a folder includes every file below it.
- The default is `["tests"]`. Tests that sit next to the source, or in `__tests__`, need a pattern of their own, such as `src/**/*.test.ts`.
- A test names a requirement by writing its ID as a separate word: `TEAM-010`, `TEAM-010:` or `// TEAM-010` count, but `TEAM-010_frame_box` and `test_TEAM-010` do not. A test file only resolves IDs of its own system; write `other-system:TEAM-010` to name another's.

## Working on several branches

`devkit task create`, `next` and `renumber` skip every ticket and ADR number committed on a local or remote-tracking branch. Two people can still get the same number when neither has fetched the other's work, and requirement IDs are read from the working tree only. To keep that cheap:

- Push new tickets early, and run `git fetch` before creating one. devkit never fetches by itself.
- Run `devkit check` in CI on the merge result, with the full history, and require branches to be up to date before merging. It reports two items with the same ID.
- When your number is taken on `main`, run `devkit renumber <ID>` on your branch **before** merging. Only your item has the ID there, so every reference is rewritten. After the merge devkit cannot tell the references apart and lists them for you.

## Documentation

- What devkit does, as requirements: [docs/specs](docs/specs)
- How it is built: [docs/design/architecture.md](docs/design/architecture.md)
- Why: [docs/adr](docs/adr)
- The work on devkit itself: `backlog/`

## Build

Needs Rust 1.88 or newer (`rustup update stable`), a C compiler for the bundled SQLite (Visual Studio Build Tools on Windows, `build-essential` on Linux, Xcode tools on macOS), and git.

```sh
cargo build --release            # target/release/devkit
cargo install --path crates/devkit-cli   # devkit on PATH (~/.cargo/bin)
```

Reinstall after changing the code; the installed binary does not follow the source.

## CI locally

CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) runs these steps on every push. To catch a failure before it gets there, run them yourself first:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo run -q -p devkit-cli -- check
```

`devkit check` exits non-zero on errors; warnings (requirements without tests) do not fail it. The timing test for 5,000 tickets is skipped by default: `cargo test --release -p devkit-cli -- --ignored`.

To run the workflow file itself in a Linux container, use [act](https://github.com/nektos/act) with Docker: `act push`.

## Releasing

A release is a git tag on `main`; devkit makes it from a plan (`backlog/releases/<version>.md`). Every step also works from the web board, under **Planning** and **Releases**, except the version bump and the pushes. With `1.2.0` as the version:

1. **Plan it.** `devkit release plan devkit 1.2.0 --title "Goal" --notes "Draft notes"`, and put tickets in it with `devkit task edit <id> --release 1.2.0`.
2. **Finish the tickets.** `devkit release notes devkit 1.2.0` shows what is ready, not finished or not planned. Set finished tickets to Done first: making the release takes the unfinished ones out of it, and adds the Done ones it ships that nobody planned.
3. **Write the notes.** The plan's notes become the tag's message, instead of the generated list of tickets that `devkit release notes devkit` prints. `release plan ... --notes` replaces them.
4. **Bump the version** in `Cargo.toml`, run the checks above, which also update `Cargo.lock`, and commit it all.
5. **Push `main`** and wait for CI to pass.
6. **Make the release** with everything committed: `devkit release create devkit 1.2.0`. It tags `HEAD` and then commits the tickets it changed, if any. It pushes nothing.
7. **Push both:** `git push origin main v1.2.0`. The tag starts [release.yml](.github/workflows/release.yml), which tests and builds devkit for each platform and then publishes the GitHub release, with the tag's message, the archives, the [install scripts](docs/design/install.md) and their checksums. If one platform fails, nothing is published. Last, it installs the published release with the commands under [Install](#install); if that fails, the release is out but its installation is broken.

To try the builds without publishing, for instance before step 6, run `gh workflow run release.yml` once `main` is pushed; the archives are on the run's page.

A tag can be deleted and made again until it is pushed. After that, make a new release instead.

## License

[MIT](LICENSE)
