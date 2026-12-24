# devkit

## Workflow

Work in this repo follows the `flow` plugin from `mijak99/ai-skills`. Use its skills instead of ad-hoc steps:

- `flow:deliver` to take a ticket in `backlog/tasks/` from triage to close.
- `flow:triage`, `flow:spec`, `flow:design` and `flow:adr` for the individual steps.

Outputs go to `docs/specs/`, `docs/design/` and `docs/adr/`, and every change is traced to a ticket.

devkit is being built as flow's tool backend and may replace parts of flow. When a flow convention is wrong or missing for this repo:

- Say so, and record the deviation as an ADR.
- Don't silently work around it.

Do not keep a list of ADRs in `docs/design/architecture.md`, though `flow:adr` and `flow:design` ask for one: link an ADR in the text it explains, and use `devkit adr list` ([ADR 0029](docs/adr/0029-no-hand-kept-adr-list.md)).

[ADR 0011](docs/adr/0011-tool-skill-with-tool-workflow-in-flow.md) currently keeps the workflow in flow, so moving workflow into devkit means superseding it.

## Branching

Until the MVP release (milestone `m-1`), features and tickets are committed directly on `main`. Spikes go on branches.

## Dogfooding

`backlog/` is in Backlog.md format, which devkit itself reads and writes. Keep hand edits within that format.

Manage tickets with the most recent devkit built from this repo, never `backlog` or an installed `devkit`: `cargo run -q -p devkit-cli -- task ...` (it rebuilds first, so it always runs the current code). While a `devkit serve` from `target/debug` runs, Windows locks that exe; set `CARGO_TARGET_DIR` to another directory for these commands instead of stopping the server.

`crates/devkit-core/tests/fixtures/backlog-md/` holds byte-exact golden data copied from Backlog.md. Never edit or reformat it.

## Checks

These are the definition of done, and CI runs the same steps:

```
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

You need Rust 1.88 or newer (edition 2024, let-chains). Files use LF line endings, which `.gitattributes` enforces.

<!-- devkit:begin -->
## devkit

This repository keeps tickets, specs and ADRs with devkit. Run `devkit instructions` for how to use it before running devkit or writing commit messages.
<!-- devkit:end -->
