//! Golden tests over Backlog.md's own ticket files (tests/fixtures/backlog-md).

use devkit_core::{Checklist, Section, TicketDoc, Value};
use std::fs;
use std::path::{Path, PathBuf};
use yaml_rust2::{Yaml, YamlLoader};

fn fixtures() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "md") && !p.ends_with("SOURCE.md") {
                out.push(p);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/backlog-md");
    let mut paths = Vec::new();
    walk(&root, &mut paths);
    paths.sort();
    assert!(paths.len() > 800, "fixtures missing: {}", paths.len());
    paths
        .into_iter()
        .map(|p| {
            let s = fs::read_to_string(&p).unwrap();
            (p, s)
        })
        .collect()
}

/// The frontmatter text of `src`, between the delimiter lines.
fn frontmatter_text(src: &str) -> &str {
    let start = 4;
    let end = src[start..]
        .find("\n---\n")
        .map_or(start, |i| start + i + 1);
    &src[start..end]
}

/// Byte range in `old` that differs from `new`.
fn changed_range(old: &str, new: &str) -> (usize, usize) {
    let prefix = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let max_suffix = old.len().min(new.len()) - prefix;
    let suffix = old
        .bytes()
        .rev()
        .zip(new.bytes().rev())
        .take(max_suffix)
        .take_while(|(a, b)| a == b)
        .count();
    (prefix, old.len() - suffix)
}

/// Byte range of top-level frontmatter entry `key` in `src`.
fn entry_range(src: &str, key: &str) -> (usize, usize) {
    let fm_start = 4;
    let fm_end = fm_start + frontmatter_text(src).len();
    let start = src[fm_start..fm_end]
        .match_indices(&format!("{key}:"))
        .map(|(i, _)| fm_start + i)
        .find(|i| src.as_bytes()[i - 1] == b'\n')
        .expect("key present");
    let mut end = src[start..].find('\n').map_or(fm_end, |i| start + i + 1);
    while end < fm_end {
        let c = src.as_bytes()[end];
        if c.is_ascii_alphabetic() || c == b'_' {
            break;
        }
        end = src[end..].find('\n').map_or(fm_end, |i| end + i + 1);
    }
    (start, end)
}

// STORE-001, STORE-002
#[test]
fn every_fixture_round_trips_byte_identical() {
    for (path, src) in fixtures() {
        let doc = TicketDoc::parse(&src);
        assert_eq!(doc.render(), src, "{}", path.display());
    }
}

// STORE-001: per-entry reading agrees with parsing the whole frontmatter.
#[test]
fn entry_values_match_whole_frontmatter() {
    let mut checked = 0;
    for (path, src) in fixtures() {
        let doc = TicketDoc::parse(&src);
        let Some(fm) = doc.frontmatter() else {
            continue;
        };
        // Backlog.md writes unquoted `@handle` assignees; quote them as it does.
        let text: String = frontmatter_text(&src)
            .split_inclusive('\n')
            .map(|l| match l.split_once(": @") {
                Some((k, v)) if k == "assignee" || k == "reporter" => {
                    format!("{k}: \"@{}\"\n", v.trim_end())
                }
                _ => l.to_string(),
            })
            .collect();
        let whole = &YamlLoader::load_from_str(&text).unwrap()[0];
        let Yaml::Hash(map) = whole else {
            panic!("{}", path.display())
        };
        let keys: Vec<_> = fm.keys().map(str::to_string).collect();
        let expected: Vec<_> = map
            .keys()
            .filter_map(|k| k.as_str().map(str::to_string))
            .collect();
        assert_eq!(keys, expected, "{}", path.display());
        for k in &keys {
            assert_eq!(
                fm.get(k).unwrap().as_ref(),
                Some(&whole[k.as_str()]),
                "{} {k}",
                path.display()
            );
        }
        checked += 1;
    }
    assert!(checked > 800);
}

