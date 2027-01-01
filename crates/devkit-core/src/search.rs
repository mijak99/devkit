//! Text search over tickets, requirements, ADRs and design documents
//! (WEB-006, CLI-009), shared by `devkit search` and the web UI.

use crate::Workspace;
use crate::item::{Item, Kind, TicketFields};
use crate::workspace::stamp;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

/// The kinds search covers, in result order.
pub const KINDS: [Kind; 4] = [Kind::Ticket, Kind::Requirement, Kind::Adr, Kind::Design];

/// The ticket filters; a ticket matches when it matches every one set,
/// ignoring case.
#[derive(Default)]
pub struct Filter {
    pub status: Option<String>,
    pub label: Option<String>,
    pub milestone: Option<String>,
    pub assignee: Option<String>,
    pub priority: Option<String>,
    pub release: Option<String>,
}

impl Filter {
    pub fn is_set(&self) -> bool {
        [
            &self.status,
            &self.label,
            &self.milestone,
            &self.assignee,
            &self.priority,
            &self.release,
        ]
        .iter()
        .any(|f| f.is_some())
    }

    pub fn matches(&self, t: Option<&TicketFields>) -> bool {
        let t = t.cloned().unwrap_or_default();
        let same = |w: &String, h: &String| h.trim().eq_ignore_ascii_case(w.trim());
        let one = |want: &Option<String>, have: &Option<String>| {
            want.as_ref()
                .is_none_or(|w| have.as_ref().is_some_and(|h| same(w, h)))
        };
        let any = |want: &Option<String>, have: &[String]| {
            want.as_ref()
                .is_none_or(|w| have.iter().any(|h| same(w, h)))
        };
        one(&self.status, &t.status)
            && one(&self.milestone, &t.milestone)
            && one(&self.priority, &t.priority)
            && one(&self.release, &t.release)
            && any(&self.label, &t.labels)
            && any(&self.assignee, &t.assignee)
    }
}

/// What to search for, and where.
pub struct Query {
    /// Each word with the other way to write it, if any (`dashed`).
    words: Vec<Vec<String>>,
    kinds: Vec<Kind>,
    systems: Vec<String>,
    filter: Filter,
}

impl Query {
    /// Every word of `text` must occur in an item. A set filter limits the
    /// search to tickets; otherwise `kind` names the one kind to search, or
    /// all of them. Fails for a kind search does not cover.
    pub fn new(
        text: &str,
        kind: Option<&str>,
        systems: Vec<String>,
        filter: Filter,
    ) -> Result<Query, String> {
        let kinds = match kind {
            _ if filter.is_set() => vec![Kind::Ticket],
            Some(k) => vec![
                Kind::from_name(k)
                    .filter(|k| KINDS.contains(k))
                    .ok_or_else(|| format!("cannot search kind `{k}`"))?,
            ],
            None => KINDS.to_vec(),
        };
        let words = text
            .to_lowercase()
            .split_whitespace()
            .map(|w| {
                [Some(w.to_string()), dashed(w)]
                    .into_iter()
                    .flatten()
                    .collect()
            })
            .collect();
        Ok(Query {
            words,
            kinds,
            systems,
            filter,
        })
    }
}

/// `web006` as `web-006`: a word of letters then digits may be an ID written
/// without its dash.
fn dashed(word: &str) -> Option<String> {
    let at = word.find(|c: char| c.is_ascii_digit())?;
    let (code, number) = word.split_at(at);
    let id = !code.is_empty()
        && code.chars().all(char::is_alphabetic)
        && number.chars().all(|c| c.is_ascii_digit());
    id.then(|| format!("{code}-{number}"))
}

/// An item that matched, with the first line of its text holding a word.
pub struct Hit<'a> {
    pub item: &'a Item,
    pub snippet: String,
}

/// An item's text as written: a requirement's section, a commit's message,
/// any other item's file.
pub fn content(ws: &Workspace, item: &Item) -> Result<String, String> {
    if item.kind == Kind::Commit {
        return crate::git::git(&ws.root, &["show", "-s", "--format=%B", &item.id]);
    }
    let text =
        read(&ws.root.join(&item.path)).map_err(|e| format!("{}: {e}", item.path.display()))?;
    Ok(if item.kind == Kind::Requirement {
        section(&text, item.line)
    } else {
        text.to_string()
    })
}

/// A file's modification time and length when it was read, and its text.
type Texts = Mutex<HashMap<PathBuf, ((i64, u64), Arc<str>)>>;
static TEXTS: LazyLock<Texts> = LazyLock::new(Mutex::default);

