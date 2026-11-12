# 0015. Small blocking server, plain embedded UI, polled change detection
Status: Accepted
Date: 2026-11-12
Specs: WEB-001, WEB-005

## Context
`devkit serve` is a local, single-user tool. It must ship inside the one binary (ADR 0001), push external file changes to open pages, and leave room for search, item pages and configuration later. The rest of devkit is synchronous and has no async runtime.

## Decision
- **Server:** `tiny_http`, blocking, one thread per request, bound to 127.0.0.1.
- **UI:** hand-written HTML, CSS and JavaScript without a framework or build tool, compiled in with `include_str!`.
- **Changes:** a long-poll endpoint over a stamp of every source file's path, modification time and size, checked every few hundred milliseconds; no file-system event watcher.

## Alternatives
- `axum` on `tokio`: the common choice, with server-sent events built in, but an async runtime and a larger dependency tree for a local tool with a handful of routes.
- A JS framework (React, Svelte) with an npm build: nicer components, but Node in the build and a second toolchain to maintain.
- The `notify` crate for file events: lower latency, but platform differences, editor save patterns and lost events need handling, while polling the listing the index already makes costs a few milliseconds.

## Consequences
- No async code and no Node anywhere; the UI is plain files in the repository.
- Changes show within about a second, not instantly.
- If the UI grows past what plain modules handle well, a framework can be adopted with its output still embedded; this ADR would be superseded.
