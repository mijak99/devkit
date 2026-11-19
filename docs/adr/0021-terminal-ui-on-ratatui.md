# 0021. Terminal UI: ratatui over crossterm, one thread, shared move logic in core
Status: Accepted
Date: 2026-11-19
Specs: TUI-001, TUI-003, TUI-007

## Context
`devkit tui` is a full-screen terminal board with keys, prompts and text input, that must work on Windows, macOS and Linux inside the one binary (ADR 0001). The rest of devkit is synchronous (ADR 0015). The web board's column order and move logic live in the web crate, but ADR 0016 and 0017 require every surface to write the same bytes.

## Decision
- **Library:** `ratatui` for layout and drawing, `crossterm` for input and terminal control (ratatui's default backend).
- **Loop:** one thread; wait for a key for up to 300 ms, apply it, check the repository stamp, redraw. No async runtime and no file-event watcher, as in ADR 0015.
- **Layers:** a model and an update function with no terminal in them, and a thin view, so behaviour is tested with scripted keys and ratatui's `TestBackend`.
- **Shared logic:** board order (`order`), the move operation (`move_ticket`) and the change stamp (`Workspace::change_stamp`) move from `devkit-web` into core. The web server and the terminal board call them.
- **Crate:** a new `devkit-tui` crate that depends on core and index, started by `devkit tui` in the CLI.

## Alternatives
- `crossterm` alone, drawing by hand: no new framework, but layout, scrolling, wrapped text and input widgets would be written and tested here.
- `cursive` or `tui-realm`: a widget toolkit with its own event model; heavier than a board needs.
- Copying the move logic into the terminal crate: no change to the web crate, two implementations to keep byte-identical (rejected by ADR 0017).
- Opening the ticket file in the editor for every edit: no field prompts, but a hand-edited file skips `updated_date` and the core's validation.

## Consequences
- Two new dependencies (`ratatui`, `crossterm`) and their trees enter the binary; both are pure Rust and build on every target CI covers.
- The web crate's move route becomes a thin call into core; its tests stay as they are and guard the refactor.
- Changes show within about a second, as in the browser.
- A second UI over core means every new ticket operation should be offered to it or listed as not offered.
