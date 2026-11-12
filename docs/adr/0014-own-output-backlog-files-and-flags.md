# 0014. Backlog.md compatibility covers files and flags, not output
Status: Accepted
Date: 2026-11-12
Specs: CLI-001, CLI-003

## Context
Backlog.md 1.55 prints versioned JSON of its own (`schemaVersion`, camelCase fields) and an elaborate plain view. devkit reads and writes Backlog.md's files ([ADR 0002](0002-backlog-md-file-compatibility.md)), and the flow skills call Backlog.md's ticket commands. Nothing in this repository consumes Backlog.md's printed output except agents reading text.

## Decision
devkit accepts Backlog.md's command syntax for the flags the flow skills use, and reads and writes its ticket files, so a repository moves to devkit by changing the binary name. devkit's `--plain` and `--json` output is its own, described by `docs/schema/v1.json`. Flags devkit does not take fail with a note that points to `backlog`.

## Alternatives
- Mirror Backlog.md's JSON: tools built on it would work unchanged, but devkit's output would follow another project's releases, and system scoping has no place in it.
- Accept every Backlog.md flag: complete parity, at roughly double the surface, most of it unused by flow.

## Consequences
- Scripts that parse Backlog.md's JSON need changing to use devkit's.
- The JSON schema is versioned in this repository and changes only with a new version.
