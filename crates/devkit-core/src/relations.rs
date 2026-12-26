//! Typed, directed relations between items, and where tickets and documents
//! declare them.

use crate::config::within;
use crate::{Frontmatter, Result, Value};
use pulldown_cmark::{Event, LinkType, Parser, Tag};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Item kinds a relation type may name at either end.
pub const KINDS: &[&str] = &[
    "ticket",
    "draft",
    "milestone",
    "requirement",
    "adr",
    "design",
    "commit",
    "test",
    "any",
];

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RelationType {
    pub name: String,
    pub reverse: String,
    pub from: Vec<String>,
    pub to: Vec<String>,
}

/// The default relation types (LINK-002).
pub fn default_types() -> Vec<RelationType> {
    let t = |name: &str, reverse: &str, from: &[&str], to: &[&str]| RelationType {
        name: name.into(),
        reverse: reverse.into(),
        from: from.iter().map(|s| s.to_string()).collect(),
        to: to.iter().map(|s| s.to_string()).collect(),
    };
    vec![
        t("blocks", "blocked by", &["ticket"], &["ticket"]),
        t("parent", "child", &["ticket"], &["ticket"]),
        t("relates", "relates", &["any"], &["any"]),
        t("refines", "refined by", &["requirement"], &["requirement"]),
        t("uses", "used by", &["requirement"], &["requirement"]),
        t("supersedes", "superseded by", &["adr"], &["adr"]),
        t(
            "implements",
            "implemented by",
            &["commit"],
            &["ticket", "requirement"],
        ),
        t("verifies", "verified by", &["test"], &["requirement"]),
        t(
            "changes",
            "changed by",
            &["ticket"],
            &["requirement", "adr", "design"],
        ),
        t("covers", "covered by", &["adr", "design"], &["requirement"]),
        t("cites", "cited by", &["design"], &["adr"]),
    ]
}

/// One end of a relation: an item (index into `Workspace::items`), or a
/// reference that names no item, kept as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Item(usize),
    Missing(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    /// The type's name; the relation reads `from <name> to`.
    pub name: String,
    pub from: End,
    pub to: End,
    /// Where it is declared, relative to the root, and the 1-based line.
    pub path: PathBuf,
    pub line: usize,
}

/// A relation seen from one of its items (LINK-006).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link<'a> {
    /// The type's name when the item is the source, its reverse name when
    /// the item is the target.
    pub name: &'a str,
    pub other: &'a End,
    pub relation: &'a Relation,
}

/// The `Key: value` lines directly after line `heading` (0-based), as
/// (1-based line, key, value).
pub(crate) fn header_lines<'a>(
    lines: &[&'a str],
    heading: usize,
) -> Vec<(usize, &'a str, &'a str)> {
    lines
        .iter()
        .enumerate()
        .skip(heading + 1)
        .map_while(|(i, l)| {
            let (k, v) = l.split_once(": ")?;
            let key = !k.is_empty() && k.chars().all(|c| c.is_ascii_alphabetic() || c == ' ');
            key.then_some((i + 1, k, v.trim()))
        })
        .collect()
}

/// The relation a header key names: `Specs` is `covers`, any other key is
/// the type or reverse name it spells.
pub(crate) fn header_relation(key: &str) -> String {
    let k = key.trim().to_lowercase();
    if k == "specs" { "covers".into() } else { k }
}

/// A Markdown link to a file of the repository.
pub(crate) struct FileLink {
    /// 1-based.
    pub line: usize,
    /// The bytes of `[text](target)` in the source.
    pub span: Range<usize>,
    /// The file it points at, relative to the root.
    pub path: PathBuf,
}

/// The inline links in the Markdown `src`, the file at `doc`, whose target
/// is a path; as CommonMark reads them, so none from code or images.
pub(crate) fn file_links(doc: &Path, src: &str) -> Vec<FileLink> {
    let base = doc.parent().unwrap_or(Path::new(""));
    Parser::new(src)
        .into_offset_iter()
        .filter_map(|(event, span)| {
            let Event::Start(Tag::Link {
                link_type: LinkType::Inline,
                dest_url,
                ..
            }) = event
            else {
                return None;
            };
            let target = percent_decode(dest_url.split('#').next()?);
            Some(FileLink {
                line: src[..span.start].matches('\n').count() + 1,
                path: within(base, &target)?,
                span,
            })
        })
        .collect()
}

