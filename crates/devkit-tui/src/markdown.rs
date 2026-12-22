//! TUI-004: the ticket view's Markdown as rows of styled pieces, wrapped to
//! the width.

use crate::text::{self, width as cells};
use devkit_core::body::is_comment;
use pulldown_cmark::{Alignment, Event, Options, Parser, Tag, TagEnd};

/// What a piece of the ticket view is, which decides its colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Ink {
    #[default]
    Plain,
    /// The ticket's ID and title.
    Title,
    /// A section heading of the view.
    Section,
    /// A field's name.
    Name,
    /// A checked checklist item.
    Checked,
    /// A heading in the text.
    Heading,
    Code,
    /// Addresses and table lines.
    Faint,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Face {
    pub ink: Ink,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub struck: bool,
}

impl From<Ink> for Face {
    fn from(ink: Ink) -> Face {
        Face {
            ink,
            ..Face::default()
        }
    }
}

/// One line on the screen.
pub type Row = Vec<(String, Face)>;

/// The least a table column is shrunk to.
const MIN_COLUMN: usize = 5;

/// The bytes `from..to` of the text of `row`, with their faces.
fn slice(row: &[(String, Face)], from: usize, to: usize) -> Row {
    let mut at = 0;
    let mut out = Row::new();
    for (s, face) in row {
        let (start, end) = (from.max(at), to.min(at + s.len()));
        if start < end {
            out.push((s[start - at..end - at].to_string(), *face));
        }
        at += s.len();
    }
    out
}

/// `row` wrapped to `width` cells, after `first` on its first line and `rest`
/// on the others. Its leading spaces are kept on every line.
pub fn wrap(row: &[(String, Face)], first: &str, rest: &str, width: usize) -> Vec<Row> {
    let whole: String = row.iter().map(|(s, _)| s.as_str()).collect();
    let body = whole.trim_start_matches(' ');
    let indent = &whole[..whole.len() - body.len()];
    let room = width.saturating_sub(cells(first).max(cells(rest)) + cells(indent));
    let mut at = indent.len();
    let pieces = text::wrap(body, room.max(1));
    pieces
        .into_iter()
        .enumerate()
        .map(|(i, piece)| {
            // The pieces are parts of the text, in order.
            let from = at + whole[at..].find(&piece).unwrap_or(0);
            at = from + piece.len();
            let prefix = if i == 0 { first } else { rest };
            let mut out: Row = [prefix, indent]
                .into_iter()
                .filter(|s| !s.is_empty())
                .map(|s| (s.to_string(), Face::default()))
                .collect();
            out.extend(slice(row, from, at));
            out
        })
        .collect()
}

#[derive(Default)]
struct Renderer {
    width: usize,
    out: Vec<Row>,
    /// The inline pieces of the block being read.
    line: Row,
    /// What the open list items and quotes put before a line.
    prefix: String,
    /// The bullet of a list item with no line yet, and its place in `prefix`.
    bullet: Option<(usize, String)>,
    /// The open lists, each with its next number when numbered.
    lists: Vec<Option<u64>>,
    /// The length of `prefix` before each open item.
    items: Vec<usize>,
    face: Face,
    faces: Vec<Face>,
    /// The open links and images: their text so far and their address.
    links: Vec<(String, String)>,
    /// The raw text of an open code or HTML block.
    raw: Option<String>,
    table: Vec<Vec<Row>>,
    cells: Vec<Row>,
    /// Set on opening a quote, whose first block needs no blank line.
    opened: bool,
}

impl Renderer {
    /// The prefixes of a block's first line and of its others.
    fn prefixes(&mut self) -> (String, String) {
        let rest = self.prefix.clone();
        let first = match self.bullet.take() {
            // The item's indent is spaces as wide as its bullet.
            Some((at, b)) => format!("{}{b}{}", &rest[..at], &rest[at + cells(&b)..]),
            None => rest.clone(),
        };
        (first, rest)
    }

    fn emit(&mut self, row: &[(String, Face)]) {
        let (first, rest) = self.prefixes();
        self.out.extend(wrap(row, &first, &rest, self.width));
    }

    fn flush(&mut self) {
        if !self.line.is_empty() {
            let line = std::mem::take(&mut self.line);
            self.emit(&line);
        }
    }

    /// A blank line before a block that is not in a list.
    fn gap(&mut self) {
        if !std::mem::take(&mut self.opened) && self.lists.is_empty() && !self.out.is_empty() {
            let blank = self.prefix.trim_end().to_string();
            self.out.push(vec![(blank, Face::default())]);
        }
    }

