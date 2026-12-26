---
name: flow-triage
description: Triage a devkit ticket - assign exactly one conventional-commit class label (feat, fix, chore, docs, refactor, perf, test, build, ci) and decide whether a spec is needed. Use when a new task appears in backlog/, a task has no class label, or the user says "triage".
---

# Triage

Run `devkit task <id> --plain` to read a task, `devkit task list --plain` to find untriaged ones (no class label).

## Steps

1. Read the task. Pick **one** class label:

| Label | Use for |
|---|---|
| `feat` | New user-visible capability or behaviour change |
| `fix` | Bug / issue: behaviour deviates from intent or spec |
| `refactor` | Internal restructure, no behaviour change |
| `perf` | Measurable performance improvement |
| `docs` `test` `build` `ci` `chore` | As in Conventional Commits; `chore` is the leftover |

   One class per ticket: a finding or request that spans classes (a speed-up plus a redesign) is split into one ticket per class before labelling.
   `perf` tickets carry an AC naming the measurement and its baseline, recorded before the change.
2. Apply: `devkit task edit <id> -l <label>` (keep any non-class labels, e.g. `-l feat,security`).
3. Decide spec need and note it in the task (`--append-notes`; never `--notes`, which overwrites):
   - `feat`: spec **required** (use `flow-spec`).
   - `fix`: spec only if the intended behaviour was never written down; otherwise reference the existing requirement ID the bug violates.
   - others: no spec.
4. Record risk inputs for `flow-deliver`'s stop-gate in the task notes: ambiguity (low/high), impact radius (low/high), reversibility (easy/hard), UI impact (none/adjust/new). One line.
   - UI impact `new`: a new screen, flow or interaction. `adjust`: changes what users see or do on existing UI. `none`: no UI change, or a fix that restores intended UI, or a copy tweak.
5. If the task is vague, ask the user one concrete question rather than guessing the class.

Do not change status, assignee or priority unless asked.

<!-- ISO27001 hook: when the compliance overlay exists, add `Security impact: none|low|high` to the notes line here. -->