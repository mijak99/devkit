//! The ticket page as lines, wrapped to the width.

use super::{App, Role, View};
use crate::graph;
use crate::text;
use devkit_core::relations::End;
use devkit_core::star;
use devkit_core::{Checklist, Section, TicketDoc};

impl App {
    // ---- the ticket view (TUI-004) ----
    pub(super) fn ticket_lines(&self, n: usize) -> Vec<(String, Role)> {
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
        let field =
            |name: &str, value: String| (format!("{name:<12}{value}"), Role::Field(name.len()));
        let mut out = vec![
            (format!("{}  {}", item.id, s("title")), Role::Title),
            (String::new(), Role::Plain),
            field("Status:", s("status")),
            field("Priority:", s("priority")),
            field("Labels:", l("labels").join(", ")),
            field("Assignees:", l("assignee").join(", ")),
            field("Milestone:", s("milestone")),
            field("Blocked by:", blockers.join(", ")),
        ];
        let body = doc.body();
        let mut section = |title: &str, lines: Vec<(String, Role)>| {
            if lines.iter().any(|(l, _)| !l.trim().is_empty()) {
                out.push((String::new(), Role::Plain));
                out.push((title.to_string(), Role::Section));
                out.extend(lines);
            }
        };
        let prose = |t: Option<String>| -> Vec<(String, Role)> {
            t.unwrap_or_default()
                .lines()
                .map(|l| (l.to_string(), Role::Plain))
                .collect()
        };
        section("Description", prose(body.section(Section::Description)));
        for (title, list) in [
            ("Acceptance criteria", Checklist::AcceptanceCriteria),
            ("Definition of done", Checklist::DefinitionOfDone),
        ] {
            let checklist = body.checklist(list);
            let items = checklist.iter().map(|i| {
                let mark = if i.checked { "x" } else { " " };
                let role = if i.checked {
                    Role::Checked
                } else {
                    Role::Plain
                };
                (format!("[{mark}] #{} {}", i.index, i.text), role)
            });
            section(title, items.collect());
        }
        section("Implementation plan", prose(body.section(Section::Plan)));
        section("Implementation notes", prose(body.section(Section::Notes)));
        section("Final summary", prose(body.section(Section::FinalSummary)));
        out
    }

    /// The ticket view's lines wrapped to the screen.
    pub fn wrapped(&self) -> Vec<(String, Role)> {
        let View::Ticket { lines, graph, .. } = &self.view else {
            return Vec::new();
        };
        if *graph {
            let rows = graph::plain(&self.graph_rows());
            return rows.into_iter().map(|r| (r, Role::Plain)).collect();
        }
        let width = usize::from(self.width.saturating_sub(2));
        lines
            .iter()
            .flat_map(|(l, role)| {
                let mut parts = text::wrap(l, width).into_iter();
                let first = parts.next().map(|p| (p, *role));
                first
                    .into_iter()
                    .chain(parts.map(|p| (p, role.continued())))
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
