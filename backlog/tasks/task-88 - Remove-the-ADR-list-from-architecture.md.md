---
id: TASK-88
title: Remove the ADR list from architecture.md
status: Done
assignee: []
created_date: '2026-12-24T20:49:00Z'
updated_date: '2026-12-24T21:34:00Z'
labels:
  - docs
dependencies:
  - TASK-86
  - TASK-87
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Decisions list in docs/design/architecture.md repeats docs/adr by hand and has drifted (0018-0020 and 0024-0027 were missing). Remove it; design documents link an ADR where it explains something. Record the deviation from flow's convention as an ADR.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 architecture.md has no ADR list
- [x] #2 Every ADR in force is linked from the design document it explains
- [x] #3 An ADR records the deviation from flow
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: docs, no spec. Risk: ambiguity low, impact radius low, reversibility easy, UI impact none. The user approved dropping the list and recording it as an ADR.

Links added for the ADRs only the list named: 0001 and 0009 in architecture.md, 0003 in commits.md, 0010 in check.md, 0022 in tui.md, 0027 in releases.md. 0008 is superseded and reached through 0017. Independent review: no blockers or should-fix findings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
architecture.md has no ADR list; matrix adr design reports no gaps in 29 ADRs. ADR 0029 records the deviation from flow, and CLAUDE.md tells agents not to add the list back. Follow-up candidate: change flow:adr and flow:design in mijak99/ai-skills, which still ask for the list.
<!-- SECTION:FINAL_SUMMARY:END -->