// STORE-003, STORE-004: a status edit touches only the status entry.
#[test]
fn status_edit_changes_only_status_entry() {
    for (path, src) in fixtures() {
        let mut doc = TicketDoc::parse(&src);
        let Some(fm) = doc.frontmatter_mut() else {
            continue;
        };
        if !fm.contains("status") {
            continue;
        }
        let before_keys: Vec<_> = fm.keys().map(str::to_string).collect();
        fm.set("status", &Value::Str("Review".into()));
        let after_keys: Vec<_> = doc
            .frontmatter()
            .unwrap()
            .keys()
            .map(str::to_string)
            .collect();
        assert_eq!(before_keys, after_keys, "{}", path.display());
        let new = doc.render();
        let (a, b) = changed_range(&src, &new);
        let (s, e) = entry_range(&src, "status");
        assert!(
            s <= a && b <= e,
            "{}: changed {a}..{b} outside status {s}..{e}",
            path.display()
        );
        assert_eq!(
            TicketDoc::parse(&new).status().unwrap().as_deref(),
            Some("Review")
        );
    }
}

// STORE-004: a description edit touches only the description's content.
#[test]
fn description_edit_changes_only_description() {
    let mut checked = 0;
    for (path, src) in fixtures() {
        let begin = "<!-- SECTION:DESCRIPTION:BEGIN -->\n";
        let end = "<!-- SECTION:DESCRIPTION:END -->";
        let (Some(bi), Some(ei)) = (src.find(begin), src.find(end)) else {
            continue;
        };
        let mut doc = TicketDoc::parse(&src);
        doc.body_mut()
            .set_section(Section::Description, "Replaced.");
        let new = doc.render();
        let (a, b) = changed_range(&src, &new);
        assert!(bi + begin.len() <= a && b <= ei, "{}", path.display());
        assert_eq!(
            TicketDoc::parse(&new)
                .body()
                .section(Section::Description)
                .unwrap(),
            "Replaced."
        );
        checked += 1;
    }
    assert!(checked > 500);
}

// STORE-004: checking an item changes exactly one byte.
#[test]
fn checking_an_item_changes_one_byte() {
    let mut checked = 0;
    for (path, src) in fixtures() {
        let doc = TicketDoc::parse(&src);
        let items = doc.body().checklist(Checklist::AcceptanceCriteria);
        let Some(first) = items.iter().find(|i| !i.checked) else {
            continue;
        };
        let mut doc = doc.clone();
        doc.body_mut()
            .set_checked(Checklist::AcceptanceCriteria, first.index, true)
            .unwrap();
        let new = doc.render();
        let (a, b) = changed_range(&src, &new);
        assert_eq!(b - a, 1, "{}", path.display());
        assert_eq!(&new[a..b], "x");
        checked += 1;
    }
    assert!(checked > 50);
}

// STORE-003: unknown keys and sections survive edits in place and in order.
#[test]
fn unknown_content_is_preserved() {
    let src = "---\nid: TASK-9\ntitle: Example\nstatus: To Do\nx_custom:\n  nested: { a: 1 }   # kept\nrelations:\n  - uses worker:API-003\nlabels: []\n---\n\n## Description\n\n<!-- SECTION:DESCRIPTION:BEGIN -->\nOld\n<!-- SECTION:DESCRIPTION:END -->\n\n## Testing\n\nCustom section.\n\n<!-- CUSTOM:BEGIN -->\nkeep\n<!-- CUSTOM:END -->\n";
    let mut doc = TicketDoc::parse(src);
    let fm = doc.frontmatter_mut().unwrap();
    fm.set("status", &Value::Str("Done".into()));
    fm.set("labels", &Value::List(vec!["feat".into()]));
    doc.body_mut().set_section(Section::Description, "New");
    let out = doc.render();
    let expected = src
        .replace("status: To Do", "status: Done")
        .replace("labels: []", "labels:\n  - feat")
        .replace("Old\n", "New\n");
    assert_eq!(out, expected);
}

// The one fixture with a DESCRIPTION BEGIN marker and no END stays editable.
#[test]
fn unterminated_marker_falls_back_to_heading() {
    let mut found = false;
    for (path, src) in fixtures() {
        if src.matches("SECTION:DESCRIPTION:BEGIN").count()
            != src.matches("SECTION:DESCRIPTION:END").count()
        {
            found = true;
            let mut doc = TicketDoc::parse(&src);
            doc.body_mut().set_section(Section::Description, "Fixed.");
            let new = doc.render();
            assert!(new.contains("Fixed."), "{}", path.display());
            assert_eq!(TicketDoc::parse(&new).render(), new);
        }
    }
    assert!(found, "fixture with an unterminated marker not present");
}
