# devkit

In-repo tickets, specs, ADRs, design docs and releases as markdown, with a traceability graph between them. Single Rust binary: CLI plus local web UI. Reads and writes Backlog.md's ticket format.

- What it does: [docs/specs](docs/specs)
- How it is built: [docs/design/architecture.md](docs/design/architecture.md)
- Why: [docs/adr](docs/adr)
- Work: `backlog/` (milestone `m-1` is the MVP)

## Agent skills

devkit comes with a usage guide and the flow workflow (triage, spec, design, ADR, deliver, review) as agent skills:

```sh
devkit skills install             # for you, in every repository
devkit skills install --project   # in this repository, to commit for a team or cloud agents
```

This writes them to `.claude/skills/` (Claude Code) and `.agents/skills/` (Codex, Cursor, GitHub Copilot, Gemini CLI, OpenCode). Run it again after upgrading devkit. With `--project`, commit the `.devkit-skill` files too: they tell devkit which files it wrote. Skills you have edited are skipped; `--force` replaces them. The workflow hands tickets over in a `Review` status, so list one under `statuses` in `backlog/config.yml`:

```yaml
statuses: ["To Do", "In Progress", "Review", "Done"]
```

Then ask your agent to deliver a ticket, such as "deliver TASK-12". If you have the older `flow@ai-skills` plugin in Claude Code, disable it, or both sets show up.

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

## Build

Needs Rust 1.88 or newer (`rustup update stable`), a C compiler for the bundled SQLite (Visual Studio Build Tools on Windows, `build-essential` on Linux, Xcode tools on macOS), and git.

```sh
cargo build --release            # target/release/devkit
cargo install --path crates/devkit-cli   # devkit on PATH (~/.cargo/bin)
```

Reinstall after changing the code; the installed binary does not follow the source.

## CI locally

CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) runs these steps, and they are the definition of done, so run them before pushing:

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
7. **Push both:** `git push origin main v1.2.0`.

A tag can be deleted and made again until it is pushed. After that, make a new release instead.
