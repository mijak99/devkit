---
capability: Approval gates
code: GATE
---
# Approval gates

Purpose: role-based approval of items and transitions, with a record of each decision.

## Requirements

### GATE-001: Roles
Status: future
Systems SHALL be able to define roles and assign people to them.

### GATE-002: Gated transitions
Status: future
A ticket status transition or an ADR acceptance SHALL be able to require approval from named roles before it is allowed.

### GATE-003: Decision log
Status: future
Each approval or rejection SHALL be recorded on the item with who, which gate, the verdict and the date, and SHALL never be edited afterwards.
