//! Thin rendering layer: draws the app through the layout cells.

use crate::app::App;
use crate::layout::reflow;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};
use std::path::Path;

const MIN_COL_W: u16 = 24;

pub fn run(app: &mut App, _path: &Path) -> Result<()> {
    let mut term = ratatui::init();
    let result = event_loop(app, &mut term);
    ratatui::restore();
    result
}

fn event_loop(app: &mut App, term: &mut ratatui::DefaultTerminal) -> Result<()> {
    loop {
        term.draw(|f| draw(app, f))?;
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
            match (ctrl, key.code) {
                (_, KeyCode::Char('q')) | (true, KeyCode::Char('c')) => return Ok(()),
                (true, KeyCode::Char('n')) => {
                    if let Some(name) = prompt_inline(term, "new column: ")? {
                        app.board.columns.push(crate::board::Column {
                            title: name,
                            tasks: vec![],
                        });
                    }
                }
                (_, KeyCode::Char('h') | KeyCode::Left) => app.move_left(),
                (_, KeyCode::Char('l') | KeyCode::Right) => app.move_right(),
                (_, KeyCode::Char('k') | KeyCode::Up) => app.move_up(),
                (_, KeyCode::Char('j') | KeyCode::Down) => app.move_down(),
                (_, KeyCode::Char('n') | KeyCode::Char('c')) => {
                    if let Some(text) = prompt_inline(term, "new task: ")? {
                        app.add_task(&text);
                    }
                }
                (_, KeyCode::Char('e')) => {
                    let cur = app.cursor;
                    let old = app
                        .board
                        .columns
                        .get(cur.col)
                        .and_then(|c| c.tasks.get(cur.task))
                        .map(|t| t.text.clone())
                        .unwrap_or_default();
                    if let Some(text) = prompt_inline(term, &format!("edit (old: {old}): "))?
                        && let Some(t) = app
                            .board
                            .columns
                            .get_mut(cur.col)
                            .and_then(|c| c.tasks.get_mut(cur.task))
                    {
                        t.text = text;
                    }
                }
                (_, KeyCode::Char('d')) => app.delete_task(),
                (_, KeyCode::Char(' ') | KeyCode::Tab) => app.toggle_done(),
                (_, KeyCode::Char('H')) => app.move_task_horizontal(-1),
                (_, KeyCode::Char('L')) => app.move_task_horizontal(1),
                _ => {}
            }
        }
    }
}

// Minimal inline prompt at the bottom of the screen (Enter confirms).
fn prompt_inline(term: &mut ratatui::DefaultTerminal, label: &str) -> Result<Option<String>> {
    let mut input = String::new();
    loop {
        term.draw(|f| {
            let area = ratatui::layout::Rect {
                x: 0,
                y: f.area().height - 1,
                width: f.area().width,
                height: 1,
            };
            f.render_widget(
                Paragraph::new(Line::from(format!("{label}{input}_")))
                    .style(Style::new().bg(Color::DarkGray)),
                area,
            );
        })?;
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char(c) => input.push(c),
                KeyCode::Backspace => {
                    input.pop();
                }
                KeyCode::Enter => return Ok(if input.is_empty() { None } else { Some(input) }),
                KeyCode::Esc => return Ok(None),
                _ => {}
            }
        }
    }
}

fn draw(app: &App, f: &mut Frame) {
    let area = f.area();
    let cells = reflow(
        area.width,
        area.height.saturating_sub(0),
        app.board.columns.len(),
        MIN_COL_W,
    );
    for (i, col) in app.board.columns.iter().enumerate() {
        let Some(cell) = cells.get(i) else { continue };
        let selected = i == app.cursor.col;
        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(" {} ({}) ", col.title, col.tasks.len()))
            .border_style(Style::new().fg(if selected {
                Color::Cyan
            } else {
                Color::DarkGray
            }));

        let mut lines = Vec::new();
        for (j, t) in col.tasks.iter().enumerate() {
            let mark = if t.done { "[x]" } else { "[ ]" };
            let is_cursor = selected && j == app.cursor.task;
            let style = Style::new()
                .fg(if t.done {
                    Color::DarkGray
                } else {
                    Color::Reset
                })
                .add_modifier(if is_cursor {
                    Modifier::REVERSED
                } else {
                    Modifier::empty()
                });
            lines.push(Line::styled(format!(" {mark} {}", t.text), style));
        }
        if col.tasks.is_empty() && selected {
            lines.push(Line::styled(
                "  (empty — n to add)",
                Style::new().fg(Color::DarkGray),
            ));
        }
        let inner = block.inner(cell_rect(*cell));
        f.render_widget(block, cell_rect(*cell));
        f.render_widget(Paragraph::new(lines), inner);
    }
    // status line: cursor position + file hint (top-right corner overlay is
    // overkill for v0.1 — put it in the last row if free)
    if area.height > 2 {
        let bar = ratatui::layout::Rect {
            x: 0,
            y: area.height - 1,
            width: area.width,
            height: 1,
        };
        let cells = reflow(area.width, area.height, app.board.columns.len(), MIN_COL_W);
        if let Some(last) = cells.last()
            && last.y + last.h < area.height
        {
            f.render_widget(
                    Paragraph::new(Line::from(" hjkl move · n new · e edit · d del · space done · H/L move card · C-n col · q quit".to_string())).style(Style::new().fg(Color::DarkGray)),
                    bar,
                );
        }
    }
}

fn cell_rect(c: crate::layout::Cell) -> ratatui::layout::Rect {
    ratatui::layout::Rect {
        x: c.x,
        y: c.y,
        width: c.w,
        height: c.h,
    }
}
