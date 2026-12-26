---
id: TASK-92
title: 'devkit skills install: put the skills where agent harnesses read them'
status: To Do
assignee: []
created_date: '2026-12-26T12:22:00Z'
updated_date: '2026-12-26T12:22:00Z'
labels:
  - feat
dependencies:
  - TASK-91
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One command installs devkit's skills for Claude Code (.claude/skills) and for Codex, Cursor, GitHub Copilot, Gemini CLI and OpenCode (.agents/skills), in the user's home folder or in the repository. It replaces the devkit Claude Code plugin.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 devkit skills install writes every skill to both folders under the home folder; --project writes them under the repository root
- [ ] #2 Running it again after an upgrade updates the skills
- [ ] #3 A skill folder that was edited, or that devkit did not write, is left alone and reported unless --force is given
- [ ] #4 The installed skills load in Claude Code and OpenCode
- [ ] #5 The plugin folder is gone and the README says how to install and update the skills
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
Triage: feat, spec required (AGENT). Risk: ambiguity low, impact radius high (writes outside the repository, new command), reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->
