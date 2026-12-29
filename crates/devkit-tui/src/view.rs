//! Draws the model (TUI-002, TUI-004). No state of its own: where a list is
//! scrolled to is kept in the model.

use crate::app::{App, Column, List, Modal, Shown, TABS, Tab, Then, View, scrolled};
use crate::graph::Tone;
use crate::markdown::{Face, Ink};
use crate::text::{cut, tail, width as cells, wrap};
use devkit_core::item::Location;
use devkit_core::renumber;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Clear, Paragraph};

const COLUMN_WIDTH: u16 = 24;
pub(crate) const CARD_HEIGHT: u16 = 3;
const BOARD_KEYS: &str = "? help  h/l column  j/k card  Enter open  H/L move  K/J reorder  / search  F find all  f filter  n new  q quit";
const PLANNING_KEYS: &str = "? help  h/l column  j/k card  Enter open  H/L move  o by release  c new milestone  C close  U promote  e rename  Esc board";
const PLANNED_KEYS: &str = "? help  h/l column  j/k card  Enter open  H/L move  o by milestone  c plan a release  Esc board";
const RELEASES_KEYS: &str =
    "? help  j/k choose  Enter open  c plan a release  M make a release  Esc board";
const FINDINGS_KEYS: &str = "? help  j/k choose  Enter open  o matrix  s commits since  e errors only  I renumber  Esc board";
const MATRIX_KEYS: &str =
    "? help  j/k choose  Enter open  o findings  f from  t to  g only gaps  u future  Esc board";
const SETTINGS_KEYS: &str =
    "? help  j/k choose  Enter edit  c add  - remove  K/J order  d default  ] [ section  Esc board";
const TICKET_KEYS: &str = "? all keys  j/k scroll  r relations  t title  s status  p priority  # labels  a assignees  m milestone  x tick  E description  Esc back";
const HELP: &[&str] = &[
    "Board        1 Board   2 Planning   3 Releases   4 Check   5 Settings",
    "  h l / j k    column / card (arrows too)    g G  first / last",
    "  PgDn PgUp    a screen of cards down / up   Home End  as g G",
    "  Enter        open the ticket",
    "  H L          move to the previous / next column",
    "  K J          move up / down in the column",
    "  n            new ticket",
    "  / f Esc      search / filter / clear both",
    "  F            find in tickets, requirements, ADRs and design documents",
    "  v            show or hide completed and archived tickets",
    "  Tab          next system      q  quit",
    "Edit (board or ticket)",
    "  t s p # a m  title status priority labels assignees milestone",
    "  b R          blocked by, planned release",
    "  E P N S      description plan notes summary in $VISUAL or $EDITOR",
    "  x            tick acceptance criteria and Definition of Done",
    "  + D -        add a criterion / Definition of Done item, remove one",
    "  A I          archive or bring back, renumber",
    "Ticket",
    "  j k scroll (PgDn PgUp Home End too)   r relations   Esc back",
    "Any key closes this.",
];
const PLANNING_HELP: &[&str] = &[
    "Planning     1 Board   2 Planning   3 Releases   4 Check   5 Settings",
    "  h l / j k    column / card (arrows too)    g G  first / last",
    "  PgDn PgUp    a screen of cards down / up   Home End  as g G",
    "  Enter        open the ticket",
    "  H L          move to the previous / next column",
    "  o            by milestone / by planned release",
    "  c            new milestone, or plan a release",
    "  C U e        close, promote to a release, rename the milestone",
    "  e            by release: open the planned release",
    "  / f v Tab    search, filter, other tickets, system, as on the board",
    "  t s p ...    edit the card, as on the board; ? there lists the keys",
    "  Esc          back to the board      q  quit",
    "Any key closes this.",
];

