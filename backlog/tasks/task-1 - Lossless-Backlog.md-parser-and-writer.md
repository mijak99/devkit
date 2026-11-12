---
id: TASK-1
title: Lossless Backlog.md parser and writer
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Set up the Cargo workspace (core, index, cli, web) and build the ticket model in core: parse Backlog.md ticket, draft and milestone files into a model that keeps original bytes and spans, and serialise edits back by span. Golden fixtures: the ticket files in MrLesk/Backlog.md's own backlog/ folder, vendored under tests/fixtures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every vendored Backlog.md fixture round-trips byte-identical (STORE-002)
- [ ] #2 After editing one field, unknown frontmatter keys, sections and marker blocks are unchanged and in order (STORE-003)
- [ ] #3 A single-field edit changes only that field's bytes, checked by diff in tests (STORE-004)
- [ ] #4 CI runs cargo test, cargo clippy -D warnings and cargo fmt --check on every push
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: STORE-001..004
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
