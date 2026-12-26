//! The ticket page as lines, wrapped to the width.

use super::{App, Choice, Part, View};
use crate::graph;
use crate::markdown::{self, Face, Ink, Row};
use crate::text;
use devkit_core::body::is_comment;
use devkit_core::item::Kind;
use devkit_core::relations::End;
use devkit_core::search;
use devkit_core::star;
use devkit_core::{Checklist, Section, TicketDoc};
use std::collections::HashMap;

pub(super) fn line(s: String, ink: Ink) -> Part {
    Part::Line(vec![(s, ink.into())])
}

pub(super) fn field(name: &str, value: String) -> Part {
    Part::Line(vec![
        (format!("{name:<12}"), Ink::Name.into()),
        (value, Face::default()),
    ])
}

impl App {
    // ---- the ticket view (TUI-004) ----
    pub(super) fn ticket_lines(&self, n: usize) -> Vec<Part> {
        let item = &self.ws.items[n];
        let text = std::fs::read_to_string(self.root.join(&item.path)).unwrap_or_default();
        let doc = TicketDoc::parse(&text);
        let fm = doc.frontmatter();
        let l = |k: &str| fm.and_then(|f| f.get_list(k).ok()).unwrap_or_default();
        let s = |k: &str| {
            fm.and_then(|f| f.get_str(k).ok().flatten())
                .unwrap_or_default()
        };
        let blockers: Vec<String> = self
            .ws
            .links(n)
            .iter()
            .filter(|l| l.name.eq_ignore_ascii_case("blocked by"))
            .map(|l| match l.other {
                End::Item(i) => star::label(&self.ws, *i).id,
                End::Missing(r) => r.clone(),
            })
            .collect();
        let mut out = vec![
            line(format!("{}  {}", item.id, s("title")), Ink::Title),
            line(String::new(), Ink::Plain),
            field("Status:", s("status")),
            field("Priority:", s("priority")),
            field("Labels:", l("labels").join(", ")),
            field("Assignees:", l("assignee").join(", ")),
            field("Milestone:", s("milestone")),
            field("Release:", s("release")),
            field("Blocked by:", blockers.join(", ")),
        ];
        let body = doc.body();
        let mut section = |title: &str, parts: Vec<Part>| {
            if !parts.is_empty() {
                out.push(line(String::new(), Ink::Plain));
                out.push(line(title.to_string(), Ink::Section));
                out.extend(parts);
            }
        };
        let prose = |t: Option<String>| -> Vec<Part> {
            match t {
                // Empty, or nothing but comments.
                Some(t) if is_comment(&t) => Vec::new(),
                // Text that renders to nothing, such as a lone link
                // definition, is shown as written.
                Some(t) if markdown::render(&t, 80, true).is_empty() => {
                    t.lines().map(|l| line(l.to_string(), Ink::Plain)).collect()
                }
                Some(t) => vec![Part::Markdown(t)],
                None => Vec::new(),
            }
        };
        section("Description", prose(body.section(Section::Description)));
        for (title, list) in [
            ("Acceptance criteria", Checklist::AcceptanceCriteria),
            ("Definition of done", Checklist::DefinitionOfDone),
        ] {
            let checklist = body.checklist(list);
            let items = checklist.iter().map(|i| {
                let mark = if i.checked { "x" } else { " " };
                let ink = if i.checked { Ink::Checked } else { Ink::Plain };
                line(format!("[{mark}] #{} {}", i.index, i.text), ink)
            });
            section(title, items.collect());
        }
        section("Implementation plan", prose(body.section(Section::Plan)));
        section("Implementation notes", prose(body.section(Section::Notes)));
        section("Final summary", prose(body.section(Section::FinalSummary)));
        out
    }

