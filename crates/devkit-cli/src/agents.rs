//! Agent guidance: the `instructions` command and `init`'s marked blocks
//! (AGENT-003, AGENT-004). The guide is the `devkit` skill, so both say
//! the same thing.

use std::path::Path;

/// The `devkit` skill, frontmatter included.
pub const SKILL: &str = include_str!("../../../skills/devkit/SKILL.md");

const BEGIN: &str = "<!-- devkit:begin -->";
const END: &str = "<!-- devkit:end -->";

/// The guide without the skill's frontmatter, or the `## ` section whose
/// heading is `topic`, ignoring case.
pub fn instructions(topic: Option<&str>) -> Result<String, String> {
    let body = SKILL
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .map_or(SKILL, |(_, b)| b)
        .trim_start();
    let Some(topic) = topic else {
        return Ok(body.to_string());
    };
    let sections: Vec<&str> = body.split("\n## ").skip(1).collect();
    sections
        .iter()
        .find(|s| {
            s.lines()
                .next()
                .is_some_and(|h| h.trim().eq_ignore_ascii_case(topic))
        })
        .map(|s| format!("## {}", s.trim_end()) + "\n")
        .ok_or_else(|| {
            let names: Vec<&str> = sections.iter().filter_map(|s| s.lines().next()).collect();
            format!(
                "no topic `{topic}`; topics: {}",
                names.join(", ").to_lowercase()
            )
        })
}

/// `text` with devkit's block replaced, or appended when it has none.
pub fn with_block(text: &str) -> String {
    let block = format!(
        "{BEGIN}\n## devkit\n\nThis repository keeps tickets, specs and ADRs with devkit. The flow skills give the devkit commands and commit trailers a ticket needs; run `devkit instructions <topic>` only for what they do not cover. Without those skills, run `devkit instructions` before running devkit or writing commit messages.\n{END}\n"
    );
    if let Some(start) = text.find(BEGIN)
        && let Some(len) = text[start..].find(END)
    {
        let mut end = start + len + END.len();
        if text[end..].starts_with('\n') {
            end += 1;
        }
        return format!("{}{block}{}", &text[..start], &text[end..]);
    }
    let sep = match text {
        "" => "",
        t if t.ends_with("\n\n") => "",
        t if t.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    format!("{text}{sep}{block}")
}

/// The `devkit.toml` for a folder: this binary's schema, the flow profile and
/// one system named after the folder.
fn default_config(root: &Path) -> String {
    let name: String = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let name = if name.is_empty() { "project" } else { &name };
    format!(
        "schema = {}
profile = \"flow@1\"

[[system]]
name = \"{name}\"
path = \".\"
tag = \"v{{version}}\"
",
        devkit_core::migrate::SCHEMA
    )
}

/// The statuses the flow skills use; Backlog.md's defaults have no Review.
const BACKLOG_CONFIG: &str = "statuses: [\"To Do\", \"In Progress\", \"Review\", \"Done\"]\n";

/// `text` with `.devkit/` added unless a line already ignores the folder.
fn with_ignore(text: &str) -> String {
    let covered = text
        .lines()
        .any(|l| matches!(l.trim(), ".devkit" | ".devkit/" | "/.devkit" | "/.devkit/"));
    match (covered, text.is_empty() || text.ends_with('\n')) {
        (true, _) => text.to_string(),
        (false, true) => format!("{text}.devkit/\n"),
        (false, false) => format!("{text}\n.devkit/\n"),
    }
}

/// Writes a default `devkit.toml` when `root` has none, with a
/// `backlog/config.yml` unless one exists (AGENT-009), then the block into
/// `AGENTS.md` and `CLAUDE.md`, creating them when missing; returns a line
/// per file.
pub fn init(root: &Path) -> Result<String, String> {
    let mut out = String::new();
    let config = root.join("devkit.toml");
    out += &if config.exists() {
        "devkit.toml: unchanged
"
        .to_string()
    } else {
        const PATH: &str = "backlog/config.yml";
        let backlog = root.join(PATH);
        let what = if backlog.exists() {
            "unchanged"
        } else {
            std::fs::create_dir_all(root.join("backlog"))
                .and_then(|()| std::fs::write(&backlog, BACKLOG_CONFIG))
                .map_err(|e| format!("{PATH}: {e}"))?;
            "created"
        };
        // Last, so that a failure above is repaired by running init again.
        std::fs::write(&config, default_config(root)).map_err(|e| format!("devkit.toml: {e}"))?;
        format!("devkit.toml: created\n{PATH}: {what}\n")
    };
    let ignore = root.join(".gitignore");
    if let Ok(old) = std::fs::read_to_string(&ignore) {
        let new = with_ignore(&old);
        let what = if new == old { "unchanged" } else { "updated" };
        if new != old {
            std::fs::write(&ignore, &new).map_err(|e| format!(".gitignore: {e}"))?;
        }
        out += &format!(".gitignore: {what}\n");
    }
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let path = root.join(name);
        let old = match std::fs::read_to_string(&path) {
            Ok(t) => Some(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{name}: {e}")),
        };
        let new = with_block(old.as_deref().unwrap_or(""));
        let what = match &old {
            None => "created",
            Some(o) if *o == new => "unchanged",
            Some(_) => "updated",
        };
        if old.as_deref() != Some(new.as_str()) {
            std::fs::write(&path, &new).map_err(|e| format!("{name}: {e}"))?;
        }
        out += &format!("{name}: {what}\n");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // AGENT-004
    #[test]
    fn block_is_added_once_and_replaced() {
        let rules = "# Project\n\nRule one.\n";
        let once = with_block(rules);
        assert!(once.starts_with("# Project\n\nRule one.\n\n<!-- devkit:begin -->\n"));
        assert_eq!(with_block(&once), once);
        let stale = once.replace("This repository", "Old text. This repository") + "Tail.\n";
        assert!(stale.contains("Old text."));
        assert_eq!(with_block(&stale), once.clone() + "Tail.\n");
        assert_eq!(with_block("").matches(BEGIN).count(), 1);
    }

    // AGENT-006
    #[test]
    fn ignore_line_is_added_once() {
        assert_eq!(with_ignore("/target\n"), "/target\n.devkit/\n");
        assert_eq!(with_ignore("/target"), "/target\n.devkit/\n");
        assert_eq!(with_ignore(""), ".devkit/\n");
        for covered in [".devkit\n", "a\n/.devkit/\n", "  .devkit/  \n"] {
            assert_eq!(with_ignore(covered), covered);
        }
    }

    // AGENT-003
    #[test]
    fn instructions_come_from_the_skill() {
        let all = instructions(None).unwrap();
        assert!(all.starts_with("# devkit\n") && SKILL.ends_with(&all));
        let c = instructions(Some("Commits")).unwrap();
        assert!(c.starts_with("## Commits\n") && !c.contains("## Check"));
        assert!(instructions(Some("nope")).unwrap_err().contains("commits"));
    }
}
