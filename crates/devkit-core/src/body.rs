//! The markdown body of a ticket: Backlog.md's marked sections and
//! checklists, edited in place.
//!
//! Content is located by marker comments (`<!-- SECTION:NOTES:BEGIN -->`,
//! `<!-- AC:BEGIN -->`, ...) and, for tickets written before Backlog.md used
//! markers, by `## Heading`. An edit replaces only the located content.

use crate::{Error, Result};

/// Whether `h` holds nothing but HTML comments, which a rendered view hides.
pub fn is_comment(h: &str) -> bool {
    let mut rest = h.trim();
    while let Some(after) = rest.strip_prefix("<!--") {
        let Some(end) = after.find("-->") else {
            return false;
        };
        rest = after[end + 3..].trim_start();
    }
    rest.is_empty()
}

/// Free-text sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Description,
    Plan,
    Notes,
    FinalSummary,
}

/// Numbered `- [ ] #n` lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checklist {
    AcceptanceCriteria,
    DefinitionOfDone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub index: u32,
    pub checked: bool,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Section(Section),
    Checklist(Checklist),
    Comments,
}

impl Part {
    fn title(self) -> &'static str {
        match self {
            Part::Section(Section::Description) => "Description",
            Part::Section(Section::Plan) => "Implementation Plan",
            Part::Section(Section::Notes) => "Implementation Notes",
            Part::Section(Section::FinalSummary) => "Final Summary",
            Part::Checklist(Checklist::AcceptanceCriteria) => "Acceptance Criteria",
            Part::Checklist(Checklist::DefinitionOfDone) => "Definition of Done",
            Part::Comments => "Comments",
        }
    }

    fn marker(self) -> &'static str {
        match self {
            Part::Section(Section::Description) => "SECTION:DESCRIPTION",
            Part::Section(Section::Plan) => "SECTION:PLAN",
            Part::Section(Section::Notes) => "SECTION:NOTES",
            Part::Section(Section::FinalSummary) => "SECTION:FINAL_SUMMARY",
            Part::Checklist(Checklist::AcceptanceCriteria) => "AC",
            Part::Checklist(Checklist::DefinitionOfDone) => "DOD",
            Part::Comments => "COMMENTS",
        }
    }

    /// Where a missing part is inserted, following Backlog.md: after the
    /// first present section of `after`, else before the first present of
    /// `before`, else at the start or the end.
    fn placement(self) -> (&'static [Part], &'static [Part], bool) {
        use Checklist::*;
        use Section::*;
        const D: Part = Part::Section(Description);
        const AC: Part = Part::Checklist(AcceptanceCriteria);
        const DOD: Part = Part::Checklist(DefinitionOfDone);
        const PLAN: Part = Part::Section(Plan);
        const NOTES: Part = Part::Section(Notes);
        const FINAL: Part = Part::Section(FinalSummary);
        match self {
            Part::Section(Description) => (&[], &[], true),
            Part::Checklist(AcceptanceCriteria) => (&[D], &[], true),
            Part::Checklist(DefinitionOfDone) => (&[AC, D], &[], true),
            Part::Section(Plan) => (&[DOD, AC, D], &[], true),
            Part::Section(Notes) => (&[PLAN, DOD, AC], &[Part::Comments, FINAL], false),
            Part::Section(FinalSummary) => (&[Part::Comments, NOTES, PLAN, DOD, AC, D], &[], false),
            Part::Comments => (&[NOTES, PLAN, DOD, AC, D], &[FINAL], false),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Body {
    text: String,
    eol: &'static str,
}

#[derive(Debug, Clone, Copy)]
struct Line {
    start: usize,
    /// End of the line's content, before its line ending.
    content_end: usize,
    /// Start of the next line.
    end: usize,
}

/// Where a part's editable content is.
#[derive(Debug, Clone, Copy)]
enum Located {
    /// Content between a BEGIN and an END marker line.
    Marked { inner: (usize, usize) },
    /// Content between a `## Title` line and the next heading.
    Legacy {
        inner: (usize, usize),
        followed: bool,
    },
}

impl Body {
    pub(crate) fn new(text: &str, eol: &'static str) -> Self {
        Body {
            text: text.to_string(),
            eol,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn section(&self, section: Section) -> Option<String> {
        self.content(Part::Section(section))
    }

    /// Replaces a section's content, creating the section if it is missing.
    pub fn set_section(&mut self, section: Section, content: &str) {
        let part = Part::Section(section);
        let content = self.normalise(content.trim());
        match self.locate(part) {
            Some(Located::Marked { inner }) => {
                let new = if content.is_empty() {
                    String::new()
                } else {
                    format!("{content}{}", self.eol)
                };
                self.text.replace_range(inner.0..inner.1, &new);
            }
            Some(Located::Legacy { inner, followed }) => {
                let eol = self.eol;
                let region = &self.text[inner.0..inner.1];
                let lead = &region[..leading_blank(region)];
                let tail = if followed { eol } else { "" };
                let new = format!("{lead}{content}{eol}{tail}");
                self.text.replace_range(inner.0..inner.1, &new);
            }
            None => {
                let eol = self.eol;
                let m = part.marker();
                let block = format!(
                    "## {}{eol}{eol}<!-- {m}:BEGIN -->{eol}{content}{eol}<!-- {m}:END -->{eol}",
                    part.title()
                );
                self.insert_block(part, &block);
            }
        }
    }

    /// Adds `content` after a section's existing text, separated by a blank
    /// line. The existing text is not rewritten.
    pub fn append_section(&mut self, section: Section, content: &str) {
        let content = self.normalise(content.trim());
        let at = self.locate(Part::Section(section)).and_then(|loc| {
            let (a, b) = inner(loc);
            lines(&self.text[a..b])
                .iter()
                .rev()
                .find(|l| !self.text[a + l.start..a + l.content_end].trim().is_empty())
                .map(|l| a + l.content_end)
        });
        match at {
            Some(at) => {
                let eol = self.eol;
                self.text.insert_str(at, &format!("{eol}{eol}{content}"));
            }
            None => self.set_section(section, &content),
        }
    }

    pub fn checklist(&self, list: Checklist) -> Vec<CheckItem> {
        let Some(loc) = self.locate(Part::Checklist(list)) else {
            return Vec::new();
        };
        let (a, b) = inner(loc);
        let mut items = Vec::new();
        for line in lines(&self.text[a..b]) {
            let s = &self.text[a + line.start..a + line.content_end];
            if let Some(item) = parse_item(s, items.len() as u32 + 1) {
                items.push(item);
            }
        }
        items
    }

    /// Checks or unchecks item `index`, changing only its checkbox.
    pub fn set_checked(&mut self, list: Checklist, index: u32, checked: bool) -> Result<()> {
        let at = self.item_line(list, index).ok_or(Error::NoSuchItem {
            checklist: Part::Checklist(list).title(),
            index,
        })?;
        let mark = if checked { "x" } else { " " };
        self.text.replace_range(at.start + 3..at.start + 4, mark);
        Ok(())
    }

    /// Deletes the items numbered `indexes` (all as numbered now, none
    /// removed unless every one exists) and renumbers the rest from 1. The
    /// section goes with its last item, as in Backlog.md.
    pub fn remove_items(&mut self, list: Checklist, indexes: &[u32]) -> Result<()> {
        let mut gone = Vec::new();
        for &index in indexes {
            let at = self.item_line(list, index).ok_or(Error::NoSuchItem {
                checklist: Part::Checklist(list).title(),
                index,
            })?;
            gone.push((at.start, at.end));
        }
        gone.sort_unstable();
        gone.dedup();
        for (s, e) in gone.into_iter().rev() {
            self.text.replace_range(s..e, "");
        }
        let Some(loc) = self.locate(Part::Checklist(list)) else {
            return Ok(());
        };
        let (a, b) = inner(loc);
        let mut edits = Vec::new();
        let mut n = 0;
        for l in lines(&self.text[a..b]) {
            let s = &self.text[a + l.start..a + l.content_end];
            let Some(item) = parse_item(s, n + 1) else {
                continue;
            };
            n += 1;
            // Only an explicit `#<digits>` is rewritten, never item text.
            let digits = s
                .get(7..)
                .map_or(0, |t| t.chars().take_while(char::is_ascii_digit).count());
            if item.index != n && digits > 0 && s[4..].starts_with("] #") {
                edits.push((a + l.start + 7, a + l.start + 7 + digits, n));
            }
        }
        for (s, e, n) in edits.into_iter().rev() {
            self.text.replace_range(s..e, &n.to_string());
        }
        if n == 0 && !indexes.is_empty() && self.text[a..b].trim().is_empty() {
            self.remove_section(Part::Checklist(list));
        }
        Ok(())
    }

    /// Deletes a part's heading and everything up to the next heading, unless
    /// there is text beside the part's own markers.
    fn remove_section(&mut self, part: Part) {
        let all = lines(&self.text);
        let headings = self.headings(&all);
        let Some(i) = headings.iter().position(|(_, t)| *t == part.title()) else {
            return;
        };
        let start = all[headings[i].0].start;
        let next = headings.get(i + 1).map(|(l, _)| all[*l].start);
        let end = next.unwrap_or(self.text.len());
        let (begin, close) = (
            format!("<!-- {}:BEGIN -->", part.marker()),
            format!("<!-- {}:END -->", part.marker()),
        );
        let own = |l: &Line| {
            let s = self.text[l.start..l.content_end].trim();
            s.is_empty() || s == begin || s == close
        };
        if !all
            .iter()
            .filter(|l| l.start > start && l.start < end)
            .all(own)
        {
            return;
        }
        self.text.replace_range(start..end, "");
        // The last section went: the blank line before it goes too.
        let blank = format!("{0}{0}", self.eol);
        if next.is_none() && self.text.ends_with(&blank) {
            self.text.truncate(self.text.len() - self.eol.len());
        }
    }

    /// Appends an unchecked item numbered one above the highest; returns its
    /// number.
    pub fn add_item(&mut self, list: Checklist, text: &str) -> u32 {
        let part = Part::Checklist(list);
        let index = self
            .checklist(list)
            .iter()
            .map(|i| i.index)
            .max()
            .unwrap_or(0)
            + 1;
        let eol = self.eol;
        let line = format!("- [ ] #{index} {}{eol}", text.trim());
        match self.locate(part) {
            Some(Located::Marked { inner: (_, end) }) => self.text.insert_str(end, &line),
            Some(Located::Legacy { inner: (a, b), .. }) => {
                let region = &self.text[a..b];
                let at = lines(region)
                    .iter()
                    .rfind(|l| parse_item(&region[l.start..l.content_end], 0).is_some())
                    .map_or(a + leading_blank(region), |l| a + l.end);
                self.text.insert_str(at, &line);
            }
            None => {
                let m = part.marker();
                let block = format!(
                    "## {}{eol}<!-- {m}:BEGIN -->{eol}{line}<!-- {m}:END -->{eol}",
                    part.title()
                );
                self.insert_block(part, &block);
            }
        }
        index
    }

    fn item_line(&self, list: Checklist, index: u32) -> Option<Line> {
        let (a, b) = inner(self.locate(Part::Checklist(list))?);
        let mut n = 0;
        for l in lines(&self.text[a..b]) {
            let s = &self.text[a + l.start..a + l.content_end];
            if let Some(item) = parse_item(s, n + 1) {
                n += 1;
                if item.index == index {
                    return Some(Line {
                        start: a + l.start,
                        content_end: a + l.content_end,
                        end: a + l.end,
                    });
                }
            }
        }
        None
    }

    fn content(&self, part: Part) -> Option<String> {
        let (a, b) = inner(self.locate(part)?);
        Some(self.text[a..b].trim().to_string())
    }

    fn locate(&self, part: Part) -> Option<Located> {
        let all = lines(&self.text);
        let begin = format!("<!-- {}:BEGIN -->", part.marker());
        let end = format!("<!-- {}:END -->", part.marker());
        if let Some(bi) = all.iter().position(|l| self.is(l, &begin))
            && let Some(ei) = all[bi + 1..].iter().position(|l| self.is(l, &end))
        {
            let e = &all[bi + 1 + ei];
            return Some(Located::Marked {
                inner: (all[bi].end, e.start),
            });
        }
        let headings = self.headings(&all);
        let i = headings.iter().position(|(_, t)| *t == part.title())?;
        let start = all[headings[i].0].end;
        let next = headings.get(i + 1).map(|(li, _)| all[*li].start);
        Some(Located::Legacy {
            inner: (start, next.unwrap_or(self.text.len())),
            followed: next.is_some(),
        })
    }

    fn is(&self, line: &Line, text: &str) -> bool {
        self.text[line.start..line.content_end].trim_end_matches([' ', '\t']) == text
    }

    /// Level-2 headings outside fenced code and marker blocks.
    fn headings<'a>(&'a self, all: &[Line]) -> Vec<(usize, &'a str)> {
        let mut out = Vec::new();
        let mut fence: Option<&str> = None;
        let mut in_marker = false;
        for (i, l) in all.iter().enumerate() {
            let s = &self.text[l.start..l.content_end];
            let t = s.trim_start();
            if let Some(f) = fence {
                if t.starts_with(f) {
                    fence = None;
                }
                continue;
            }
            if t.starts_with("```") || t.starts_with("~~~") {
                fence = Some(&t[..3]);
                continue;
            }
            if t.starts_with("<!-- ") && t.trim_end().ends_with(":BEGIN -->") {
                in_marker = true;
            } else if t.starts_with("<!-- ") && t.trim_end().ends_with(":END -->") {
                in_marker = false;
            } else if !in_marker && let Some(title) = s.strip_prefix("## ") {
                out.push((i, title.trim()));
            }
        }
        out
    }

    /// Inserts a new part's block where Backlog.md would place it.
    fn insert_block(&mut self, part: Part, block: &str) {
        let (after, before, at_start) = part.placement();
        let all = lines(&self.text);
        let headings = self.headings(&all);
        let heading_start = |p: Part| {
            headings
                .iter()
                .position(|(_, t)| *t == p.title())
                .map(|i| (i, all[headings[i].0].start))
        };
        let section_end = |i: usize| {
            headings
                .get(i + 1)
                .map_or(self.text.len(), |(li, _)| all[*li].start)
        };
        let pos = after
            .iter()
            .find_map(|p| heading_start(*p).map(|(i, _)| section_end(i)))
            .or_else(|| {
                before
                    .iter()
                    .find_map(|p| heading_start(*p).map(|(_, s)| s))
            })
            .unwrap_or(if at_start {
                headings
                    .first()
                    .map_or(self.text.len(), |(li, _)| all[*li].start)
            } else {
                self.text.len()
            });
        let eol = self.eol;
        let head = &self.text[..pos];
        let mut new = String::new();
        if !head.is_empty() && !head.ends_with(eol) {
            new.push_str(eol);
        }
        if !head.trim().is_empty() && !head.ends_with(&format!("{eol}{eol}")) {
            new.push_str(eol);
        }
        if head.is_empty() {
            new.push_str(eol);
        }
        new.push_str(block);
        if pos < self.text.len() {
            new.push_str(eol);
        }
        self.text.insert_str(pos, &new);
    }

    fn normalise(&self, s: &str) -> String {
        let s = s.replace("\r\n", "\n");
        if self.eol == "\n" {
            s
        } else {
            s.replace('\n', self.eol)
        }
    }
}

fn inner(loc: Located) -> (usize, usize) {
    match loc {
        Located::Marked { inner } | Located::Legacy { inner, .. } => inner,
    }
}

fn lines(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let end = text[pos..].find('\n').map_or(text.len(), |i| pos + i + 1);
        let content_end = if text[..end].ends_with("\r\n") {
            end - 2
        } else if text[..end].ends_with('\n') {
            end - 1
        } else {
            end
        };
        out.push(Line {
            start: pos,
            content_end,
            end,
        });
        pos = end;
    }
    out
}

fn leading_blank(s: &str) -> usize {
    s.len() - s.trim_start_matches(['\r', '\n']).len()
}

/// Parses `- [ ] #3 text` (the number is optional; `fallback` is used then).
fn parse_item(line: &str, fallback: u32) -> Option<CheckItem> {
    let rest = line.strip_prefix("- [")?;
    let checked = match rest.chars().next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let rest = rest[1..].strip_prefix("] ")?;
    let (index, text) = match rest.strip_prefix('#') {
        Some(r) => {
            let digits: String = r.chars().take_while(char::is_ascii_digit).collect();
            match digits.parse() {
                Ok(n) => (n, r[digits.len()..].trim_start()),
                Err(_) => (fallback, rest),
            }
        }
        None => (fallback, rest),
    };
    Some(CheckItem {
        index,
        checked,
        text: text.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARKED: &str = "\n## Description\n\n<!-- SECTION:DESCRIPTION:BEGIN -->\nOld text\n<!-- SECTION:DESCRIPTION:END -->\n\n## Acceptance Criteria\n<!-- AC:BEGIN -->\n- [ ] #1 First\n- [x] #2 Second\n<!-- AC:END -->\n";

    #[test]
    fn reads_marked_section_and_checklist() {
        let b = Body::new(MARKED, "\n");
        assert_eq!(b.section(Section::Description).unwrap(), "Old text");
        let items = b.checklist(Checklist::AcceptanceCriteria);
        assert_eq!(items.len(), 2);
        assert!(items[1].checked);
        assert_eq!(items[1].text, "Second");
    }

    #[test]
    fn set_marked_section_changes_only_inner_text() {
        let mut b = Body::new(MARKED, "\n");
        b.set_section(Section::Description, "New\ntext");
        assert_eq!(b.as_str(), MARKED.replace("Old text\n", "New\ntext\n"));
    }

    #[test]
    fn append_keeps_existing_text() {
        let mut b = Body::new(MARKED, "\n");
        b.set_section(Section::Description, "a  \n  b   ");
        let before = b.as_str().to_string();
        b.append_section(Section::Description, " c ");
        assert_eq!(b.as_str(), before.replace("a  \n  b\n", "a  \n  b\n\nc\n"));
        let mut legacy = Body::new("## Implementation Notes\nold   \n\n## Next\n", "\n");
        legacy.append_section(Section::Notes, "new");
        assert_eq!(
            legacy.as_str(),
            "## Implementation Notes\nold   \n\nnew\n\n## Next\n"
        );
        let mut empty = Body::new(MARKED, "\n");
        empty.append_section(Section::Notes, "n");
        assert_eq!(empty.section(Section::Notes).unwrap(), "n");
    }

    #[test]
    fn check_item_changes_one_byte() {
        let mut b = Body::new(MARKED, "\n");
        b.set_checked(Checklist::AcceptanceCriteria, 1, true)
            .unwrap();
        assert_eq!(b.as_str(), MARKED.replace("- [ ] #1", "- [x] #1"));
        assert!(
            b.set_checked(Checklist::AcceptanceCriteria, 9, true)
                .is_err()
        );
    }

    #[test]
    fn add_item_numbers_after_highest() {
        let mut b = Body::new(MARKED, "\n");
        assert_eq!(b.add_item(Checklist::AcceptanceCriteria, "Third"), 3);
        assert!(
            b.as_str()
                .contains("- [x] #2 Second\n- [ ] #3 Third\n<!-- AC:END -->")
        );
    }

    #[test]
    // CLI-011
    fn remove_item_renumbers_the_rest() {
        let mut b = Body::new(MARKED, "\n");
        b.add_item(Checklist::AcceptanceCriteria, "Third");
        b.remove_items(Checklist::AcceptanceCriteria, &[1]).unwrap();
        assert!(
            b.as_str()
                .contains("<!-- AC:BEGIN -->\n- [x] #1 Second\n- [ ] #2 Third\n<!-- AC:END -->")
        );
        assert!(b.remove_items(Checklist::AcceptanceCriteria, &[3]).is_err());
    }

    // CLI-011
    #[test]
    fn the_section_goes_with_its_last_item_but_other_text_stays() {
        let mut b = Body::new("## Acceptance Criteria\n- [ ] #1 A\n\n## Notes\nx\n", "\n");
        b.remove_items(Checklist::AcceptanceCriteria, &[1]).unwrap();
        assert_eq!(b.as_str(), "## Notes\nx\n");

        // Renumbering #10 shortens the text; the section is still there.
        let items = |r: std::ops::RangeInclusive<u32>| {
            r.map(|i| format!("- [ ] #{i} A\n")).collect::<String>()
        };
        let mut b = Body::new(&format!("## Acceptance Criteria\n{}", items(1..=10)), "\n");
        b.remove_items(Checklist::AcceptanceCriteria, &[1]).unwrap();
        assert_eq!(
            b.as_str(),
            format!("## Acceptance Criteria\n{}", items(1..=9))
        );

        let beside =
            "## Acceptance Criteria\nKeep me\n<!-- AC:BEGIN -->\n- [ ] #1 A\n<!-- AC:END -->\n";
        let mut b = Body::new(beside, "\n");
        b.remove_items(Checklist::AcceptanceCriteria, &[1]).unwrap();
        assert_eq!(b.as_str(), beside.replace("- [ ] #1 A\n", ""));
    }

    // CLI-011
    #[test]
    fn remove_items_uses_current_numbers_and_leaves_text_alone() {
        let src = "## Acceptance Criteria\r\n<!-- AC:BEGIN -->\r\n- [ ] #2 A\r\n- [ ] #5 B\r\n- [ ] #6 C\r\n- [ ] #7 #tag\r\n<!-- AC:END -->\r\n";
        let mut b = Body::new(src, "\r\n");
        b.remove_items(Checklist::AcceptanceCriteria, &[5, 6])
            .unwrap();
        assert!(
            b.as_str()
                .contains("- [ ] #1 A\r\n- [ ] #2 #tag\r\n<!-- AC:END -->")
        );
    }

    #[test]
    fn missing_sections_go_where_backlog_puts_them() {
        let mut b = Body::new(MARKED, "\n");
        b.set_section(Section::Notes, "n");
        b.set_section(Section::Plan, "p");
        b.set_section(Section::FinalSummary, "f");
        let s = b.as_str();
        let pos = |t: &str| s.find(t).unwrap();
        assert!(pos("## Acceptance Criteria") < pos("## Implementation Plan"));
        assert!(pos("## Implementation Plan") < pos("## Implementation Notes"));
        assert!(pos("## Implementation Notes") < pos("## Final Summary"));
        assert!(s.contains("## Implementation Notes\n\n<!-- SECTION:NOTES:BEGIN -->\nn\n<!-- SECTION:NOTES:END -->\n"));
    }

    #[test]
    fn legacy_heading_section_without_markers() {
        let src = "## Description\nOld\n\n## Notes\nx\n";
        let mut b = Body::new(src, "\n");
        assert_eq!(b.section(Section::Description).unwrap(), "Old");
        b.set_section(Section::Description, "New");
        assert_eq!(b.as_str(), "## Description\nNew\n\n## Notes\nx\n");
    }

    #[test]
    fn headings_inside_code_or_markers_are_content() {
        let src = "## Description\n\n<!-- SECTION:DESCRIPTION:BEGIN -->\n## Not a heading\n```\n## nor this\n```\n<!-- SECTION:DESCRIPTION:END -->\n";
        let mut b = Body::new(src, "\n");
        b.set_section(Section::Plan, "p");
        assert!(b.as_str().ends_with("<!-- SECTION:DESCRIPTION:END -->\n\n## Implementation Plan\n\n<!-- SECTION:PLAN:BEGIN -->\np\n<!-- SECTION:PLAN:END -->\n"));
    }

    #[test]
    fn crlf_is_kept() {
        let src = MARKED.replace('\n', "\r\n");
        let mut b = Body::new(&src, "\r\n");
        b.set_section(Section::Description, "a\nb");
        assert_eq!(b.as_str(), src.replace("Old text\r\n", "a\r\nb\r\n"));
    }
}
