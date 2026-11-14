//! WEB-014: an item's relations as mermaid source, which the page draws
//! inline so its nodes can link (ADR 0020). Every piece of file text goes in
//! as entity codes, so only this module decides the diagram's structure.

use devkit_core::Workspace;
use devkit_core::relations::{End, Link};
use serde_json::{Value as Json, json};
use std::fmt::Write;

/// Related ends drawn at most; the rest are counted.
const LIMIT: usize = 25;
/// Characters of a title kept in a node's label.
const TITLE: usize = 40;

/// `{source, omitted}` for the item `n` with `links`, or null without links.
pub fn graph(ws: &Workspace, n: usize, links: &[Link]) -> Json {
    if links.is_empty() {
        return Json::Null;
    }
    let qualified = ws.config.systems.len() > 1;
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
        format!("{id}: {title}")
    };
    let mut ends: Vec<&End> = Vec::new();
    let mut edges: Vec<(usize, &str)> = Vec::new();
    let mut omitted = 0;
    for l in links {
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
        if k < LIMIT && !edges.contains(&(k, l.name)) {
            edges.push((k, l.name));
        }
    }
    let mut s = format!("flowchart LR\n  n0[\"{}\"]\n", text(&label(n)));
    for (k, e) in ends.iter().take(LIMIT).enumerate() {
        let k = k + 1;
        match e {
            End::Item(i) => {
                let _ = writeln!(s, "  n{k}[\"{}\"]", text(&label(*i)));
                let _ = writeln!(s, "  click n{k} href \"{}\"", crate::href(&ws.items[*i]));
            }
            End::Missing(r) => _ = writeln!(s, "  n{k}[\"{}\"]", text(&format!("{r} (not found)"))),
        }
    }
    for (k, name) in edges {
        let _ = writeln!(s, "  n0 -->|\"{}\"| n{}", text(name), k + 1);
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
