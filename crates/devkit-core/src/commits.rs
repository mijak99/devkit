//! What a commit message refers to (GIT-001, GIT-002, GIT-004), shared by
//! history reading, `check` and the commit-msg hook (GIT-003).

use crate::Workspace;
use crate::git;
use crate::item::Kind;
use std::collections::BTreeSet;
use std::path::Path;

/// One reference in a commit message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// `Task`, `Req`, `ADR`, or empty for `[REF]` in the subject.
    pub key: &'static str,
    pub text: String,
    /// Indices into `Workspace::items`.
    pub targets: Vec<usize>,
    /// Why the reference is not acceptable, if it is not.
    pub problem: Option<String>,
}

/// The references in `message` of a commit changing `files` (relative to
/// the root). An unqualified reference resolves in the one system owning
/// the changed files, or in the only system when there is one (GIT-002);
/// in a commit spanning systems it must be written `system:ID`, though it
/// still gets its targets when exactly one of those systems has the ID. An
/// ID a ticket was renumbered from resolves to that ticket. Subject items
/// that do not look like IDs, such as `[skip ci]`, are not references.
pub fn references(ws: &Workspace, message: &str, files: &[String]) -> Vec<Reference> {
    let mut systems: BTreeSet<&str> = files
        .iter()
        .filter_map(|f| ws.system_of(Path::new(f)).map(|s| s.name.as_str()))
        .collect();
    if systems.is_empty() && ws.config.systems.len() == 1 {
        systems.insert(&ws.config.systems[0].name);
    }
    git::message_refs(message)
        .into_iter()
        .filter(|(key, r)| !key.is_empty() || looks_like_id(r))
        .map(|(key, text)| {
            let (targets, problem) = resolve(ws, &systems, &text);
            let problem = problem.or_else(|| {
                targets.is_empty().then(|| {
                    if key.is_empty() {
                        format!("[{text}] in the subject names no item")
                    } else {
                        format!("`{key}: {text}` names no item")
                    }
                })
            });
            Reference {
                key,
                text,
                targets,
                problem,
            }
        })
        .collect()
}

fn resolve(ws: &Workspace, systems: &BTreeSet<&str>, r: &str) -> (Vec<usize>, Option<String>) {
    let lookup = |system: &str, id: &str| {
        let found = ws.indices(system, id).unwrap_or_default();
        if found.is_empty() {
            renumbered(ws, system, id)
        } else {
            found
        }
    };
    if let Some((s, id)) = r.split_once(':') {
        let s = s.trim();
        if ws.system(s).is_none() {
            return (
                Vec::new(),
                Some(format!("`{r}` names the unknown system `{s}`")),
            );
        }
        return (lookup(s, id.trim()), None);
    }
    // With no system's files changed, any system may hold the ID.
    let candidates: Vec<&str> = if systems.is_empty() {
        ws.config.systems.iter().map(|s| s.name.as_str()).collect()
    } else {
        systems.iter().copied().collect()
    };
    let found: Vec<Vec<usize>> = candidates
        .iter()
        .map(|s| lookup(s, r))
        .filter(|v| !v.is_empty())
        .collect();
    let problem = (systems.len() != 1).then(|| {
        let names: Vec<&str> = systems.iter().copied().collect();
        let place = if names.is_empty() {
            "no system's files".to_string()
        } else {
            format!("files in {}", names.join(", "))
        };
        format!("`{r}` must be written system:ID, as the commit changes {place}")
    });
    match found.as_slice() {
        [one] => (one.clone(), problem),
        _ => (Vec::new(), problem),
    }
}

/// Tickets in `system` renumbered from `id`.
fn renumbered(ws: &Workspace, system: &str, id: &str) -> Vec<usize> {
    (0..ws.items.len())
        .filter(|&n| {
            let i = &ws.items[n];
            i.system == system
                && i.kind == Kind::Ticket
                && i.ticket
                    .as_ref()
                    .is_some_and(|t| t.renumbered_from.iter().any(|o| o.eq_ignore_ascii_case(id)))
        })
        .collect()
}

/// `CODE-12` or `system:CODE-12`.
pub(crate) fn looks_like_id(r: &str) -> bool {
    let id = r.rsplit(':').next().unwrap_or(r);
    id.rsplit_once('-').is_some_and(|(c, n)| {
        !c.is_empty() && !n.is_empty() && n.chars().all(|d| d.is_ascii_digit())
    })
}

/// Whether the references name a ticket: a `Task:` trailer, or a subject
/// item resolving to a ticket or draft.
pub fn has_task(ws: &Workspace, refs: &[Reference]) -> bool {
    refs.iter().any(|r| {
        r.key == "Task"
            || (r.key.is_empty()
                && r.targets
                    .iter()
                    .any(|t| matches!(ws.items[*t].kind, Kind::Ticket | Kind::Draft)))
    })
}

/// A commit-msg hook's message file as git will commit it: comment lines
/// dropped, and everything from the scissors line of `commit -v` on.
pub fn hook_message(raw: &str) -> String {
    raw.lines()
        .take_while(|l| !l.starts_with("# ------------------------ >8 ------------------------"))
        .filter(|l| !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_message_drops_comments_and_diff() {
        let raw = "feat: x\n\nTask: TASK-1\n# Please enter the commit message\n# ------------------------ >8 ------------------------\ndiff --git a/x b/x\n+Task: TASK-99\n";
        assert_eq!(hook_message(raw), "feat: x\n\nTask: TASK-1");
    }
}