    /// A requirement, ADR or design document: its text as the file has it (TUI-014).
    pub(super) fn item_lines(&self, n: usize) -> Vec<Part> {
        let item = &self.ws.items[n];
        if item.kind == Kind::Ticket {
            let file = item.path.to_string_lossy().replace('\\', "/");
            let mut lines = self.ticket_lines(n);
            lines.insert(1, line(format!("ticket, {file}"), Ink::Name));
            return lines;
        }
        let text = search::content(&self.ws, item, &mut HashMap::new()).unwrap_or_else(|e| e);
        let file = item.path.to_string_lossy().replace('\\', "/");
        vec![
            line(format!("{}  {}", item.id, item.title), Ink::Title),
            line(format!("{}, {file}", item.kind.name()), Ink::Name),
            line(String::new(), Ink::Plain),
            Part::Markdown(text),
        ]
    }

    /// The open item's lines wrapped to the screen.
    pub fn wrapped(&self) -> Vec<Row> {
        let (lines, graph) = match &self.view {
            View::Ticket { lines, graph, .. } => (lines, *graph),
            View::Item { lines, .. } => (lines, false),
            View::Release {
                lines: Some(lines), ..
            } => (lines, false),
            View::Release { lines: None, .. } | View::Board | View::Results => return Vec::new(),
        };
        if graph {
            let rows = graph::plain(&self.graph_rows());
            return rows
                .into_iter()
                .map(|r| vec![(r, Face::default())])
                .collect();
        }
        let width = usize::from(self.width.saturating_sub(2));
        let mut out = Vec::new();
        if let View::Release { notice, .. } = &self.view
            && !notice.is_empty()
        {
            for n in notice {
                out.extend(markdown::wrap(
                    &[(n.clone(), Ink::Checked.into())],
                    "",
                    "",
                    width,
                ));
            }
            out.push(Row::new());
        }
        out.extend(lines.iter().flat_map(|part| match part {
            Part::Line(row) => markdown::wrap(row, "", "", width),
            Part::Markdown(text) => markdown::render(text, width, self.color),
        }));
        out
    }

    /// The width of `c`'s frame.
    pub(crate) fn choice_width(&self, c: &Choice) -> u16 {
        let texts = c.options.iter().chain(&c.body).chain([&c.label]);
        let longest = texts.map(|t| text::width(t)).max().unwrap_or(0);
        ((longest + 4).clamp(40, 100) as u16).min(self.width)
    }

    /// The lines of `c`'s options, each with the option it is part of.
    pub(crate) fn choice_options(&self, c: &Choice) -> Vec<(usize, String)> {
        // The frame and the mark of the chosen one take two cells each.
        let width = usize::from(self.choice_width(c)).saturating_sub(4);
        let all = c.options.iter().enumerate();
        all.flat_map(|(i, o)| text::wrap(o, width).into_iter().map(move |l| (i, l)))
            .collect()
    }

    /// The text above `c`'s options, wrapped, and how many lines of it fit
    /// with every option in view.
    pub(crate) fn choice_body(&self, c: &Choice) -> (Vec<String>, usize) {
        let width = usize::from(self.choice_width(c)).saturating_sub(2);
        let lines: Vec<String> = c.body.iter().flat_map(|l| text::wrap(l, width)).collect();
        // The frame takes two lines, and one tells that there is more.
        let room = usize::from(self.height).saturating_sub(self.choice_options(c).len() + 2);
        let fits = lines.len() <= room;
        let seen = if fits {
            lines.len()
        } else {
            room.saturating_sub(1)
        };
        (lines, seen)
    }

    /// The relationship picture of the open ticket, drawn to the screen's
    /// width (TUI-009).
    pub fn graph_rows(&self) -> Vec<graph::Row> {
        match self.current() {
            Some(n) => graph::rows(&self.ws, n, usize::from(self.width.saturating_sub(2))),
            None => Vec::new(),
        }
    }

    pub(super) fn max_scroll(&self) -> usize {
        self.wrapped()
            .len()
            .saturating_sub(usize::from(self.height.saturating_sub(4)))
    }
}
