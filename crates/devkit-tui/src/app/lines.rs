//! The ticket page as lines, wrapped to the width.

use super::{App, Part, View};
use crate::graph;
use crate::markdown::{self, Face, Ink, Row};
use devkit_core::body::is_comment;
use devkit_core::relations::End;
use devkit_core::search;
use devkit_core::star;
use devkit_core::{Checklist, Section, TicketDoc};
use std::collections::HashMap;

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
        let line = |s: String, ink: Ink| Part::Line(vec![(s, ink.into())]);
        let field = |name: &str, value: String| {
            Part::Line(vec![
                (format!("{name:<12}"), Ink::Name.into()),
                (value, Face::default()),
            ])
        };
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
        let text = search::content(&self.ws, item, &mut HashMap::new()).unwrap_or_else(|e| e);
        let file = item.path.to_string_lossy().replace('\\', "/");
        let line = |s: String, ink: Ink| Part::Line(vec![(s, ink.into())]);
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
            View::Board | View::Results => return Vec::new(),
        };
        if graph {
            let rows = graph::plain(&self.graph_rows());
            return rows
                .into_iter()
                .map(|r| vec![(r, Face::default())])
                .collect();
        }
        let width = usize::from(self.width.saturating_sub(2));
        lines
            .iter()
            .flat_map(|part| match part {
                Part::Line(row) => markdown::wrap(row, "", "", width),
                Part::Markdown(text) => markdown::render(text, width, self.color),
            })
            .collect()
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