const RELEASES_HELP: &[&str] = &[
    "Releases     1 Board   2 Planning   3 Releases   4 Check   5 Settings",
    "  j k g G      choose (PgDn PgUp Home End too)   Enter  open",
    "  c            plan a release",
    "  M            make the unreleased changes or a planned release",
    "  Tab          next system        Esc  back to the board",
    "A planned release",
    "  t V E        goal, version, draft notes in $VISUAL or $EDITOR",
    "  M            write its notes in the editor, then make it",
    "Nothing is pushed: the page of a release just made says how to.",
    "Any key closes this.",
];

const CHECK_HELP: &[&str] = &[
    "Check        1 Board   2 Planning   3 Releases   4 Check   5 Settings",
    "  j k          choose (PgDn PgUp Home End too)   Enter  open the item",
    "  o            findings / matrix",
    "  Tab          next system        Esc  back to the board",
    "Findings",
    "  s            also check the commits since a tag or revision",
    "  e            errors only / warnings too",
    "  I            renumber an item that shares its ID",
    "Matrix",
    "  f t          the kinds it goes from and to",
    "  g u          only gaps / requirements that are future",
    "Any key closes this.",
];

const SETTINGS_HELP: &[&str] = &[
    "Settings     1 Board   2 Planning   3 Releases   4 Check   5 Settings",
    "  j k g G      choose             ] [  next / previous section",
    "  PgDn PgUp    a screen down / up            Home End  as g G",
    "  Enter        edit; a system or relation type lists its fields",
    "  c            add to this section",
    "  -            remove, archive a milestone, or undo a changed",
    "               built-in relation type",
    "  K J          move a status up / down",
    "  d            make the status the default for new tickets",
    "  Tab          next system        Esc  back to the board",
    "Each change is saved at once.",
    "Any key closes this.",
];

/// A foreground colour, or none under NO_COLOR (TUI-008); bold, dim and
/// reverse video are set apart from it and stay.
fn fg(app: &App, c: Color) -> Style {
    if app.color {
        Style::new().fg(c)
    } else {
        Style::new()
    }
}

fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

fn dim() -> Style {
    Style::new().add_modifier(Modifier::DIM)
}

/// The colour of column `i` by role: first, last, between, unlisted. In
/// planning green is for one whose tickets are all done.
fn column_color(app: &App, i: usize) -> Color {
    if i >= app.configured {
        Color::Red
    } else if app.tab == Tab::Planning {
        match app.cols[i].all_done {
            true => Color::Green,
            false => Color::Blue,
        }
    } else if i == 0 {
        Color::Blue
    } else if i + 1 == app.configured {
        Color::Green
    } else {
        Color::Yellow
    }
}

pub fn draw(app: &App, f: &mut Frame) {
    let area = f.area();
    let url = app.web.as_ref().map(|u| (u, u.chars().count() as u16 + 1));
    let mut url = url.filter(|(_, w)| *w <= area.width);
    let mut room = area.width - url.map_or(0, |(_, w)| w);
    // A message takes the lines it needs, so that a reason can be read to its
    // end, and the address gives way to one that needs more than its line.
    let mut lines = footer(app, usize::from(room));
    if lines.len() > 1 {
        (url, room) = (None, area.width);
        lines = footer(app, usize::from(room));
    }
    let footer = lines;
    let rows = (footer.len() as u16).clamp(1, (area.height / 2).max(1));
    let [top, body, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(rows),
    ])
    .areas(area);
    // TUI-011: the web address keeps the right end of the last line.
    if let Some((url, width)) = url {
        let line = Line::styled(format!("{url} "), dim());
        let last = Rect::new(area.x + room, area.bottom() - 1, width, 1);
        f.render_widget(Paragraph::new(line), last);
    }
    let bottom = Rect {
        width: room,
        ..bottom
    };
    f.render_widget(Paragraph::new(header(app)), top);
    if app.width < 40 || app.height < 10 {
        f.render_widget(Paragraph::new("terminal too small"), body);
    } else {
        match app.view {
            View::Board if app.tab == Tab::Releases => releases(app, f, body),
            View::Board if app.tab == Tab::Check => check(app, f, body),
            View::Board if app.tab == Tab::Settings => settings(app, f, body),
            View::Board => board(app, f, body),
            View::Results => results(app, f, body),
            View::Ticket { .. } | View::Item { .. } | View::Release { .. } => reader(app, f, body),
        }
    }
    match &app.modal {
        // The search line sits at the bottom, so the board stays in view.
        Some(Modal::Prompt(p)) if matches!(p.then, Then::Search { .. }) => {
            let line = Line::from(vec![
                Span::styled("/", fg(app, Color::Yellow)),
                Span::raw(p.text.clone()),
            ]);
            f.render_widget(Paragraph::new(line), bottom);
            f.set_cursor_position(Position::new(bottom.x + 1 + p.cursor as u16, bottom.y));
        }
        modal => {
            f.render_widget(Paragraph::new(footer), bottom);
            if let Some(m) = modal {
                popup(app, m, f);
            }
        }
    }
}

