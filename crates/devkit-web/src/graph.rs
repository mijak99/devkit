//! WEB-014: an item's relations as mermaid source, which the page draws
//! inline so its nodes can link (ADR 0020). Every piece of file text goes in
//! as entity codes, so only this module decides the diagram's structure.

use devkit_core::Workspace;
use devkit_core::relations::{End, Link};
use serde_json::{Value as Json, json};
use std::collections::HashMap;
use std::fmt::Write;

/// Related ends drawn at most; the rest are counted.
const LIMIT: usize = 25;
/// Types whose source is the later artifact (a commit implements a ticket,
/// a test verifies a requirement), drawn reversed so the graph reads in the
/// order the work happens.
// ponytail: names, not a field on the type; add one if custom types need it.
const LATER_FIRST: &[&str] = &["implements", "verifies", "covers", "supersedes"];
/// Characters of a title kept in a node's label.
const TITLE: usize = 40;

/// `{source, omitted}` for the item `n` with `links`, or null without links.
pub fn graph(ws: &Workspace, n: usize, links: &[Link]) -> Json {
    if links.is_empty() {
        return Json::Null;
    }
    let qualified = ws.config.systems.len() > 1;
    let status = |i: usize| ws.items[i].ticket.as_ref()?.status.as_deref();
    let label = |i: usize| {
        let it = &ws.items[i];
        let id = if qualified && !it.system.is_empty() {
            format!("{}:{}", it.system, it.id)
        } else {
            it.id.clone()
        };
        let mut title: String = it.title.chars().take(TITLE).collect();
        if it.title.chars().count() > TITLE {
            title.push('…');
        }
        let mut s = text(&format!("{id}: {title}"));
        if let Some(st) = status(i) {
            s += "<br>"; // ours, not file text: the one markup a label holds
            s += &text(&format!("[{st}]"));
        }
        s
    };
    // A ticket is done in its system's last configured status, as planning counts it.
    let mut last: HashMap<&str, Option<String>> = HashMap::new();
    let mut done = |i: usize| {
        let it = &ws.items[i];
        let Some(st) = status(i) else { return false };
        let last = last.entry(&it.system).or_insert_with(|| {
            let sys = ws.config.systems.iter().find(|s| s.name == it.system)?;
            ws.backlog_config(sys).ok()?.statuses.last().cloned()
        });
        last.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(st))
    };
    let mut ends: Vec<&End> = Vec::new();
    // (end, name, incoming). An incoming edge points at the item, from the
    // left, so it carries the type's own name: `TASK-1 blocks` this item.
    let mut edges: Vec<(usize, &str, bool)> = Vec::new();
    let mut omitted = 0;
    for l in links {
        let incoming = !std::ptr::eq(l.other, &l.relation.to);
        let (name, incoming) = match ws.config.relation(&l.relation.name) {
            Some((t, _)) if LATER_FIRST.contains(&t.name.as_str()) => {
                (t.reverse.as_str(), !incoming)
            }
            Some((t, _)) if incoming => (t.name.as_str(), incoming),
            _ => (l.name, incoming),
        };
        let k = match ends.iter().position(|e| *e == l.other) {
            Some(k) => k,
            None if ends.len() < LIMIT => {
                ends.push(l.other);
                ends.len() - 1
            }
            None => {
                omitted += 1;
                ends.push(l.other); // counted once; never drawn
                continue;
            }
        };
        if k < LIMIT && !edges.contains(&(k, name, incoming)) {
            edges.push((k, name, incoming));
        }
    }
    let mut s = format!("flowchart LR\n  n0[\"{}\"]\n", label(n));
    let mut done_nodes: Vec<usize> = Vec::new();
    if done(n) {
        done_nodes.push(0);
    }
    for (k, e) in ends.iter().take(LIMIT).enumerate() {
        let k = k + 1;
        match e {
            End::Item(i) => {
                let _ = writeln!(s, "  n{k}[\"{}\"]", label(*i));
                let _ = writeln!(s, "  click n{k} href \"{}\"", crate::href(&ws.items[*i]));
                if done(*i) {
                    done_nodes.push(k);
                }
            }
            End::Missing(r) => _ = writeln!(s, "  n{k}[\"{}\"]", text(&format!("{r} (not found)"))),
        }
    }
    for (k, name, incoming) in edges {
        let (name, k) = (text(name), k + 1);
        let _ = if incoming {
            writeln!(s, "  n{k} -->|\"{name}\"| n0")
        } else {
            writeln!(s, "  n0 -->|\"{name}\"| n{k}")
        };
    }
    if !done_nodes.is_empty() {
        let ids: Vec<String> = done_nodes.iter().map(|k| format!("n{k}")).collect();
        let _ = writeln!(s, "  class {} done", ids.join(","));
        s += "  classDef done stroke:#2e7d32,stroke-width:3px\n";
    }
    json!({"source": s, "omitted": omitted})
}

/// `t` with every character but an ASCII letter, digit or space as mermaid's
/// entity code, so it can only ever be label text.
fn text(t: &str) -> String {
    t.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == ' ' {
                c.to_string()
            } else {
                format!("#{};", c as u32)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    // WEB-014
    #[test]
    fn file_text_is_only_entity_codes() {
        assert_eq!(super::text("a\"] --> b"), "a#34;#93; #45;#45;#62; b");
        assert_eq!(super::text("ﬂ°°x¶ß`"), "#64258;#176;#176;x#182;#223;#96;");
    }
}
