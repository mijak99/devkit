# 0030. The workflow skills ship with devkit, installed by the binary
Status: Accepted
Date: 2026-12-26
Specs: AGENT-001, AGENT-002, AGENT-003, AGENT-007, AGENT-008
Supersedes: 0011

## Context
ADR 0011 kept the workflow (triage, spec, design, ADR, deliver, review) in the flow plugin of mijak99/ai-skills, so that it also worked on Backlog.md repositories without devkit. devkit itself shipped a Claude Code plugin with a usage skill. A devkit repository therefore needed two plugins from two places, a convention devkit parses changed in two repositories, and only Claude Code could install either. Flow is not needed without devkit any more.

Agent harnesses have settled on the same format, a folder with a `SKILL.md`. According to their documentation, Codex, Cursor, GitHub Copilot, Gemini CLI and OpenCode read `.agents/skills/` and Claude Code reads `.claude/skills/`, both in a repository and in the home folder.

## Decision
- The workflow skills live in this repository beside the usage skill and are embedded in the binary. They require devkit.
- `devkit skills install` writes them to `.agents/skills/` and `.claude/skills/`: under the home folder by default, under the repository root with `--project`.
- Skill names carry their own prefix (`flow-triage`, and `devkit` for usage), since a folder of skills has no namespace.
- devkit records what it wrote, so that it can update its own files and leave edited ones alone.
- There is no Claude Code plugin.

## Alternatives
- Keep flow in ai-skills: conventions and parser keep changing in two repositories.
- A plugin or extension per harness: a package format each, for the same files.
- Repository install as the default: teammates and cloud agents get the skills with the clone, but every repository then holds its own copy that ages apart from the binary. It remains available as `--project`.
- Symlinks from one folder to the other: they need extra rights on Windows.

## Consequences
- One install for the tool and the workflow, and a convention changes in one commit.
- Skills are copies: after upgrading devkit, `skills install` has to be run again.
- A harness that reads both folders finds each skill twice, with the same content. OpenCode lists it once; GitHub Copilot, which reads both in a repository, is untested.
- Backlog.md repositories without devkit keep only the flow plugin as it stands in ai-skills, which is no longer developed. A user who has it installed disables it, or sees two sets of skills.