fn header(app: &App) -> Line<'static> {
    let mut right: Vec<Span> = Vec::new();
    if app.tab == Tab::Planning {
        let by = if app.by_release {
            "release"
        } else {
            "milestone"
        };
        right.push(Span::styled(format!("  by {by}"), dim()));
    }
    if app.systems.len() > 1 {
        let s = format!("  [system: {}]", app.system);
        right.push(Span::styled(s, fg(app, Color::Cyan)));
    }
    let yellow = |s: String| Span::styled(s, fg(app, Color::Yellow));
    if !app.words.trim().is_empty() {
        right.push(yellow(format!("  /{}", app.words.trim())));
    }
    for (k, v) in &app.filters {
        right.push(yellow(format!("  {k}:{v}")));
    }
    if app.all {
        right.push(yellow("  +completed +archived".into()));
    }
    let used: usize = right.iter().map(|s| cells(&s.content)).sum();
    let names: usize = TABS.iter().map(|(_, n)| n.len() + 4).sum();
    // Without room for every name, the views not shown keep their digits.
    let short = 7 + names + used > usize::from(app.width);
    let mut spans = vec![Span::styled(" devkit", bold())];
    for (i, (tab, name)) in TABS.iter().enumerate() {
        let shown = *tab == app.tab;
        let text = match short && !shown {
            true => format!("  {}", i + 1),
            false => format!("  {} {name}", i + 1),
        };
        spans.push(Span::styled(text, if shown { bold() } else { dim() }));
    }
    spans.extend(right);
    Line::from(spans)
}

fn footer(app: &App, width: usize) -> Vec<Line<'static>> {
    if let Some(m) = &app.message {
        let style = if m.error {
            fg(app, Color::Red).patch(bold())
        } else {
            fg(app, Color::Green)
        };
        let lines = m.text.lines().flat_map(|l| wrap(&format!(" {l}"), width));
        return lines.map(|l| Line::styled(l, style)).collect();
    }
    let keys = match (&app.modal, &app.view) {
        (Some(Modal::Prompt(_)), _) => "Enter save  Esc cancel",
        (Some(Modal::Choice(c)), _) if matches!(c.then, Then::Renumber(_)) => {
            match c.options.is_empty() {
                true => "Enter renumber  Esc cancel",
                false => "Enter renumber  Space tick  j/k choose  Esc cancel",
            }
        }
        (Some(Modal::Choice(_)), _) => "up/down choose  Enter select  Esc cancel",
        (Some(Modal::Help), _) => "any key closes",
        (None, View::Ticket { .. }) => TICKET_KEYS,
        (None, View::Board) => match (app.tab, app.by_release) {
            (Tab::Board, _) => BOARD_KEYS,
            (Tab::Planning, false) => PLANNING_KEYS,
            (Tab::Planning, true) => PLANNED_KEYS,
            (Tab::Releases, _) => RELEASES_KEYS,
            (Tab::Check, _) if app.check.matrix => MATRIX_KEYS,
            (Tab::Check, _) => FINDINGS_KEYS,
            (Tab::Settings, _) => SETTINGS_KEYS,
        },
        (None, View::Release { shown, .. }) => match shown {
            Shown::Planned(_) => {
                "? all keys  j/k scroll  t goal  V version  E notes  M make the release  Esc back"
            }
            Shown::Unreleased => "? all keys  j/k scroll  M make a release  Esc back",
            _ => "? all keys  j/k scroll  Esc back",
        },
        (None, View::Results) => "j/k choose  Enter open  F find again  ? all keys  Esc board",
        (None, View::Item { place, .. }) if renumber::can(place.kind) => {
            "j/k scroll  I renumber  F find again  ? all keys  Esc back"
        }
        (None, View::Item { .. }) => "j/k scroll  F find again  ? all keys  Esc back",
    };
    vec![Line::styled(format!(" {keys}"), dim())]
}

