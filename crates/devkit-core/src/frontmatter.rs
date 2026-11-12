//! YAML frontmatter kept as the original text of each top-level entry.
//!
//! Reading parses one entry at a time; writing replaces only the text of the
//! entry that changed, so every other byte of the file stays as it was.

use crate::{Error, Result, yaml};
use yaml_rust2::{Yaml, YamlLoader};

/// A value devkit writes into frontmatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    List(Vec<String>),
    Int(i64),
}

/// Backlog.md's key order, used to place keys that are added.
const KEY_ORDER: &[&str] = &[
    "id",
    "title",
    "status",
    "assignee",
    "reporter",
    "created_date",
    "updated_date",
    "due_date",
    "labels",
    "milestone",
    "dependencies",
    "references",
    "documentation",
    "modified_files",
    "parent_task_id",
    "subtasks",
    "priority",
    "type",
    "project",
    "ordinal",
    "onStatusChange",
];

#[derive(Debug, Clone)]
struct Entry {
    /// `None` for text before the first key (comments, blank lines).
    key: Option<String>,
    /// The key's lines including their line endings, then any trailing
    /// blank or comment lines.
    raw: String,
}

#[derive(Debug, Clone)]
pub struct Frontmatter {
    open: String,
    entries: Vec<Entry>,
    close: String,
    eol: &'static str,
}

impl Frontmatter {
    /// Splits `src` into frontmatter and the remaining text. Returns `None`
    /// for the frontmatter when `src` does not open with a `---` line that is
    /// closed by another `---` line.
    pub(crate) fn split(src: &str) -> (Option<Frontmatter>, &str) {
        let eol = if src.contains("\r\n") { "\r\n" } else { "\n" };
        let open_len = if src.starts_with("---\n") {
            4
        } else if src.starts_with("---\r\n") {
            5
        } else {
            return (None, src);
        };
        let mut pos = open_len;
        let mut lines = Vec::new();
        while pos < src.len() {
            let end = src[pos..].find('\n').map_or(src.len(), |i| pos + i + 1);
            let line = &src[pos..end];
            if line.trim_end_matches(['\r', '\n']) == "---" {
                let fm = Frontmatter {
                    open: src[..open_len].to_string(),
                    entries: group_entries(&lines),
                    close: line.to_string(),
                    eol,
                };
                return (Some(fm), &src[end..]);
            }
            lines.push(line);
            pos = end;
        }
        (None, src)
    }

    pub(crate) fn render_into(&self, out: &mut String) {
        out.push_str(&self.open);
        for e in &self.entries {
            out.push_str(&e.raw);
        }
        out.push_str(&self.close);
    }

    /// Keys in file order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().filter_map(|e| e.key.as_deref())
    }

    pub fn contains(&self, key: &str) -> bool {
        self.find(key).is_some()
    }

    /// The parsed YAML value of `key`.
    pub fn get(&self, key: &str) -> Result<Option<Yaml>> {
        let Some(i) = self.find(key) else {
            return Ok(None);
        };
        let text = lenient(&self.entries[i].raw);
        let docs = YamlLoader::load_from_str(&text).map_err(|e| Error::Yaml {
            key: key.to_string(),
            message: e.to_string(),
        })?;
        Ok(docs.into_iter().next().map(|d| d[key].clone()))
    }

    /// `key` as a string; numbers are given in their decimal form.
    pub fn get_str(&self, key: &str) -> Result<Option<String>> {
        Ok(self.get(key)?.and_then(|y| scalar_to_string(&y)))
    }

    /// `key` as a list of strings; a single scalar is a one-item list.
    pub fn get_list(&self, key: &str) -> Result<Vec<String>> {
        Ok(match self.get(key)? {
            Some(Yaml::Array(items)) => items.iter().filter_map(scalar_to_string).collect(),
            Some(y) => scalar_to_string(&y).into_iter().collect(),
            None => Vec::new(),
        })
    }

    /// Sets `key`, replacing only that entry's text. A new key is placed
    /// after the nearest key that precedes it in Backlog.md's order, or at
    /// the end.
    pub fn set(&mut self, key: &str, value: &Value) {
        let text = render_entry(key, value, self.eol);
        if let Some(i) = self.find(key) {
            let trivia = trailing_trivia(&self.entries[i].raw).to_string();
            self.entries[i].raw = text + &trivia;
            return;
        }
        let at = self.insert_position(key);
        self.entries.insert(
            at,
            Entry {
                key: Some(key.to_string()),
                raw: text,
            },
        );
    }

    /// Removes `key`; returns whether it was present.
    pub fn remove(&mut self, key: &str) -> bool {
        match self.find(key) {
            Some(i) => {
                self.entries.remove(i);
                true
            }
            None => false,
        }
    }

    fn find(&self, key: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.key.as_deref() == Some(key))
    }

    fn insert_position(&self, key: &str) -> usize {
        if let Some(rank) = KEY_ORDER.iter().position(|k| *k == key) {
            for prev in KEY_ORDER[..rank].iter().rev() {
                if let Some(i) = self.find(prev) {
                    return i + 1;
                }
            }
            if let Some(first) = self.entries.iter().position(|e| e.key.is_some()) {
                return first;
            }
        }
        self.entries.len()
    }
}

