---
id: TASK-3
title: Ticket CLI for the flow skills
status: Done
assignee: []
created_date: 2026-11-12 15:40
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-1
  - TASK-2
priority: high
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Implement task create, view, list and edit with the Backlog.md flags the flow skills use, --plain and --json output, system scoping, and error handling.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every backlog command used in ai-skills/flow/skills runs unchanged against devkit with only the binary name changed (CLI-001)
- [x] #2 --append-notes keeps earlier notes intact, covered by a test (CLI-002)
- [x] #3 --json output validates against a schema file in the repository (CLI-003)
- [x] #4 A failing edit leaves the file byte-identical and exits non-zero (CLI-004)
- [x] #5 --system, working-directory and all-systems scoping behave as SYS-005 states
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: BacklogConfig (config.yml), ticket file name, UTC date; Workspace::tickets_dir, backlog_config, next_ticket_id, write (hash-checked temp+rename); Body::append_section.
2. cli: clap commands task <id>/view/list/create/edit with the CLI-001 flags; scope by system:ID, --system, working directory; plain and JSON output.
3. docs/schema/v1.json; tests in crates/devkit-cli/tests/cli.rs per requirement.
4. Design cli.md, ADR 0014, ticket-files.md append rule.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: CLI-001..005, SYS-005
Risk: ambiguity low, impact low, reversibility easy, UI none

Gate B decisions (user): the 5,000-tickets-under-50-ms AC moved to TASK-5 since it needs the index; measured here without index: 5,000 files read ~150 ms, open+parse ~470 ms. JSON is devkit's own shape (ADR 0014). Edits set updated_date like Backlog.md. Flags: the CLI-001 set; others exit 2 pointing to backlog.
Found while testing: appending through section()+set_section trimmed trailing whitespace of earlier notes, breaking CLI-002; fixed with Body::append_section, which inserts after the last non-blank line.
Create adds config.yml definition_of_done items, as Backlog.md does. Title edits do not rename the file.
List reads every active ticket file per run; TASK-5's index replaces that.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit task <id>|view|list|create|edit with the Backlog.md flags flow uses, plain and JSON (docs/schema/v1.json) output, SYS-005 scoping, and all-or-nothing writes. Tests cover CLI-001..004 and SYS-005; this ticket was updated with devkit itself.
<!-- SECTION:FINAL_SUMMARY:END -->
