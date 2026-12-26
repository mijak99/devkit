---
id: TASK-92
title: 'devkit skills install: put the skills where agent harnesses read them'
status: Review
assignee: []
created_date: '2026-12-26T12:22:00Z'
updated_date: '2026-12-26T12:44:00Z'
labels:
  - feat
dependencies:
  - TASK-91
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One command installs devkit's skills for Claude Code (.claude/skills) and for Codex, Cursor, GitHub Copilot, Gemini CLI and OpenCode (.agents/skills), in the user's home folder or in the repository. It replaces the devkit Claude Code plugin.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 devkit skills install writes every skill to both folders under the home folder; --project writes them under the repository root
- [x] #2 Running it again after an upgrade updates the skills
- [x] #3 A skill folder that was edited, or that devkit did not write, is left alone and reported unless --force is given
- [x] #4 The installed skills load in Claude Code and OpenCode
- [x] #5 The plugin folder is gone and the README says how to install and update the skills
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
skills.rs: the embedded files, install per root and folder. A record file in each skill folder holds a hash per file devkit wrote (line endings normalised, since git may convert them), so edited files are recognised. Remove plugin/. Verify in Claude Code and OpenCode with a --project install in a scratch repository.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required (AGENT). Risk: ambiguity low, impact radius high (writes outside the repository, new command), reversibility easy, UI impact none.

Spec: AGENT-007, AGENT-008. Loaded with a --project install in Claude Code 2.1.358 and OpenCode 1.18.30, each skill listed once. Codex, Cursor, Copilot and Gemini CLI follow their documentation and were not run. Reviewed wide plus a re-review of the fixes: a failing skill no longer stops the others, interrupted installs recover, linked folders are never written. The last fixes (leftover temporary file, extra tests) had tests but no third review.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit skills install [--project] [--force] writes the skills to .claude/skills and .agents/skills in the home folder or the repository. Edited, foreign and linked skill folders are skipped and reported. The devkit Claude Code plugin is removed.
<!-- SECTION:FINAL_SUMMARY:END -->
