# 0004. Uniform, explicitly declared systems
Status: Accepted
Date: 2026-11-12
Ticket: TASK-2
Specs: SYS-001, SYS-002, SYS-003, SYS-004

## Context
Repositories such as meshar hold several systems that release on their own schedules, and systems composed of other systems. Contracts belong to their provider; behaviour across systems belongs to the composing system. None of that can be inferred safely from folder structure.

## Decision
Systems are declared explicitly in `devkit.toml` as name and path. Every system owns its own tickets, specs, ADRs, design docs and releases, and all systems have identical capabilities. Composition and contracts are expressed only as relations between items (`refines`, `uses`) and, for releases, as a file listing system versions.

## Alternatives
- Systems discovered from nested `devkit.toml` files with a parent hierarchy: less config, but implies semantics the tool would have to enforce.
- One backlog per repository with a `project:` field: Backlog.md supports it, but specs and ADRs would still need per-system homes.

## Consequences
- A single-system repository is a one-entry configuration; no special case.
- No compatibility checking between system versions; that stays a human decision recorded in the composite release file.