fn board(app: &App, f: &mut Frame, area: Rect) {
    let n = app.cols.len();
    if n == 0 {
        return;
    }
    let visible = usize::from((area.width / COLUMN_WIDTH).max(1)).min(n);
    let first = app.place_key(app.col).map_or(0, |(by, _)| {
        app.scroll(List::Columns(by), app.col, app.col + 1, visible, n)
    });
    let w = area.width / visible as u16;
    for (i, col) in app.cols[first..first + visible].iter().enumerate() {
        let x = area.x + i as u16 * w;
        let rect = Rect {
            x,
            y: area.y,
            width: if i + 1 == visible {
                area.x + area.width - x
            } else {
                w
            },
            height: area.height,
        };
        let selected = first + i == app.col;
        let mut style = fg(app, column_color(app, first + i));
        if selected {
            style = style.patch(bold());
        }
        let block = Block::bordered()
            .title(Span::styled(
                heading(col, usize::from(rect.width.saturating_sub(2))),
                style,
            ))
            .border_style(style);
        let mut inner = block.inner(rect);
        f.render_widget(block, rect);
        if app.tab == Tab::Planning {
            let note = cut(&format!(" {}", col.note), usize::from(inner.width));
            f.render_widget(
                Paragraph::new(note).style(dim()),
                Rect { height: 1, ..inner },
            );
            inner.y += 1;
            inner.height = inner.height.saturating_sub(1);
        }
        let per = usize::from(inner.height / CARD_HEIGHT).max(1);
        let row = if selected {
            app.row
        } else {
            app.row_in(first + i)
        };
        let start = app.place_key(first + i).map_or(0, |(by, key)| {
            app.scroll(List::Column(by, key), row, row + 1, per, col.cards.len())
        });
        for (j, &item) in col.cards.iter().skip(start).take(per).enumerate() {
            let this = selected && start + j == app.row;
            let item = &app.ws.items[item];
            let width = usize::from(inner.width);
            let text = card(app, item, width, this);
            let style = if this {
                Style::new().add_modifier(Modifier::REVERSED)
            } else {
                Style::new()
            };
            let rect = Rect {
                x: inner.x,
                y: inner.y + j as u16 * CARD_HEIGHT,
                width: inner.width,
                height: CARD_HEIGHT.min(inner.height - j as u16 * CARD_HEIGHT),
            };
            f.render_widget(Paragraph::new(text).style(style), rect);
        }
    }
    if app.cols.iter().all(|c| c.cards.is_empty())
        && (!app.words.trim().is_empty() || !app.filters.is_empty())
    {
        let mid = Rect {
            y: area.y + area.height / 2,
            height: 1,
            ..area
        };
        f.render_widget(Paragraph::new("no ticket matches").centered(), mid);
    }
}

/// A column's heading: what it is and how many cards it shows, whole.
fn heading(col: &Column, width: usize) -> String {
    let name = match &col.id {
        Some(id) if col.title.is_empty() => id.clone(),
        Some(id) => format!("{id} {}", col.title),
        None => col.title.clone(),
    };
    let count = format!(" ({}) ", col.cards.len());
    format!(
        " {}{count}",
        cut(&name, width.saturating_sub(count.len() + 1))
    )
}