/// The text of `path`, kept for the life of the process and read again when
/// the file's modification time or length differs, as the index does.
// ponytail: entries of moved or deleted files stay until the process ends; evict if a long `serve` grows too large.
fn read(path: &Path) -> std::io::Result<Arc<str>> {
    // Stamp first: a write in between makes the next call read again.
    let now = stamp(Some(std::fs::metadata(path)?));
    if let Some((at, text)) = TEXTS.lock().unwrap().get(path)
        && *at == now
        && now.0 != 0
    {
        return Ok(text.clone());
    }
    let text: Arc<str> = std::fs::read_to_string(path)?.into();
    TEXTS
        .lock()
        .unwrap()
        .insert(path.to_path_buf(), (now, text.clone()));
    Ok(text)
}

/// The heading on 1-based `line` and what follows it up to the next heading
/// of the same or a higher level.
/// A `#` line inside a fenced code block is code, not a heading.
fn section(text: &str, line: usize) -> String {
    let level = |l: &str| {
        let n = l.chars().take_while(|c| *c == '#').count();
        (n > 0 && l[n..].starts_with(' ')).then_some(n)
    };
    let mut lines = text.lines().skip(line.saturating_sub(1));
    let Some(head) = lines.next() else {
        return String::new();
    };
    let top = level(head).unwrap_or(1);
    let mut out = vec![head];
    let mut fenced = false;
    out.extend(lines.take_while(|l| {
        let t = l.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fenced = !fenced;
            return true;
        }
        fenced || level(l).is_none_or(|n| n > top)
    }));
    out.join("\n").trim_end().to_string()
}

/// The line holding the first of `words` found in `text`, cut to 160
/// characters around the match.
fn snippet(text: &str, words: &[Vec<String>]) -> String {
    let Some((line, at)) = text.lines().find_map(|l| {
        let low = l.to_lowercase();
        words
            .iter()
            .flatten()
            .find_map(|w| low.find(w.as_str()))
            .map(|at| (l.trim(), low[..at].chars().count()))
    }) else {
        return String::new();
    };
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= 160 {
        return line.to_string();
    }
    let start = at.saturating_sub(60).min(chars.len() - 160);
    let cut: String = chars[start..start + 160].iter().collect();
    let more = |b: bool| if b { "…" } else { "" };
    format!(
        "{}{cut}{}",
        more(start > 0),
        more(start + 160 < chars.len())
    )
}

/// Every word of the query, in any order and ignoring case, in an item's ID,
/// title or text; a word such as `web006` also matches `web-006`. The item
/// whose ID is the whole query first, then title matches, then by kind, ID
/// number, ID and system. No words and no filter find nothing; a filter alone lists the
/// matching tickets without reading their files.
pub fn search<'a>(ws: &'a Workspace, q: &Query) -> Vec<Hit<'a>> {
    if q.words.is_empty() && !q.filter.is_set() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for item in &ws.items {
        if !q.kinds.contains(&item.kind)
            || !q.systems.contains(&item.system)
            || (item.kind == Kind::Ticket && !q.filter.matches(item.ticket.as_ref()))
        {
            continue;
        }
        let title = format!("{} {}", item.id, item.title).to_lowercase();
        // An unreadable file is searched by its ID and title only.
        let text = if q.words.is_empty() {
            String::new()
        } else {
            content(ws, item).unwrap_or_default()
        };
        let low = text.to_lowercase();
        let holds = |text: &str, w: &[String]| w.iter().any(|w| text.contains(w));
        if !q.words.iter().all(|w| holds(&title, w) || holds(&low, w)) {
            continue;
        }
        let title_hit = !q.words.is_empty() && q.words.iter().all(|w| holds(&title, w));
        let id = item.id.to_lowercase();
        let named = matches!(&q.words[..], [w] if w.contains(&id));
        let rank = KINDS.iter().position(|k| *k == item.kind);
        let number = item
            .id
            .rsplit('-')
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(u64::MAX);
        let key = (
            !named,
            !title_hit,
            rank,
            number,
            item.id.clone(),
            item.system.clone(),
        );
        hits.push((
            key,
            Hit {
                item,
                snippet: snippet(&text, &q.words),
            },
        ));
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0));
    hits.into_iter().map(|(_, h)| h).collect()
}

#[cfg(test)]
mod tests {
    use super::section;

    // CLI-009: a requirement's text runs to the next heading, but a `#`
    // line in a code block is not one.
    #[test]
    fn a_section_does_not_end_at_a_heading_in_a_code_fence() {
        let text = "### A\nbefore\n```\n# not a heading\n```\nafter\n### B\nother\n";
        assert_eq!(
            section(text, 1),
            "### A\nbefore\n```\n# not a heading\n```\nafter"
        );
        assert_eq!(section("### A\nx\n### B\ny\n", 1), "### A\nx");
    }
}
