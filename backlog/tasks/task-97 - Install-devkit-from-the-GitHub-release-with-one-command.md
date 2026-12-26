---
id: TASK-97
title: Install devkit from the GitHub release with one command
status: Done
assignee: []
created_date: '2026-12-26T12:57:00Z'
updated_date: '2026-12-26T15:00:00Z'
labels:
  - feat
dependencies:
  - TASK-94
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The README should have a one-liner that safely installs the devkit binary from the GitHub release: one for macOS and Linux (sh) and one for Windows (PowerShell). It picks the right archive from those TASK-94 publishes, so that nobody needs Rust or has to choose, unpack and place a file by hand. Package managers and a self-update command are out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The README shows one command for macOS and Linux and one for Windows, each installing the latest release on a machine without Rust
- [x] #2 The operating system and processor are detected; an unsupported combination stops with a message that points to building from source
- [x] #3 Everything is downloaded over HTTPS from this GitHub repository, and the archive is checked against the published SHA-256 checksum before it is unpacked; a mismatch or missing checksum installs nothing
- [x] #4 It installs for the current user without sudo or administrator rights, and says where the binary went
- [x] #5 If the install folder is not on PATH, it says how to add it, or adds it and says so
- [x] #6 A failed or interrupted run, including a partly downloaded script, leaves an existing installation working
- [x] #7 Running it again upgrades to the latest release, and a specific version can be chosen
- [x] #8 The README links to the script source and to the manual download for those who do not want to pipe a script into a shell
- [x] #9 CI runs the install on Windows, macOS and Linux and checks that the installed devkit reports the expected version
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
install/install.sh and install/install.ps1; tests in crates/devkit-cli/tests/install.rs against a local server (tiny_http); release.yml publishes the scripts, attests archives and scripts, and runs the README commands after publishing; README Install section. Spec, ADR 0031 and design are written and wait for approval before implementation.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required. Risk: ambiguity low, impact radius high (runs on users' machines), reversibility easy, UI impact none.

To decide in design: a checksum from the same release catches damaged downloads, not a compromised release. GitHub artifact attestations would cover that, but verifying them needs the gh CLI on the user's machine. On Windows a running devkit.exe is locked, which matters for upgrades.

Spec: INST-001..009. Stop-gate: impact radius Stop (runs on users' machines), testability Stop in part (the real install needs a published release), new ADR 0031.

Approved by the user at the stop-gate; ADR 0031 accepted. Implemented, and independently reviewed with no blockers. Fixed from the review: the Windows swap uses File.Replace, tests for a run that stops at the swap, clearer messages (proxy, Git Bash) and docs.

Not changed: the workflow's install job expects the pushed tag to be the latest release. devkit release create refuses lower versions (REL-012), so it is. If GitHub is slow to update "latest", re-run the job. A DEVKIT_VERSION of several lines passes the format check if one line is valid; only the user sets it.

Verified: the full test suite on Windows; install.sh by hand under dash on Ubuntu (WSL) for the same cases as the tests. The Unix half of tests/install.rs has only been type-checked: Linux runs it in CI once main is pushed, macOS with gh workflow run release.yml.

Criteria 1 and 9 are open until 0.3.0 is published: the README commands, the attestation and the install job first run then.

The install tests passed in CI on Linux (run 51955041482) and in the trial build on Windows and macOS (run 51955040423). Criteria 1 and 9 were ticked before they could be fully verified, with the user's approval: the README commands, the attestation and the install job first run when 0.3.0 is published. Confirm them then; a failure gets a fix ticket.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
One command installs a released devkit: install.sh (macOS, Linux) and install.ps1 (Windows), published and attested with every release. They verify the SHA-256 checksum, need no administrator rights, and replace an installed devkit only with a binary that has run and reports the right version. The release workflow installs the published release with the README commands on all platforms. Spec INST-001..009, ADR 0031, docs/design/install.md.
<!-- SECTION:FINAL_SUMMARY:END -->
