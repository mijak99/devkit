---
id: TASK-91
title: Ship the flow workflow skills with devkit
status: Review
assignee: []
created_date: '2026-12-26T12:22:00Z'
updated_date: '2026-12-26T12:45:00Z'
labels:
  - feat
dependencies: []
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Move the six flow skills (triage, spec, design, adr, deliver, review) from the ai-skills repository into devkit, next to the usage skill. They work only with devkit from here on, and in any harness that reads SKILL.md folders. Source: branch feat/flow-adr-inline-links of ai-skills (9761a9f).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The skills are in this repository and embedded in the binary
- [x] #2 Their names are unique without a plugin prefix (flow-triage, flow-spec, ...) and every reference between them uses these names
- [x] #3 No skill text mentions the backlog CLI or choosing between two tools
- [x] #4 flow-review and flow-deliver say what to do in a harness without subagents
- [x] #5 This repository's CLAUDE.md and README.md name devkit's own skills, not the ai-skills plugin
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
Move the skills to skills/<name>/ (devkit from plugin/, flow-* from ai-skills 9761a9f), rename flow:x to flow-x, drop the backlog alternative, add the no-subagent fallback. Delivered in one commit with TASK-92, which reads the same files.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required (AGENT). Risk: ambiguity low, impact radius high (workflow of every devkit repository), reversibility easy, UI impact none.

Spec: AGENT-001..003. ADR 0030 supersedes 0011. Ported from ai-skills 9761a9f; independent review found no lost content.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The six flow skills live in skills/ beside the usage skill, are embedded in the binary and need only devkit. flow-review has a route for harnesses without subagents. Follow-up candidates: init could write a backlog/config.yml with a Review status (flow-deliver asks for it today); the ai-skills README could point to devkit.
<!-- SECTION:FINAL_SUMMARY:END -->