/// A card's three lines. The selected one is plain, so reverse video alone
/// marks it.
fn card(app: &App, item: &devkit_core::Item, width: usize, selected: bool) -> Text<'static> {
    let t = item.ticket.clone().unwrap_or_default();
    let paint = |c: Color| if selected { Style::new() } else { fg(app, c) };
    let (mark, mark_style) = match t.priority.as_deref().map(str::to_lowercase).as_deref() {
        Some("high") => ("!", paint(Color::Red).patch(bold())),
        Some("medium") => ("·", paint(Color::Yellow)),
        _ => (" ", Style::new()),
    };
    let dimmed = if selected { Style::new() } else { dim() };
    // TUI-012: a ticket that is not active says where it is.
    let (place, title_style) = match item.location {
        Location::Active => ("", Style::new()),
        Location::Completed => (" completed", dimmed),
        Location::Archived => (" archived", dimmed),
    };
    // Planning's columns do not say the status.
    let status = match app.tab {
        Tab::Planning => format!(" {}", t.status.as_deref().unwrap_or_default()),
        _ => String::new(),
    };
    let first = Line::from(vec![
        Span::raw(if selected { "▶" } else { " " }),
        Span::styled(item.id.clone(), paint(Color::Cyan)),
        Span::raw(" "),
        Span::styled(mark, mark_style),
        Span::raw(status),
        Span::styled(place, dimmed),
    ]);
    let title = format!(" {}", cut(&item.title, width.saturating_sub(1)));
    let title = Line::styled(title, title_style);
    let mut meta = Vec::new();
    for part in [t.labels.join(","), t.assignee.join(",")] {
        if !part.is_empty() {
            meta.push(part);
        }
    }
    let labels = meta.join(" · ");
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(cut(&labels, width.saturating_sub(8)), dimmed),
    ];
    if t.ac_total > 0 {
        let style = if t.ac_done == t.ac_total {
            paint(Color::Green)
        } else {
            dimmed
        };
        let sep = if labels.is_empty() { "" } else { " · " };
        spans.push(Span::styled(
            format!("{sep}{}/{}", t.ac_done, t.ac_total),
            style,
        ));
    }
    Text::from(vec![first, title, Line::from(spans)])
}

/// The results of a search over every kind, two lines each (TUI-014).
fn results(app: &App, f: &mut Frame, area: Rect) {
    let Some(found) = &app.found else {
        return;
    };
    let title = format!(" {} ({}) ", found.words.trim(), found.hits.len());
    let block = Block::bordered().title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);
    if found.hits.is_empty() {
        f.render_widget(Paragraph::new("nothing found").centered(), inner);
        return;
    }
    let per = usize::from(inner.height / 2).max(1);
    let start = app.scroll(List::Results, found.at, found.at + 1, per, found.hits.len());
    let width = usize::from(inner.width);
    let mut lines = Vec::new();
    for (i, (n, snippet)) in found.hits.iter().enumerate().skip(start).take(per) {
        let item = &app.ws.items[*n];
        let this = i == found.at;
        let mark = if this { "▶" } else { " " };
        let place = match item.location {
            Location::Active => "",
            Location::Completed => ", completed",
            Location::Archived => ", archived",
        };
        let kind = format!("({}{place})", item.kind.name());
        let head = cut(&format!("{mark}{} {} {kind}", item.id, item.title), width);
        let style = if this {
            Style::new().add_modifier(Modifier::REVERSED)
        } else {
            Style::new()
        };
        lines.push(Line::styled(head, style));
        lines.push(Line::styled(cut(&format!("   {snippet}"), width), dim()));
    }
    f.render_widget(Paragraph::new(lines), inner);
}

