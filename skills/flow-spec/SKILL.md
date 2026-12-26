---
name: flow-spec
description: Write or update behaviour specs in docs/specs/ in OpenSpec style - one file per capability, numbered requirement IDs, GIVEN/WHEN/THEN scenarios where they clarify. Use for every new feature, or when a fix reveals unwritten intended behaviour.
---

# Spec

Specs describe **observable behaviour** (what, not how). Location: `docs/specs/<capability>.md` (kebab-case, one capability per file). Create the folder if missing.

## Rules

- **Find the capability first.** `ls docs/specs`, then locate the relevant requirements with `grep -n` (or `devkit search` / `devkit trace <ID>`) and read only those sections, not the whole file. Extend an existing file if the behaviour belongs to it; create a new file only for a new capability.
- **IDs:** `<CAP>-<NNN>` where `<CAP>` is the capability's code (declared in the file's frontmatter): 3-5 uppercase letters, a short word or standard abbreviation (`STORE`, `LINK`, `AGENT`). `NNN` is the next free number. Never renumber or reuse an ID, including one whose requirement was deleted.
- **Status:** `approved` for behaviour the system has or is being built to have, `future` for agreed behaviour not yet scheduled. A removed or superseded requirement is deleted, not marked; git is the history. Unapproved drafts stay on a branch.
- **Normative wording:** SHALL / SHALL NOT / SHOULD. One testable statement per requirement.
- **Scenarios** only where the requirement is ambiguous, has edge cases, or is hard to test by statement alone. Not every requirement needs one.
- **A requirement states the behaviour that holds, not how it differs from before.** Changing behaviour = rewrite the requirement in place; git is the history, and the commit's `Task:` trailer links the ticket to the change. Requirements carry no ticket IDs. No "the new pattern", "no longer", "as before this change": a "keeps working" case states the behaviour itself ("the model SHALL be centred on its bounding box").
- **Outcomes, not layout.** "A user SHALL be able to create a model from uploaded photos", not "a four-step wizard" or "a sort dropdown". Step counts, control types, placement and design-system names go in the feature's `-ux.md`, so a redesign does not have to rewrite the spec.
- Remove, migrate, unify, refactor are work, not behaviour: they belong in the ticket's ACs, not in a requirement.

## Template

```markdown
---
capability: Authentication
code: AUTH
---
# Authentication

Purpose: one or two sentences.

## Requirements

### AUTH-001: Lockout after repeated failures
Status: approved
The system SHALL lock an account for 15 minutes after 5 consecutive failed sign-ins.

#### Scenario: Fifth failure locks the account
- GIVEN an account with 4 consecutive failed sign-ins
- WHEN a fifth incorrect password is submitted
- THEN the account is locked for 15 minutes
- AND the user is shown a lockout message

<!-- ISO27001 hook: optional line `Controls: 8.26` per requirement, added by the compliance overlay. -->
```

## After writing

- List the new/changed IDs back to the user and into the ticket: `devkit task edit <id> --append-notes "Spec: AUTH-001..003"` (never `--notes`, which overwrites).
- Tests should name the requirement ID they cover.