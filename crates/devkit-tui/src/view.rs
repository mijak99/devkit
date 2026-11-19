//! Draws the model (TUI-002, TUI-004). No state of its own.

use crate::app::{App, Modal, Then, View};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Clear, Paragraph};

const COLUMN_WIDTH: u16 = 24;
const CARD_HEIGHT: u16 = 3;
const BOARD_KEYS: &str = "h/l column  j/k card  Enter open  H/L move  K/J reorder  / search  f filter  n new  ? help  q quit";
const TICKET_KEYS: &str = "j/k scroll  t title  s status  p priority  # labels  a assignees  m milestone  E description  Esc back";
const HELP: &[&str] = &[
    "Board",
    "  h l / j k    column / card (arrows too)    g G  first / last",
    "  Enter        open the ticket",
    "  H L          move to the previous / next column",
    "  K J          move up / down in the column",
    "  n            new ticket in this column",
    "  / f Esc      search / filter / clear both",
    "  Tab          next system      q  quit",
    "Edit (board or ticket)",
    "  t s p # a m  title status priority labels assignees milestone",
    "  E            description in $VISUAL or $EDITOR",
    "Ticket: j k scroll, Esc back.   Any key closes this.",
];

pub fn draw(app: &App, f: &mut Frame) {
    let [top, body, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(f.area());
    f.render_widget(Paragraph::new(header(app)), top);
    if app.width < 40 || app.height < 10 {
        f.render_widget(Paragraph::new("terminal too small"), body);
    } else if matches!(app.view, View::Ticket { .. }) {
        reader(app, f, body);
    } else {
        board(app, f, body);
    }
    match &app.modal {
        // The search line sits at the bottom, so the board stays in view.
        Some(Modal::Prompt(p)) if matches!(p.then, Then::Search { .. }) => {
            f.render_widget(Paragraph::new(format!("/{}", p.text)), bottom);
            f.set_cursor_position(Position::new(bottom.x + 1 + p.cursor as u16, bottom.y));
        }
        modal => {
            f.render_widget(Paragraph::new(footer(app)), bottom);
            if let Some(m) = modal {
                popup(m, f);
            }
        }
    }
}

fn header(app: &App) -> String {
    let mut s = String::from(" devkit");
    if app.systems.len() > 1 {
        s += &format!("  [system: {}]", app.system);
    }
    if !app.words.trim().is_empty() {
        s += &format!("  /{}", app.words.trim());
    }
    for (k, v) in &app.filters {
        s += &format!("  {k}:{v}");
    }
    s
}

fn footer(app: &App) -> String {
    if let Some(m) = &app.message {
        return format!(" {}", m.text);
    }
    let keys = match (&app.modal, &app.view) {
        (Some(Modal::Prompt(_)), _) => "Enter save  Esc cancel",
        (Some(Modal::Choice(_)), _) => "up/down choose  Enter select  Esc cancel",
        (Some(Modal::Help), _) => "any key closes",
        (None, View::Ticket { .. }) => TICKET_KEYS,
        (None, View::Board) => BOARD_KEYS,
    };
    format!(" {keys}")
}

fn cut(s: &str, width: usize) -> String {
    if s.chars().count() <= width {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(width.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn board(app: &App, f: &mut Frame, area: Rect) {
    let n = app.cols.len();
    if n == 0 {
        return;
    }
    let visible = usize::from((area.width / COLUMN_WIDTH).max(1)).min(n);
    let first = if app.col >= visible {
        app.col + 1 - visible
    } else {
        0
    };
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
        let block = Block::bordered()
            .title(format!(" {} ({}) ", col.status, col.cards.len()))
            .border_style(if selected {
                Style::new().add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            });
        let inner = block.inner(rect);
        f.render_widget(block, rect);
        let per = usize::from(inner.height / CARD_HEIGHT).max(1);
        let start = if selected && app.row >= per {
            app.row + 1 - per
        } else {
            0
        };
        for (j, &item) in col.cards.iter().skip(start).take(per).enumerate() {
            let this = selected && start + j == app.row;
            let item = &app.ws.items[item];
            let t = item.ticket.clone().unwrap_or_default();
            let mark = match t.priority.as_deref().map(str::to_lowercase).as_deref() {
                Some("high") => "!",
                Some("medium") => "·",
                _ => " ",
            };
            let mut meta: Vec<String> = Vec::new();
            if !t.labels.is_empty() {
                meta.push(t.labels.join(","));
            }
            if !t.assignee.is_empty() {
                meta.push(t.assignee.join(","));
            }
            if t.ac_total > 0 {
                meta.push(format!("{}/{}", t.ac_done, t.ac_total));
            }
            let width = usize::from(inner.width);
            let text = format!(
                "{}{} {}\n {}\n {}",
                if this { "▶" } else { " " },
                item.id,
                mark,
                cut(&item.title, width.saturating_sub(1)),
                cut(&meta.join(" · "), width.saturating_sub(1)),
            );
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

fn reader(app: &App, f: &mut Frame, area: Rect) {
    let View::Ticket { id, scroll, .. } = &app.view else {
        return;
    };
    let block = Block::bordered().title(format!(" {id} "));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let text = app
        .wrapped()
        .into_iter()
        .skip(*scroll)
        .take(usize::from(inner.height))
        .collect::<Vec<_>>()
        .join("\n");
    f.render_widget(Paragraph::new(text), inner);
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

fn popup(m: &Modal, f: &mut Frame) {
    let area = f.area();
    match m {
        Modal::Prompt(p) => {
            let rect = centered(area, 60, 3);
            f.render_widget(Clear, rect);
            let block = Block::bordered().title(format!(" {} ", p.label));
            let inner = block.inner(rect);
            f.render_widget(block, rect);
            let shift = p
                .cursor
                .saturating_sub(usize::from(inner.width).saturating_sub(1));
            let text: String = p.text.chars().skip(shift).collect();
            f.render_widget(Paragraph::new(text), inner);
            f.set_cursor_position(Position::new(inner.x + (p.cursor - shift) as u16, inner.y));
        }
        Modal::Choice(c) => {
            let rect = centered(area, 40, c.options.len() as u16 + 2);
            f.render_widget(Clear, rect);
            let block = Block::bordered().title(format!(" {} ", c.label));
            let inner = block.inner(rect);
            f.render_widget(block, rect);
            let per = usize::from(inner.height).max(1);
            let start = if c.at >= per { c.at + 1 - per } else { 0 };
            let text = c
                .options
                .iter()
                .enumerate()
                .skip(start)
                .take(per)
                .map(|(i, o)| format!("{}{o}", if i == c.at { "▶ " } else { "  " }))
                .collect::<Vec<_>>()
                .join("\n");
            f.render_widget(Paragraph::new(text), inner);
        }
        Modal::Help => {
            let rect = centered(area, 72, HELP.len() as u16 + 2);
            f.render_widget(Clear, rect);
            f.render_widget(
                Paragraph::new(HELP.join("\n")).block(Block::bordered().title(" Keys ")),
                rect,
            );
        }
    }
}
