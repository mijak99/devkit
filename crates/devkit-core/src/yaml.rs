//! Rendering YAML scalars in the style Backlog.md writes: plain when that
//! reads back as the same string, single-quoted otherwise.

use yaml_rust2::{Yaml, YamlLoader};

pub(crate) fn scalar(s: &str) -> String {
    if s.contains(['\n', '\r', '\t']) || s.chars().any(char::is_control) {
        return double_quoted(s);
    }
    if is_safe_plain(s) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "''"))
    }
}

fn is_safe_plain(s: &str) -> bool {
    let Some(first) = s.chars().next() else {
        return false;
    };
    if s.trim() != s || "-?:,[]{}#&*!|>'\"%@`".contains(first) {
        return false;
    }
    if s.contains(": ") || s.contains(" #") || s.ends_with(':') {
        return false;
    }
    // Backlog.md's YAML library reads these as timestamps, not strings.
    if looks_like_date(s) {
        return false;
    }
    // Anything that parses back as something other than this exact string
    // (numbers, booleans, null) must be quoted.
    match YamlLoader::load_from_str(&format!("k: {s}")) {
        Ok(docs) => matches!(docs.first().map(|d| &d["k"]), Some(Yaml::String(v)) if v == s),
        Err(_) => false,
    }
}

fn looks_like_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
}

pub(crate) fn double_quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::scalar;

    #[test]
    fn plain_when_unambiguous() {
        assert_eq!(scalar("In Progress"), "In Progress");
        assert_eq!(scalar("TASK-12"), "TASK-12");
    }

    #[test]
    fn quoted_when_needed() {
        assert_eq!(scalar("2026-11-12 15:40"), "'2026-11-12 15:40'");
        assert_eq!(scalar("@claude"), "'@claude'");
        assert_eq!(scalar("true"), "'true'");
        assert_eq!(scalar("42"), "'42'");
        assert_eq!(scalar("a: b"), "'a: b'");
        assert_eq!(scalar("it's"), "it's");
        assert_eq!(scalar("'x'"), "'''x'''");
        assert_eq!(scalar(""), "''");
        assert_eq!(scalar("line\nbreak"), "\"line\\nbreak\"");
    }
}
