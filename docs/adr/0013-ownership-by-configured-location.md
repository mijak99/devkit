# 0013. Items belong to the system whose location holds them
Status: Accepted
Date: 2026-11-12
Specs: SYS-002, STORE-007

## Context
Systems can configure where their tickets, specs, ADRs and design documents live, and a location may point outside the system's folder (for example all planning in one `planning/` tree). Ownership by the system folder containing a file would then assign those files to the wrong system.

## Decision
A file belongs to the system whose configured location for that kind of item contains it. Where locations nest, the deepest wins.

## Alternatives
- Ownership by system folder, with locations confined to it: simpler rule, but forbids central planning folders.

## Consequences
- Discovery decides ownership per location, not per system path.
- Two systems configuring the same location for the same kind is a configuration error.
