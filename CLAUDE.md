# devkit

## Workflow

Work in this repo follows the flow skills in `skills/`, installed with `devkit skills install`. Use them instead of ad-hoc steps:

- `flow-deliver` to take a ticket in `backlog/tasks/` from triage to close.
- `flow-triage`, `flow-spec`, `flow-design`, `flow-adr` and `flow-review` for the individual steps.

Outputs go to `docs/specs/`, `docs/design/` and `docs/adr/`, and every change is traced to a ticket.

The skills are part of devkit ([ADR 0030](docs/adr/0030-workflow-skills-ship-with-devkit.md)). When a flow convention is wrong or missing:

- Say so, and change the skill together with the code that relies on it. Record it as an ADR when it is a decision.
- Don't silently work around it.

Link an ADR in the text it explains, and use `devkit adr list` ([ADR 0029](docs/adr/0029-no-hand-kept-adr-list.md)).

## Branching

Until the MVP release (milestone `m-1`), features and tickets are committed directly on `main`. Spikes go on branches.

## Dogfooding

`backlog/` is in Backlog.md format, which devkit itself reads and writes. Keep hand edits within that format.

Manage tickets with the most recent devkit built from this repo, never `backlog` or an installed `devkit`: `cargo run -q -p devkit-cli -- task ...` (it rebuilds first, so it always runs the current code). While a `devkit serve` from `target/debug` runs, Windows locks that exe; set `CARGO_TARGET_DIR` to another directory for these commands instead of stopping the server.

`crates/devkit-core/tests/fixtures/backlog-md/` holds byte-exact golden data copied from Backlog.md. Never edit or reformat it.

## Checks

A ticket is done when these pass, with the tests that `flow-deliver` selects for the size of the change:

```
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test ...
```

CI runs the full suite, `cargo test --all`, on every push.

You need Rust 1.88 or newer (edition 2024, let-chains). Files use LF line endings, which `.gitattributes` enforces.

<!-- devkit:begin -->
## devkit

This repository keeps tickets, specs and ADRs with devkit. The flow skills give the devkit commands and commit trailers a ticket needs; run `devkit instructions <topic>` only for what they do not cover. Without those skills, run `devkit instructions` before running devkit or writing commit messages.
<!-- devkit:end -->