    fn piece(&mut self, s: &str, face: Face) {
        // A terminal cell holds no tab or newline.
        let s = &s.replace(char::is_control, " ");
        for (text, _) in &mut self.links {
            text.push_str(s);
        }
        self.line.push((s.to_string(), face));
    }

    fn open_face(&mut self, set: impl FnOnce(&mut Face)) {
        self.faces.push(self.face);
        set(&mut self.face);
    }

    fn close_face(&mut self) {
        self.face = self.faces.pop().unwrap_or_default();
    }

    /// A code or HTML block, line for line.
    fn verbatim(&mut self, text: &str) {
        self.prefix.push_str("  ");
        for l in text.lines() {
            // A terminal cell holds no tab.
            self.emit(&[(l.replace('\t', "    "), Ink::Code.into())]);
        }
        self.prefix.truncate(self.prefix.len() - 2);
    }

    /// The table read, in the room the prefix leaves; `source` when its
    /// columns would get too narrow.
    fn lay_table(&mut self, aligns: &[Alignment], source: &str) {
        let table = std::mem::take(&mut self.table);
        let text_width = |r: &Row| r.iter().map(|(s, _)| cells(s)).sum::<usize>();
        let mut widths: Vec<usize> = (0..aligns.len())
            .map(|i| table.iter().filter_map(|r| r.get(i)).map(text_width).max())
            .map(|w| w.unwrap_or(0).max(1))
            .collect();
        let room = self
            .width
            .saturating_sub(cells(&self.prefix) + 3 * widths.len().saturating_sub(1));
        if widths.iter().map(|w| (*w).min(MIN_COLUMN)).sum::<usize>() > room {
            for l in source.lines() {
                let l = l.trim_start_matches(['>', ' ']);
                self.emit(&[(l.to_string(), Face::default())]);
            }
            return;
        }
        while widths.iter().sum::<usize>() > room {
            if let Some(w) = widths.iter_mut().max_by_key(|w| **w) {
                *w -= 1;
            }
        }
        let faint = Face::from(Ink::Faint);
        for (n, row) in table.iter().enumerate() {
            let columns: Vec<Vec<Row>> = widths
                .iter()
                .enumerate()
                .map(|(i, w)| wrap(row.get(i).map_or(&[][..], |c| c), "", "", *w))
                .collect();
            for y in 0..columns.iter().map(Vec::len).max().unwrap_or(0) {
                let mut line = Row::new();
                for (i, (column, w)) in columns.iter().zip(&widths).enumerate() {
                    if i > 0 {
                        line.push((" │ ".into(), faint));
                    }
                    let cell = column.get(y).cloned().unwrap_or_default();
                    let space = w.saturating_sub(text_width(&cell));
                    let left = match aligns[i] {
                        Alignment::Right => space,
                        Alignment::Center => space / 2,
                        _ => 0,
                    };
                    line.push((" ".repeat(left), Face::default()));
                    line.extend(cell);
                    line.push((" ".repeat(space - left), Face::default()));
                }
                let prefix = self.prefixes().0;
                line.insert(0, (prefix, Face::default()));
                self.out.push(line);
            }
            if n == 0 {
                let rule: Vec<String> = widths.iter().map(|w| "─".repeat(*w)).collect();
                let prefix = self.prefix.clone();
                self.out
                    .push(vec![(prefix, Face::default()), (rule.join("─┼─"), faint)]);
            }
        }
    }
}

