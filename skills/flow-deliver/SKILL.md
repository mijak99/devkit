---
name: flow-deliver
description: Deliver a devkit ticket end to end - triage, spec, design, ADR, implement, test, independent review, commit, close - stopping for user approval only when risk or ambiguity warrants. Use when the user says "work on TASK-n", "deliver", "pick up the next ticket", or asks to implement a backlog item.
---

# Deliver

Orchestrates `flow-triage`, `flow-spec`, `flow-design`, `flow-adr`, `flow-review`. Requires a `devkit.toml` at the repository root (else suggest `devkit init`) and a `Review` status: if `statuses` in `backlog/config.yml` lacks it, or there is no such file, ask the user before adding `statuses: ["To Do", "In Progress", "Review", "Done"]`. The commands and trailers in these skills are all a ticket needs; run `devkit instructions <topic>` only for something they do not cover.

Read specs, design docs and ADRs by section: locate the requirement IDs and headings with `grep -n` or `devkit trace <ID>` and read those ranges, not whole files.

## Flow

1. **Pick** the task (`devkit task <id> --plain`; to choose one, `devkit task list -s "To Do" --plain`, never the unfiltered list). Set in progress: `devkit task edit <id> -s "In Progress"`.
2. **Triage** if it has no class label (`flow-triage`).
3. **Spec** if triage says needed (`flow-spec`). → **GATE A**
4. **Design + ADR** if structure changes (`flow-design`, `flow-adr`). **UX design** by UI impact from triage: `new` → write `docs/design/<feature>-ux.md` (`flow-design`); `adjust` → update the feature's `-ux.md` if one exists; `none` → skip. The route there (what changes, steps, migration) goes in the ticket: `devkit task edit <id> --plan "..."`. → **GATE B**
5. **Implement** with tests. Tests name the requirement IDs they cover. An order or placement the `-ux.md` fixes gets one test, so a later refactor cannot reorder it silently.
6. **Verify:** size the change by what was actually changed, not the ticket's guess: **narrow** = Impact radius and Reversibility (below) both Proceed; **wide** = either is Stop, a refactor across modules, or a new ADR. Run lint/build, plus tests: narrow → the touched modules and their direct callers; wide → the full suite. Before a push, PR or release, run the full suite once for everything in it, unless CI does. Say in the ticket notes which tests ran. Check each requirement ID and scenario is satisfied. Re-read the touched spec and design sections as a newcomer, from `git diff docs/` rather than the whole files: anything that only makes sense next to the old version (previously, no longer, now, new, replaces, ticket IDs in prose) moves to the ticket notes or the ADR.
7. **Review:** spawn a fresh subagent with none of this session's context and have it run `flow-review` on this change, giving it the depth (narrow/wide) and the Verify results. If the harness has no subagents, follow "Without subagents" in `flow-review`; reviewing in this session does not count. Fix every blocker and re-run the tests the fixes affect; if a fix changed behaviour, one re-review of the fixes only. Disagree with a blocker → stop and present both views to the user; never dismiss it silently. Each should-fix is fixed or its reason for staying goes in the ticket notes. A finding that changes scope or reopens a design/ADR decision re-runs the stop-gate.
8. **Commit:** on the branch the project's branching rule gives (none stated → the current branch; never merge). Subject `type(scope): subject`, `type` = the ticket's class label; references go in trailers at the end of the message: `Task: TASK-n`, `Req: AUTH-001, AUTH-002` for the requirements covered, `ADR: NNNN` for an ADR written or superseded. The `Task:` trailer is what links the ticket to every spec, design doc and ADR the commit changes, so documents carry no ticket IDs. Spec/design/ADR changes ship in the same change as the code.
9. **Hand over:** append implementation notes (`devkit task edit <id> --append-notes ...`, never `--notes`, which overwrites; before/after measurements go here), write `--final-summary` (list pre-existing review findings there as follow-up candidates; don't create tickets for them), check the ACs, then `-s Review`. Never hand over with failing checks. The user reviews and sets Done; never set Done yourself.

## Stop-gate (Gates A and B)

Score four factors from the task and what you learned reading the code:

| Factor | Proceed | Stop |
|---|---|---|
| Ambiguity | requirements clear, one reasonable reading | multiple plausible readings, missing decisions |
| Testability | outcome checkable by automated test | needs judgment, external system, or can't be verified here |
| Impact radius | one module, internal | public API/contract, data schema, auth/security, many callers, other teams |
| Reversibility | easy revert, no data/side effects | migration, deletion, published/external effects, hard rollback |

- **All Proceed → continue without stopping**, and report spec/design decisions in the final summary.
- **Any Stop → pause**: present the spec/design (or the open questions) and wait for approval before implementing. For ambiguity, ask the specific question rather than "is this OK?".
- A new or superseding ADR is always a Gate B stop unless it is trivially reversible.
- A new UX design doc (`docs/design/<feature>-ux.md`) is always a Gate B stop: the user signs off the design before it is built.
- Always stop before: destructive data operations, pushing/publishing (full suite first, see Verify), anything outside the repo.
- Re-evaluate at each gate; a ticket can become high-risk mid-flight (scope grew, surprise found). If so, stop and say why.

Autonomous mode only skips the pause, never the artifacts: spec, design, and ADR are still written.

## Definition of Done

Label set; spec/design/ADR current and describing the end state; tests pass and cover requirement IDs; independent review run, blockers fixed, other findings fixed or noted; commit follows convention with `Task:` and `Req:` trailers; ticket notes appended and final summary written; acceptance criteria and Definition of Done items that hold ticked (`--check-ac`, `--check-dod`); status Review (the user closes it to Done).

<!-- ISO27001 hook: compliance overlay adds DoD items here (security review recorded, evidence linked) for tickets labelled `security`. -->