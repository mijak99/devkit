# devkit

In-repo tickets, specs, ADRs, design docs and releases as markdown, with a traceability graph between them. Single Rust binary: CLI plus local web UI. Reads and writes Backlog.md's ticket format.

- What it does: [docs/specs](docs/specs)
- How it is built: [docs/design/architecture.md](docs/design/architecture.md)
- Why: [docs/adr](docs/adr)
- Work: `backlog/` (milestone `m-1` is the MVP)

Workflow: the `flow` plugin in `mijak99/ai-skills`.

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
