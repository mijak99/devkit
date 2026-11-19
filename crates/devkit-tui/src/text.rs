//! Text measured in terminal cells, not characters: a wide glyph (CJK, many
//! emoji) takes two cells, a combining mark none (TUI-002).

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn width(s: &str) -> usize {
    s.width()
}

/// Byte length of the longest prefix of `s` within `max` cells.
fn prefix_len(s: &str, max: usize) -> usize {
    let mut used = 0;
    for (i, c) in s.char_indices() {
        used += c.width().unwrap_or(0);
        if used > max {
            return i;
        }
    }
    s.len()
}

/// `s` within `max` cells, ending in an ellipsis when it was cut.
pub fn cut(s: &str, max: usize) -> String {
    if width(s) <= max {
        return s.to_string();
    }
    let room = max.saturating_sub(1);
    let mut t = s[..prefix_len(s, room)].to_string();
    if max > 0 {
        t.push('…');
    }
    t
}

/// `s` followed by spaces up to `max` cells.
pub fn pad(s: &str, max: usize) -> String {
    format!("{s}{}", " ".repeat(max.saturating_sub(width(s))))
}

/// `s` preceded by spaces up to `max` cells.
pub fn pad_left(s: &str, max: usize) -> String {
    format!("{}{s}", " ".repeat(max.saturating_sub(width(s))))
}

/// The end of `s` that fits in `max` cells.
pub fn tail(s: &str, max: usize) -> &str {
    let mut used = 0;
    for (i, c) in s.char_indices().rev() {
        used += c.width().unwrap_or(0);
        if used > max {
            return &s[i + c.len_utf8()..];
        }
    }
    s
}

/// Wraps `line` at spaces to `max` cells, keeping its leading spaces on
/// every line and breaking a word longer than a line.
pub fn wrap(line: &str, max: usize) -> Vec<String> {
    let rest = line.trim_start_matches(' ');
    let indent = &line[..line.len() - rest.len()];
    let room = max.saturating_sub(width(indent)).max(1);
    let (mut out, mut cur) = (Vec::new(), String::new());
    for word in rest.split(' ') {
        let mut word = word;
        // A word longer than a line is broken, at least one character a piece.
        while width(word) > room {
            let at = prefix_len(word, room).max(word.chars().next().map_or(0, char::len_utf8));
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            out.push(word[..at].to_string());
            word = &word[at..];
        }
        if !cur.is_empty() && width(&cur) + 1 + width(word) > room {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() || out.is_empty() {
        out.push(cur);
    }
    out.into_iter().map(|l| format!("{indent}{l}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // TUI-002: widths are cells, so a wide title never overruns its column.
    #[test]
    fn wide_glyphs_count_two_cells() {
        assert_eq!(width("ab"), 2);
        assert_eq!(width("你好"), 4);
        assert_eq!(cut("你好世界", 5), "你好…");
        assert_eq!(width(&cut("你好世界", 5)), 5);
        assert_eq!(cut("abc", 5), "abc");
        assert_eq!(pad("你", 4), "你  ");
        assert_eq!(pad_left("你", 4), "  你");
        assert_eq!(tail("你好世界", 5), "世界");
        assert_eq!(
            width(&cut("你", 1)),
            1,
            "a glyph wider than the room leaves only the ellipsis"
        );
    }

    // TUI-004: text is shown as written, so indentation survives wrapping.
    #[test]
    fn wrapping_keeps_indentation_and_breaks_long_words() {
        assert_eq!(
            wrap("  - one two three", 10),
            ["  - one", "  two", "  three"]
        );
        assert_eq!(wrap("", 10), [""]);
        assert_eq!(wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(wrap("你好世界", 4), ["你好", "世界"]);
        assert_eq!(
            wrap("你", 1),
            ["你"],
            "no endless loop on a glyph wider than the room"
        );
        for l in wrap("a b  c    d", 3) {
            assert!(width(&l) <= 3, "{l:?}");
        }
    }
}
