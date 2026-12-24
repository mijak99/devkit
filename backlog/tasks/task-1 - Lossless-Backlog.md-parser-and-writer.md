---
id: TASK-1
title: Lossless Backlog.md parser and writer
status: Done
assignee: []
created_date: 2026-11-12 15:40
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
priority: high
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Set up the Cargo workspace (core, index, cli, web) and build the ticket model in core: parse Backlog.md ticket, draft and milestone files into a model that keeps original bytes and spans, and serialise edits back by span. Golden fixtures: the ticket files in MrLesk/Backlog.md's own backlog/ folder, vendored under tests/fixtures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every vendored Backlog.md fixture round-trips byte-identical (STORE-002)
- [x] #2 After editing one field, unknown frontmatter keys, sections and marker blocks are unchanged and in order (STORE-003)
- [x] #3 A single-field edit changes only that field's bytes, checked by diff in tests (STORE-004)
- [x] #4 CI runs cargo test, cargo clippy -D warnings and cargo fmt --check on every push
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: STORE-001..004
Risk: ambiguity low, impact low, reversibility easy, UI none

Approach: frontmatter kept as per-entry original text; body kept as text with sections located by markers, falling back to headings for marker-less legacy tickets. YAML parsed per entry with yaml-rust2.
Compatibility: Backlog.md writes unquoted @handle assignees (invalid YAML); reading quotes them as Backlog.md does. A probe edit (status, labels, assignee, unknown relations: key, plan/notes/final summary, AC add and check) was read back correctly by backlog.md task view.
Known difference: long titles are not folded at 80 columns as Backlog.md's YAML writer folds them; both read back the same.
Fixtures: 830 files from MrLesk/Backlog.md@52b4ea3 (MIT) under crates/devkit-core/tests/fixtures/backlog-md.
Verified: cargo fmt --check, cargo clippy -D warnings, cargo test (15 unit + 7 golden) pass locally. CI workflow added; first run happens on push.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cargo workspace (core, index, cli, web) with the ticket model in core: TicketDoc parses Backlog.md ticket, draft and milestone files into per-entry frontmatter and a body with marker/heading-located sections and checklists, and renders edits by rewriting only the touched entry, section content or checkbox. Golden tests over 830 Backlog.md files prove byte-identical round trips (STORE-002), preserved unknown content and key order (STORE-003) and edit locality for status, description and checkbox edits (STORE-004). Design: docs/design/ticket-files.md.
<!-- SECTION:FINAL_SUMMARY:END -->