/// `text` as rows of at most `width` cells. HTML is shown as text and HTML
/// comments are dropped; without `color`, inline code keeps its backticks.
pub fn render(text: &str, width: usize, color: bool) -> Vec<Row> {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut r = Renderer {
        width,
        ..Renderer::default()
    };
    let mut aligns = Vec::new();
    for (ev, span) in Parser::new_ext(text, opts).into_offset_iter() {
        match ev {
            Event::Start(Tag::Paragraph) => r.gap(),
            Event::Start(Tag::Heading { .. }) => {
                r.flush();
                r.gap();
                r.open_face(|f| f.ink = Ink::Heading);
            }
            Event::End(TagEnd::Paragraph) => r.flush(),
            Event::End(TagEnd::Heading(_)) => {
                r.flush();
                r.close_face();
            }
            Event::Start(Tag::BlockQuote(_)) => {
                r.flush();
                r.gap();
                r.prefix.push_str("│ ");
                r.opened = true;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                r.flush();
                r.prefix.truncate(r.prefix.len() - "│ ".len());
                r.opened = false;
            }
            Event::Start(Tag::CodeBlock(_) | Tag::HtmlBlock) => {
                r.flush();
                r.gap();
                r.raw = Some(String::new());
            }
            Event::End(TagEnd::CodeBlock) => {
                let raw = r.raw.take().unwrap_or_default();
                r.verbatim(&raw);
            }
            Event::End(TagEnd::HtmlBlock) => {
                let raw = r.raw.take().unwrap_or_default();
                if is_comment(&raw) {
                    // Nothing to show, so no blank line for it either.
                    let blank = r.prefix.trim_end();
                    let text = |l: &Row| l.iter().map(|p| p.0.as_str()).collect::<String>();
                    if r.out.last().is_some_and(|l| text(l) == blank) {
                        r.out.pop();
                    }
                } else {
                    r.verbatim(&raw);
                }
            }
            Event::Start(Tag::List(start)) => {
                r.flush();
                if r.bullet.is_some() {
                    r.emit(&[]);
                }
                r.gap();
                r.lists.push(start);
            }
            Event::End(TagEnd::List(_)) => {
                r.lists.pop();
            }
            Event::Start(Tag::Item) => {
                let bullet = match r.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}. ", *n - 1)
                    }
                    _ => "• ".to_string(),
                };
                r.items.push(r.prefix.len());
                r.bullet = Some((r.prefix.len(), bullet.clone()));
                r.prefix.push_str(&" ".repeat(cells(&bullet)));
            }
            Event::End(TagEnd::Item) => {
                r.flush();
                if r.bullet.is_some() {
                    r.emit(&[]);
                }
                let len = r.items.pop().unwrap_or(0);
                r.prefix.truncate(len);
            }
            Event::TaskListMarker(done) => {
                r.piece(if done { "[x] " } else { "[ ] " }, r.face);
            }
            Event::Start(Tag::Table(a)) => {
                r.flush();
                r.gap();
                aligns = a;
            }
            Event::Start(Tag::TableHead) => r.open_face(|f| f.bold = true),
            Event::End(TagEnd::TableCell) => {
                let cell = std::mem::take(&mut r.line);
                r.cells.push(cell);
            }
            Event::End(TagEnd::TableHead) => {
                r.close_face();
                let row = std::mem::take(&mut r.cells);
                r.table.push(row);
            }
            Event::End(TagEnd::TableRow) => {
                let row = std::mem::take(&mut r.cells);
                r.table.push(row);
            }
            Event::End(TagEnd::Table) => r.lay_table(&aligns, &text[span]),
            Event::Start(Tag::Emphasis) => r.open_face(|f| f.italic = true),
            Event::Start(Tag::Strong) => r.open_face(|f| f.bold = true),
            Event::Start(Tag::Strikethrough) => r.open_face(|f| f.struck = true),
            Event::End(TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough) => r.close_face(),
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                r.open_face(|f| f.underline = true);
                r.links.push((String::new(), dest_url.to_string()));
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                r.close_face();
                if let Some((shown, url)) = r.links.pop()
                    && !url.is_empty()
                    && url != shown
                    && url.strip_prefix("mailto:") != Some(&shown)
                {
                    r.piece(&format!(" ({url})"), Ink::Faint.into());
                }
            }
            Event::Text(t) => match &mut r.raw {
                Some(raw) => raw.push_str(&t),
                None => r.piece(&t, r.face),
            },
            Event::Code(c) => {
                let face = Face {
                    ink: Ink::Code,
                    ..r.face
                };
                if color {
                    r.piece(&c, face);
                } else {
                    r.piece(&format!("`{c}`"), face);
                }
            }
            Event::Html(h) => match &mut r.raw {
                Some(raw) => raw.push_str(&h),
                None => r.piece(&h, r.face),
            },
            Event::InlineHtml(h) if !is_comment(&h) => r.piece(&h, r.face),
            Event::SoftBreak | Event::HardBreak => r.flush(),
            Event::Rule => {
                r.flush();
                r.gap();
                let room = r.width.saturating_sub(cells(&r.prefix));
                r.emit(&[("─".repeat(room), Ink::Faint.into())]);
            }
            _ => {}
        }
    }
    r.flush();
    r.out
}
