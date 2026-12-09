---
id: TASK-70
title: CHECK-004 flags accepted ADRs as edited when Git converts line endings (Windows, core.autocrlf=true)
status: Review
assignee: []
created_date: '2026-12-09T18:57:00Z'
updated_date: '2026-12-09T19:17:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Version: devkit 0.1.0, Windows 11, Git with core.autocrlf=true



What happens: with a clean working tree (git status and git diff both empty), devkit check gives an error for every accepted ADR:



docs/adr/0001-….md:1: error CHECK-004: changed in uncommitted changes after it was accepted in 68e90a6; supersede it with a new ADR instead



Cause: Git stores the files with LF line endings but checks them out with CRLF (git ls-files --eol shows i/lf w/crlf). devkit seems to compare the raw bytes of the working file with the committed file, so the line-ending conversion looks like an edit.



Expected: CHECK-004 should report what Git reports. A file Git calls unmodified shouldn't fail the check. One fix is to ask Git which files changed (git diff --name-only HEAD). Another is to compare the working file after Git's own clean filter (git hash-object --path=<file> <file> against the committed blob), or at least ignore the CR in CRLF.



Workaround: add \*.md text eol=lf to .gitattributes and check the files out again.



Impact: on Windows with Git's default settings, devkit check always fails as soon as any ADR is accepted, so a "devkit check passes" item on a ticket's done list can never be met.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: fix. No new spec; violates CHECK-004 (docs/specs/check.md), whose intent (Git-reported edits only) is already written. Risk: ambiguity low, impact low, reversibility easy, UI none.

Fix: CHECK-004 compares every version (baseline, history, working tree) with CRLF read as LF (`lf` in check.rs). Spec CHECK-004 and design check.md state it. Bumped workspace and plugin version to 0.1.1. Review found no blockers; test extended to a CRLF blob in history. Follow-up candidate: workspace/history.rs:113 also uses a raw `git::show`; may show the same CRLF noise.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CHECK-004 no longer reports accepted ADRs as edited when Git converts line endings: versions are compared with CRLF read as LF. Test adr_line_endings_are_not_changes covers a CRLF working file, supersession through CRLF, and CRLF in history; a real content edit is still reported. fmt, clippy, tests and devkit check pass (one pre-existing SYS-003 warning). Version bumped to 0.1.1 in a separate commit.
<!-- SECTION:FINAL_SUMMARY:END -->