/// Quotes unquoted `@handle` values under `assignee` and `reporter`, which
/// Backlog.md writes and tolerates although they are not valid YAML.
fn lenient(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for line in raw.split_inclusive('\n') {
        let content = line.trim_end_matches(['\r', '\n']);
        let ending = &line[content.len()..];
        let indent = content.len() - content.trim_start().len();
        let rest = &content[indent..];
        let key_len = ["assignee:", "reporter:"]
            .iter()
            .find(|k| rest.starts_with(**k))
            .map(|k| k.len());
        let Some(key_len) = key_len else {
            out.push_str(line);
            continue;
        };
        let prefix = &content[..indent + key_len];
        let value = rest[key_len..].trim();
        let fixed = if let Some(list) = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            let items: Vec<String> = list
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| {
                    if s.starts_with('@') {
                        quote(s)
                    } else {
                        s.to_string()
                    }
                })
                .collect();
            format!("{prefix} [{}]", items.join(", "))
        } else if !value.is_empty() && !value.starts_with(['[', '\'', '"', '-']) {
            format!("{prefix} {}", quote(value))
        } else {
            content.to_string()
        };
        out.push_str(&fixed);
        out.push_str(ending);
    }
    out
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn group_entries(lines: &[&str]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for line in lines {
        match top_level_key(line) {
            Some(key) => entries.push(Entry {
                key: Some(key.to_string()),
                raw: line.to_string(),
            }),
            None => match entries.last_mut() {
                Some(e) => e.raw.push_str(line),
                None => entries.push(Entry {
                    key: None,
                    raw: line.to_string(),
                }),
            },
        }
    }
    entries
}

/// The key of a line that starts a top-level mapping entry.
fn top_level_key(line: &str) -> Option<&str> {
    let colon = line.find(':')?;
    let key = &line[..colon];
    let mut chars = key.chars();
    let first = chars.next()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    let after = &line[colon + 1..];
    (after.is_empty() || after.starts_with([' ', '\t', '\r', '\n'])).then_some(key)
}

/// Blank and column-0 comment lines at the end of an entry; they separate
/// entries rather than belong to a value, so they survive a `set`.
fn trailing_trivia(raw: &str) -> &str {
    let mut start = raw.len();
    let mut lines: Vec<(usize, &str)> = Vec::new();
    let mut pos = 0;
    while pos < raw.len() {
        let end = raw[pos..].find('\n').map_or(raw.len(), |i| pos + i + 1);
        lines.push((pos, &raw[pos..end]));
        pos = end;
    }
    for (i, (offset, line)) in lines.iter().enumerate().rev() {
        let t = line.trim_end_matches(['\r', '\n']);
        if i > 0 && (t.trim().is_empty() || t.starts_with('#')) {
            start = *offset;
        } else {
            break;
        }
    }
    &raw[start..]
}

fn render_entry(key: &str, value: &Value, eol: &str) -> String {
    match value {
        Value::Str(s) => format!("{key}: {}{eol}", yaml::scalar(s)),
        Value::Int(n) => format!("{key}: {n}{eol}"),
        Value::List(items) if items.is_empty() => format!("{key}: []{eol}"),
        Value::List(items) => {
            let mut out = format!("{key}:{eol}");
            for item in items {
                out.push_str(&format!("  - {}{eol}", yaml::scalar(item)));
            }
            out
        }
    }
}

fn scalar_to_string(y: &Yaml) -> Option<String> {
    match y {
        Yaml::String(s) | Yaml::Real(s) => Some(s.clone()),
        Yaml::Integer(n) => Some(n.to_string()),
        Yaml::Boolean(b) => Some(b.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "---\nid: TASK-1\ntitle: >-\n  Long\n  title\nlabels:\n  - feat\n\n# note\nextra: 1\n---\nbody\n";

    fn fm() -> Frontmatter {
        Frontmatter::split(SRC).0.unwrap()
    }

    fn render(fm: &Frontmatter) -> String {
        let mut s = String::new();
        fm.render_into(&mut s);
        s
    }

    #[test]
    fn splits_and_reads_entries() {
        let (fm, rest) = Frontmatter::split(SRC);
        let fm = fm.unwrap();
        assert_eq!(rest, "body\n");
        assert_eq!(
            fm.keys().collect::<Vec<_>>(),
            ["id", "title", "labels", "extra"]
        );
        assert_eq!(fm.get_str("title").unwrap().unwrap(), "Long title");
        assert_eq!(fm.get_list("labels").unwrap(), ["feat"]);
        assert_eq!(fm.get_str("extra").unwrap().unwrap(), "1");
    }

    #[test]
    fn set_keeps_separating_trivia() {
        let mut fm = fm();
        fm.set("labels", &Value::List(vec!["fix".into(), "@x".into()]));
        assert_eq!(
            render(&fm),
            "---\nid: TASK-1\ntitle: >-\n  Long\n  title\nlabels:\n  - fix\n  - '@x'\n\n# note\nextra: 1\n---\n"
        );
    }

    #[test]
    fn new_key_follows_backlog_order() {
        let mut fm = fm();
        fm.set("status", &Value::Str("To Do".into()));
        fm.set("zzz", &Value::List(vec![]));
        let keys: Vec<_> = fm.keys().collect();
        assert_eq!(keys, ["id", "title", "status", "labels", "extra", "zzz"]);
    }

    #[test]
    fn unquoted_handles_read_as_backlog_reads_them() {
        let src = "---\nassignee: @MrLesk\nreporter: [@a, \"b\"]\n---\n";
        let fm = Frontmatter::split(src).0.unwrap();
        assert_eq!(fm.get_list("assignee").unwrap(), ["@MrLesk"]);
        assert_eq!(fm.get_list("reporter").unwrap(), ["@a", "b"]);
    }

    #[test]
    fn unterminated_frontmatter_is_body() {
        let (fm, rest) = Frontmatter::split("---\nid: x\n");
        assert!(fm.is_none());
        assert_eq!(rest, "---\nid: x\n");
    }
}
