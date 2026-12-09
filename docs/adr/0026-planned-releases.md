# 0026. A release can be planned before it is tagged
Status: Accepted
Date: 2026-12-09
Specs: REL-010, REL-011, REL-012, REL-015, REL-016, REL-017, REL-018, REL-019
Amends: 0025

## Context
[ADR 0025](0025-releases-are-tags-independent-of-milestones.md) made a release nothing but a tag, which suits recording what shipped but not deciding what will. A release is something to plan, review and iterate on before it is made, the way a milestone is, and a milestone cannot do it: a ticket has one milestone, which says what goal it serves, and the release it will ship in is a second, independent fact.

## Decision
- A **planned release** is a file `backlog/releases/<version>.md` of a system: its `version`, an optional `title` (the goal), and the draft release notes as its text. It is planned until the tag of that version exists and released after; no status is stored, so making the release still writes nothing but the tag.
- A ticket joins a planned release with a `release: <version>` frontmatter key, one release at a time. It is independent of `milestone`. Backlog.md ignores and keeps unknown keys ([ADR 0002](0002-backlog-md-file-compatibility.md)).
- The version of a planned release can be changed until its tag exists; devkit rewrites the file and the tickets' `release` values. Once tagged, the version is fixed.
- A planned release is reviewed against what the commits say: planned tickets that are done, planned tickets that are not, tickets named by unreleased commits that no plan holds, and a warning when its version is not higher than the latest release.
- Releasing a plan creates the tag as before (REL-011, REL-012); the plan's draft notes are the tag message when there are some, and the notes can still be edited at that moment. Releasing without a plan stays possible. Once the tag exists, the tickets planned in that release that are not done lose their `release` value, so unfinished work is never left on a release that has shipped; done tickets keep it as the record of the plan. The tag is created first and the tickets are edited after it (committed as ticket edits are), so the tagged commit is unchanged.
- A milestone can be **promoted** to a planned release: devkit asks for the version, creates the plan with the milestone's description as its goal and gives `release` to the milestone's tickets that have none, refusing when one is planned in an untagged release. It is a one-time copy with no lasting link: the milestone stays, closing it is its own action, and the tickets keep their milestone. Versions and milestones stay uncorrelated.
- The rest of ADR 0025 stands: a release is a tag on the system's pattern, its content and its shipped tickets are derived from commits and tags, notes are saved in the annotated tag's message, and nothing is committed or pushed by devkit.

## Alternatives
- A milestone named after the version: nothing to build, but a ticket cannot be in a milestone and a release, and milestones would again mean two things.
- Only a `release:` key on tickets, no file: no new document, but an empty plan cannot exist, and there is nowhere for the draft notes or goal.
- A stored status (`planned`, `released`): needs a file edit and commit after the tag, which would leave the tagged commit without its own release record.
- Leaving unfinished tickets on the tagged release as "slipped": they would claim a release they are not in, and every review would have to filter them out.

## Consequences
- The plan files live under `backlog/` beside milestones, so Backlog.md ignores them (ADR 0002). They are read by the releases code, not as workspace items; item pages, search and checks for plans can follow if they are needed.
- A done ticket keeps its `release` value after the release, which records what was intended; what actually shipped is still derived from commits. An unfinished one goes back to having no release, and the person plans it again.
- Making a release writes ticket files besides the tag, so ADR 0025's "nothing else is written" no longer holds for a release that had a plan; it still commits nothing of its own and pushes nothing.
- Draft notes are committed and reviewable like any file; the tag message is a copy taken at release time, so later edits to the plan do not change an existing tag.
- Tickets, CLI and web follow in TASK-71, TASK-72 and TASK-73; the specs are written with them.
