---
id: TASK-7
title: ID allocation and renumber
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-2
  - TASK-4
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
next for tickets, ADRs and requirement codes from the files alone; renumber with reference rewriting across systems.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 next counts IDs in the system's files, archived and completed tickets included, without calling git (IDS-001, IDS-002)
- [x] #2 With IDs 1, 2 and 5 present, next returns 6; an archived highest ID counts (IDS-001, IDS-002)
- [x] #3 The IDS-003 collision scenario passes end to end
- [x] #4 renumber writes the old and new ID into the ticket notes and leaves commits untouched (IDS-004)
- [x] #5 renumber is all-or-nothing: an injected failure leaves every file unchanged
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: IDS-001..004
Risk: ambiguity low, impact low, reversibility easy, UI none

Gate A decision (user): with a shared ID, references are ambiguous; renumber leaves them unchanged and lists file:line, except in files named with --rewrite. IDS-003 text and scenario updated to say so, and to define what counts as a reference.
Design: renumber::plan computes all changes first; Workspace::write_all applies a batch all-or-nothing (verify each file unchanged, stage .devkit-tmp, swap with .devkit-bak and undo in reverse on failure). write_all_failing_at injects a failure for tests. The item's own file comes last.
References rewritten: ticket dependencies/parent_task_id/relations: via the frontmatter, the relation's lines in spec/ADR/design files, ADR Status: Superseded by, whole test files; only tokens naming the item (system:ID with its system, or ID in a file of its system). Prose is not rewritten.
Tickets get Renumbered: OLD -> NEW (date) in notes, for TASK-8 to resolve old trailers. Ticket and ADR files whose name starts with the old ID are renamed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit next task|adr|req CODE (highest plus one, completed and archived included, no git) and devkit renumber ref [--rewrite file]: new ID, references rewritten across systems, shared-ID references listed, notes record the change, commits untouched, all-or-nothing across files.
<!-- SECTION:FINAL_SUMMARY:END -->