/// The releases of the shown system (TUI-016).
fn releases(app: &App, f: &mut Frame, area: Rect) {
    let title = match app.reading() {
        true => " Releases · reading… ",
        false => " Releases ",
    };
    let block = Block::bordered().title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let Some(r) = app.releases.as_ref().filter(|r| r.system == app.system) else {
        f.render_widget(Paragraph::new("reading…").style(dim()), inner);
        return;
    };
    let width = usize::from(inner.width);
    let mut top: Vec<Line> = Vec::new();
    if let Some(why) = &r.why {
        let style = fg(app, Color::Red).patch(bold());
        top.extend(wrap(why, width).into_iter().map(|l| Line::styled(l, style)));
    }
    let per = usize::from(inner.height).saturating_sub(top.len()).max(1);
    let start = app.scroll(List::Releases, r.at, r.at + 1, per, r.rows.len());
    let rows = r.rows.iter().enumerate().skip(start).take(per);
    top.extend(rows.map(|(i, (_, text))| choice_line(text, i == r.at, width)));
    if !r.rows.iter().any(|(s, _)| *s != Shown::Unreleased) {
        top.push(Line::styled(" no releases", dim()));
    }
    f.render_widget(Paragraph::new(top), inner);
}

/// What `check` finds, or the matrix (TUI-017).
fn check(app: &App, f: &mut Frame, area: Rect) {
    let c = &app.check;
    let mut title = match c.matrix {
        true => format!(" Matrix · {} to {}", c.from.name(), c.to.name()),
        false => " Findings".to_string(),
    };
    for (on, text) in [
        (c.matrix && c.gaps, "only gaps"),
        (c.matrix && c.future, "future too"),
        (!c.matrix && c.errors_only, "errors only"),
        (app.reading(), "reading…"),
    ] {
        if on {
            title += &format!(" · {text}");
        }
    }
    if !c.matrix && !c.since.is_empty() {
        title += &format!(" · commits since {}", c.since);
    }
    let block = Block::bordered().title(title + " ");
    let inner = block.inner(area);
    f.render_widget(block, area);
    let Some(list) = app.check_list() else {
        f.render_widget(Paragraph::new("reading…").style(dim()), inner);
        return;
    };
    let width = usize::from(inner.width);
    let red = fg(app, Color::Red).patch(bold());
    let mut top: Vec<Line> = Vec::new();
    if let Some(why) = &list.why {
        top.extend(wrap(why, width).into_iter().map(|l| Line::styled(l, red)));
    }
    top.extend(wrap(&list.summary, width).into_iter().map(Line::raw));
    let room = usize::from(inner.height).saturating_sub(top.len()).max(1);
    // A long message takes several lines; the chosen row stays whole in view.
    // The headings right above it come along, as the cursor never stops there.
    let (mut lines, mut above, mut first, mut end) = (Vec::new(), 0, 0, 0);
    for (n, row) in list.rows.iter().enumerate() {
        if !app.check_shows(row) {
            continue;
        }
        let chosen = n == list.at && row.stop;
        let style = match (chosen, row.stop, row.bad) {
            (true, ..) => Style::new().add_modifier(Modifier::REVERSED),
            (_, false, _) => bold(),
            (_, _, true) => fg(app, Color::Red),
            _ => Style::new(),
        };
        for (i, l) in wrap(&row.text, width.saturating_sub(1))
            .into_iter()
            .enumerate()
        {
            let mark = if chosen && i == 0 { "▶" } else { " " };
            lines.push(Line::styled(format!("{mark}{l}"), style));
        }
        if chosen {
            (first, end) = (above, lines.len());
        }
        if row.stop {
            above = lines.len();
        }
    }
    let shown = match c.matrix {
        true => List::Matrix,
        false => List::Findings,
    };
    let start = app.scroll(shown, first, end, room, lines.len());
    top.extend(lines.into_iter().skip(start).take(room));
    f.render_widget(Paragraph::new(top), inner);
}

