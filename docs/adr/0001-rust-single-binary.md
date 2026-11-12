# 0001. Rust, single binary
Status: Accepted
Date: 2026-11-12
Ticket: TASK-1
Specs: CLI-005, WEB-001

## Context
The tool is called on every flow step by people and agents, and installed on machines with no particular runtime. Backlog.md, the tool it replaces, runs on Bun/Node. openreq, whose graph model is reused, is written in Rust (petgraph, rusqlite).

## Decision
Write devkit in Rust as one statically linked binary containing the CLI, the index and the web server with its UI assets embedded.

## Alternatives
- TypeScript/Bun (as Backlog.md): shares Backlog.md's parser, but needs a runtime and is slower to start per agent call.
- Go: comparable binary story; no reusable openreq code.

## Consequences
- Startup and listing are fast enough to call per agent step.
- openreq's graph code can be lifted.
- The web UI build is a step in the Rust build (assets embedded at compile time).