/// `%20` and the like as the characters they stand for.
fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        let hex = |n: usize| tail.get(n).and_then(|c| char::from(*c).to_digit(16));
        if let (b'%', Some(hi), Some(lo)) = (b, hex(0), hex(1)) {
            out.push((hi * 16 + lo) as u8);
            rest = &tail[2..];
        } else {
            out.push(b);
            rest = tail;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A `relations:` entry `<type> <ref>`: the type may contain spaces, the
/// reference is the last word.
pub(crate) fn parse_entry(entry: &str) -> Option<(&str, &str)> {
    let (name, reference) = entry.trim().rsplit_once(char::is_whitespace)?;
    Some((name.trim(), reference))
}

/// The references a ticket gives as blocking it, as written: its
/// `dependencies` and the `blocked by` entries of its `relations:`. What
/// `set_blockers` takes.
pub fn blockers(fm: &Frontmatter) -> Vec<String> {
    let mut out = fm.get_list("dependencies").unwrap_or_default();
    let relations = fm.get_list("relations").unwrap_or_default();
    out.extend(relations.iter().filter_map(|e| {
        let (name, reference) = parse_entry(e)?;
        name.eq_ignore_ascii_case("blocked by")
            .then(|| reference.to_string())
    }));
    out
}

/// Sets the tickets a ticket of `system` is blocked by: references within
/// the system go to Backlog.md's `dependencies`, others to `blocked by`
/// entries in `relations:` (LINK-003). Other `relations:` entries are kept.
pub fn set_blockers(fm: &mut Frontmatter, system: &str, refs: &[String]) -> Result<()> {
    let mut local = Vec::new();
    let mut remote = Vec::new();
    for r in refs.iter().map(|r| r.trim()).filter(|r| !r.is_empty()) {
        match r.split_once(':') {
            Some((s, id)) if s.trim() == system => local.push(id.trim().to_string()),
            Some(_) => remote.push(format!("blocked by {r}")),
            None => local.push(r.to_string()),
        }
    }
    fm.set("dependencies", &Value::List(local));
    let had = fm.contains("relations");
    let mut entries = fm.get_list("relations")?;
    entries.retain(|e| parse_entry(e).is_none_or(|(n, _)| !n.eq_ignore_ascii_case("blocked by")));
    entries.extend(remote);
    if had || !entries.is_empty() {
        fm.set("relations", &Value::List(entries));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TicketDoc;

    #[test]
    fn header_lines_stop_at_body() {
        let lines = ["# T", "Status: Accepted", "Specs: A-1, B", "", "Uses: X-1"];
        let h = header_lines(&lines, 0);
        assert_eq!(h, [(2, "Status", "Accepted"), (3, "Specs", "A-1, B")]);
        assert_eq!(header_relation("Specs"), "covers");
        assert_eq!(header_relation("Superseded by"), "superseded by");
    }

    #[test]
    fn entries_split_at_last_word() {
        assert_eq!(
            parse_entry("blocked by worker:TASK-3"),
            Some(("blocked by", "worker:TASK-3"))
        );
        assert_eq!(parse_entry("relates"), None);
    }

    // LINK-003
    #[test]
    fn blockers_split_local_and_remote() {
        let mut doc = TicketDoc::parse(
            "---\nid: TASK-1\ndependencies: []\nrelations:\n  - relates TASK-9\n  - blocked by x:TASK-2\n---\n",
        );
        let fm = doc.frontmatter_mut().unwrap();
        let refs = [
            "TASK-2".to_string(),
            "app:TASK-3".into(),
            "worker:TASK-4".into(),
        ];
        set_blockers(fm, "app", &refs).unwrap();
        assert_eq!(fm.get_list("dependencies").unwrap(), ["TASK-2", "TASK-3"]);
        assert_eq!(
            fm.get_list("relations").unwrap(),
            ["relates TASK-9", "blocked by worker:TASK-4"]
        );
        assert_eq!(blockers(fm), ["TASK-2", "TASK-3", "worker:TASK-4"]);
    }
}
