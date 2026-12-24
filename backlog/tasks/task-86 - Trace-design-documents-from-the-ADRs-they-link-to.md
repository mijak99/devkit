---
id: TASK-86
title: Trace design documents from the ADRs they link to
status: Done
assignee: []
created_date: '2026-12-24T20:49:00Z'
updated_date: '2026-12-24T21:34:00Z'
labels:
  - feat
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit trace on an ADR does not show the design documents that rest on it: links to ADRs in a design document are not read, and an `ADR:` header line names no relation type and is skipped. Read the links, so no list has to be kept by hand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 trace of an ADR lists each design document that links to it, once, and trace of the document lists the ADR
- [x] #2 A link to an ADR number that does not exist is a check error naming file and line
- [x] #3 matrix adr design lists as gaps the ADRs that reach no design document, by a link or through another item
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
Triage: feat (no spec promises it). Spec required: LINK-002 and a new LINK requirement. Risk: ambiguity low, impact radius low (one more default relation type), reversibility easy, UI impact none (relations are listed generically).

Reads the inline links documents already carry (pulldown-cmark, now also a dependency of core) instead of an ADR: header, so there is no list to keep. ADRs are matched by file, which tells apart two that share a number. renumber left such links broken before; it rewrites them. Independent review found 3 blockers (titled links, links in code, double relation with a Cites: header) and a re-review one more (percent-encoded names); all fixed with tests. matrix follows chains, so a requirement can reach a design document through an ADR, as TRACE-002 says.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
trace on an ADR lists the design documents that link to it; a link to a missing ADR file is a check error; matrix adr design lists the ADRs that reach no document. LINK-007 is new, LINK-002 and IDS-003 updated. For the release notes: a devkit.toml that names another relation type `cites` or `cited by` as a reverse, or `cited by` as a name, is refused as a duplicate name.
<!-- SECTION:FINAL_SUMMARY:END -->