/// The shown system's settings and the repository's (TUI-018).
fn settings(app: &App, f: &mut Frame, area: Rect) {
    let block = Block::bordered().title(" Settings ");
    let inner = block.inner(area);
    f.render_widget(block, area);
    let s = &app.settings;
    let width = usize::from(inner.width);
    let mut top: Vec<Line> = Vec::new();
    for why in s.reasons() {
        let style = fg(app, Color::Red).patch(bold());
        top.extend(wrap(why, width).into_iter().map(|l| Line::styled(l, style)));
    }
    let per = usize::from(inner.height).saturating_sub(top.len()).max(1);
    // A heading right above comes along, as the cursor never stops there.
    let before = s.rows.iter().take(s.at);
    let first = s.at - before.rev().take_while(|r| r.heading).count();
    let start = app.scroll(List::Settings, first, s.at + 1, per, s.rows.len());
    let rows = s.rows.iter().enumerate().skip(start).take(per);
    top.extend(rows.map(|(i, r)| match (r.heading, &r.key) {
        (true, _) => Line::styled(cut(&r.text, width), bold()),
        (_, None) if i != s.at => choice_line(&format!("  {}", r.text), false, width).style(dim()),
        _ => choice_line(&format!("  {}", r.text), i == s.at, width),
    }));
    f.render_widget(Paragraph::new(top), inner);
}

/// A row of a list, the chosen one marked and in reverse video.
fn choice_line(text: &str, chosen: bool, width: usize) -> Line<'static> {
    let mark = if chosen { "▶" } else { " " };
    let style = if chosen {
        Style::new().add_modifier(Modifier::REVERSED)
    } else {
        Style::new()
    };
    Line::styled(cut(&format!("{mark}{text}"), width), style)
}

fn reader(app: &App, f: &mut Frame, area: Rect) {
    if let View::Release { lines: None, .. } = &app.view {
        let text = Paragraph::new("reading…").style(dim());
        return f.render_widget(text.block(Block::bordered()), area);
    }
    let name = match &app.view {
        View::Release { shown, .. } => match shown {
            Shown::Unreleased => "Unreleased".to_string(),
            Shown::Planned(v) | Shown::Made(v) | Shown::Composite(v) => v.clone(),
        },
        _ => String::new(),
    };
    let (id, scroll, graph) = match &app.view {
        View::Release { scroll, .. } => (&name, scroll, &false),
        View::Ticket {
            id, scroll, graph, ..
        } => (id, scroll, graph),
        View::Item { place, scroll, .. } => (&place.id, scroll, &false),
        View::Board | View::Results => return,
    };
    let title = if *graph {
        format!(" {id} · relationships ")
    } else if matches!(app.view, View::Release { .. }) && app.reading() {
        format!(" {id} · reading… ")
    } else {
        format!(" {id} ")
    };
    let block = Block::bordered().title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let lines: Vec<Line> = if *graph {
        app.graph_rows()
            .into_iter()
            .skip(*scroll)
            .take(usize::from(inner.height))
            .map(|row| {
                Line::from(
                    row.into_iter()
                        .map(|(s, t)| Span::styled(s, tone(app, t)))
                        .collect::<Vec<_>>(),
                )
            })
            .collect()
    } else {
        app.wrapped()
            .into_iter()
            .skip(*scroll)
            .take(usize::from(inner.height))
            .map(|row| {
                Line::from(
                    row.into_iter()
                        .map(|(s, f)| Span::styled(s, face(app, f)))
                        .collect::<Vec<_>>(),
                )
            })
            .collect()
    };
    f.render_widget(Paragraph::new(lines), inner);
}

fn tone(app: &App, t: Tone) -> Style {
    match t {
        Tone::Plain => Style::new(),
        Tone::Edge => dim(),
        Tone::Done => fg(app, Color::Green),
        Tone::Missing => fg(app, Color::Red),
        Tone::Centre => bold(),
        Tone::CentreDone => fg(app, Color::Green).patch(bold()),
    }
}

