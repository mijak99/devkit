---
name: flow-review
description: Independent review of a change against its ticket, specs, design and ADRs - correctness, traceability, conformance, shortcut/excuse comments, over-engineering. Runs in a fresh subagent with no session context. Use before committing a ticket's work (flow-deliver does), or when asked to review a branch, diff or PR against its spec.
---

# Review

Reports findings only; it never edits. Run it in a **fresh subagent with none of this session's context** and give it the inputs below, never the implementer's reasoning. Where the repository has no ticket, spec or ADR for the change, skip the checks that need them.

## Without subagents

In a harness that cannot start a subagent, run the review as a separate non-interactive session of the harness, if it has a command for that. Otherwise give the user a prompt holding the inputs below, ask them to run it in a new session, and wait for the findings.

## Inputs

The diff; the ticket and ACs; touched spec sections with requirement IDs; the design doc; new/superseded ADRs; the depth; the Verify results.

## Depth

The caller names it; if not, pick it from the diff.

- **Narrow** (one module, internal, easy to revert): one pass over the diff, ACs and touched requirement lines; open other code only to confirm a finding. Check 3 only if a design doc or ADR is involved.
- **Wide** (public API/contract, data schema, auth/security, many callers, other teams, hard rollback, cross-module refactor or new ADR): all checks, following the callers of changed symbols.
- **Release:** wide, over everything since the last release.

At every depth, read specs, design docs and ADRs by section (`grep -n` the IDs and headings), not whole files. Given Verify results, don't re-run the suite; run a single test only to confirm a finding.

## Checks

1. **Correctness:** bugs, edge cases, error handling; each finding with a concrete failure scenario.
2. **Traceability:** every requirement ID and AC met; each test covers the ID it names.
3. **Conformance:** code matches design and ADRs; docs describe the end state.
4. **Shortcut comments** in new/changed lines that excuse or defer a design weakness: "for now", "temporary", "hack", "workaround", "quick fix", "not ideal", "ideally", "good enough", "refactor later", `TODO`/`FIXME`/`XXX` without follow-up, lint/type suppressions without a reason. A comment stating an external constraint as fact ("API X paginates at 100, so…") is fine; the test is whether it explains a constraint or apologises for a choice. Resolve by fixing the design; if deferral is justified, create a follow-up `refactor`/`chore` ticket with the reason and reword the comment to the neutral constraint.
5. **Over-engineering** (counterweight to 4): single-use abstractions, configuration or extension points no requirement asks for, speculative generality, a new pattern where an existing one fits. Bar: the simplest design that meets the requirement IDs and fits the existing architecture.

## Output

One line per finding: `file:line`, severity, what is wrong, the failure scenario or the fix.

- **blocker** = bug, unmet requirement/AC, shortcut comment in new code.
- **should-fix** = conformance gap, over-engineering, weak test coverage.
- **pre-existing** = issue in touched files not introduced by this change; reported, never blocking.