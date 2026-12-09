# 0027. A promoted milestone gives its title as the release's goal
Status: Proposed
Date: 2026-12-09
Specs: REL-020
Amends: 0026

## Context
[ADR 0026](0026-planned-releases.md) says a promoted milestone's description becomes the plan's goal. A milestone's description is free text, often only the `Milestone: <title>` line devkit writes when it creates one, and a plan's goal is a short heading (`title` in the plan file) shown beside its version. Taken literally, the goal of most promoted plans would read "Milestone: MVP".

## Decision
- Promoting a milestone makes its **title** the plan's goal, and its **description** the plan's draft notes, left out when the description is only the `Milestone: <title>` line.
- Everything else in ADR 0026's promotion stands: the version is asked for, the milestone's tickets without a release join the plan, a ticket planned in a release that is not made refuses it, and there is no lasting link.

## Alternatives
- The description as the goal, as ADR 0026 words it: a long or useless heading.
- The first line of the description as the goal: depends on how each milestone was written, and is empty for the default text.

## Consequences
- The draft notes start with the milestone's own words, which the person edits before releasing.
- A plan's goal and its draft notes are never the same text.
- Reversing it is a change to one function (`plans::promote`) and REL-020.