/// The style of a piece of the ticket view.
fn face(app: &App, f: Face) -> Style {
    let mut style = match f.ink {
        Ink::Plain => Style::new(),
        Ink::Title => bold(),
        Ink::Section => fg(app, Color::Cyan).patch(bold()),
        Ink::Name | Ink::Faint => dim(),
        Ink::Checked => fg(app, Color::Green),
        Ink::Heading => bold().add_modifier(Modifier::UNDERLINED),
        Ink::Code => fg(app, Color::Magenta),
    };
    for (on, m) in [
        (f.bold, Modifier::BOLD),
        (f.italic, Modifier::ITALIC),
        (f.underline, Modifier::UNDERLINED),
        (f.struck, Modifier::CROSSED_OUT),
    ] {
        if on {
            style = style.add_modifier(m);
        }
    }
    style
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

fn popup(app: &App, m: &Modal, f: &mut Frame) {
    let border = fg(app, Color::Cyan);
    let area = f.area();
    match m {
        Modal::Prompt(p) => {
            let rect = centered(area, 60, 3);
            f.render_widget(Clear, rect);
            let block = Block::bordered()
                .title(format!(" {} ", p.label))
                .border_style(border);
            let inner = block.inner(rect);
            f.render_widget(block, rect);
            // The text ends at the cursor or later; keep the cursor in view.
            let before: String = p.text.chars().take(p.cursor).collect();
            let after: String = p.text.chars().skip(p.cursor).collect();
            let shown = tail(&before, usize::from(inner.width).saturating_sub(1));
            f.render_widget(Paragraph::new(format!("{shown}{after}")), inner);
            f.set_cursor_position(Position::new(inner.x + cells(shown) as u16, inner.y));
        }
        Modal::Choice(c) => {
            let (body, seen) = app.choice_body(c);
            let more = usize::from(seen < body.len());
            let options = app.choice_options(c);
            let height = (seen + more + options.len()) as u16 + 2;
            let rect = centered(area, app.choice_width(c), height);
            f.render_widget(Clear, rect);
            let block = Block::bordered()
                .title(format!(" {} ", c.label))
                .border_style(border);
            let mut inner = block.inner(rect);
            f.render_widget(block, rect);
            let from = c.scroll.min(body.len() - seen);
            let mut text: Vec<Line> = body[from..from + seen]
                .iter()
                .map(|l| Line::raw(l.clone()))
                .collect();
            if more > 0 {
                let left = body.len() - from - seen;
                text.push(Line::styled(format!("PgDn PgUp: {left} more lines"), dim()));
            }
            let above = (text.len() as u16).min(inner.height);
            f.render_widget(
                Paragraph::new(text),
                Rect {
                    height: above,
                    ..inner
                },
            );
            inner.y += above;
            inner.height -= above;
            let per = usize::from(inner.height).max(1);
            let first = options.iter().position(|o| o.0 == c.at).unwrap_or(0);
            let last = options.iter().rposition(|o| o.0 == c.at).unwrap_or(0);
            // An option longer than the list shows its start.
            let end = (last + 1).min(first + per);
            let start = scrolled(c.top.get(), first, end, per, options.len());
            c.top.set(start);
            let lines: Vec<Line> = options
                .iter()
                .enumerate()
                .skip(start)
                .take(per)
                .map(|(n, (i, o))| match *i == c.at {
                    true if n == first => Line::styled(format!("▶ {o}"), bold()),
                    true => Line::styled(format!("  {o}"), bold()),
                    false => Line::raw(format!("  {o}")),
                })
                .collect();
            f.render_widget(Paragraph::new(lines), inner);
        }
        Modal::Help => {
            let help = match (app.tab, &app.view) {
                (Tab::Planning, View::Board) => PLANNING_HELP,
                (Tab::Releases, View::Board | View::Release { .. }) => RELEASES_HELP,
                (Tab::Check, View::Board) => CHECK_HELP,
                (Tab::Settings, View::Board) => SETTINGS_HELP,
                _ => HELP,
            };
            let rect = centered(area, 72, help.len() as u16 + 2);
            f.render_widget(Clear, rect);
            f.render_widget(
                Paragraph::new(help.join("\n"))
                    .block(Block::bordered().title(" Keys ").border_style(border)),
                rect,
            );
        }
    }
}
