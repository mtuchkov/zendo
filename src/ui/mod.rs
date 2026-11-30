//! Drawing. One calm column of text, a status bar, and a side panel for Claude.

pub mod theme;
mod background;
mod chat;
mod chat_plan;
mod questions;
mod steps;
mod chip_view;
pub(crate) mod cli;
mod code_pane;
mod delta_pane;
mod field;
mod find;
mod float;
pub mod frame;
mod layout;
mod memo;
mod overlays;
mod paint;
mod read;
mod read_plan;
mod review;
mod rekey;
mod screen;
mod status;
mod tips;
mod thread;
mod tree;
mod tree_strip;
mod write;

use chat::*;
pub use chat_plan::*;
pub use chip_view::CHIP_DIM;
use chip_view::*;
use cli::*;
use code_pane::*;
pub use delta_pane::*;
use find::*;
pub use float::float_rect;
use float::*;
use frame::Frame as Cache;
pub use layout::*;
use overlays::*;
pub use paint::*;
pub use read::*;
pub use read_plan::*;
pub use screen::{Base, Body, Rows, ScreenLayout, layout};
use review::*;
use status::*;
pub use thread::*;
pub use write::{WritePlan, WriteRows, write_plan};
pub use tree::*;
use write::*;

use crate::app::{ALL_KEY, App, Focus, Item, Mode};
use crate::docs::delta;
use crate::text::select::Region;
use crate::text::code;
use crate::text::markdown::{self, Mark};
use crate::docs::notes::Note;
use crate::ui::theme::{THEMES, Theme};
use chrono::Local;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use unicode_width::UnicodeWidthStr;

/// The width of the text column when the config sets none.
pub const COLUMN: u16 = 76;
const SPIN: [&str; 4] = ["·  ", "·· ", "···", " ··"];

/// Draw the screen. The result is the frame for the mouse and the keys, built from `last`: what a
/// draw does not show keeps its last value.
pub fn draw(f: &mut Frame, app: &mut App, last: Cache) -> Cache {
    let mut fr = last;
    draw_into(f, app, &mut fr);
    fr
}

fn draw_into(f: &mut Frame, app: &mut App, fr: &mut Cache) {
    if app.writer.float().is_some() {
        return draw_float(f, app, fr);
    }
    let t = *app.theme();
    // The geometry is the one that `update` corrected the model with (LAYOUT-2).
    let lay = layout(app);
    let area = lay.area;
    fr.clear_buttons();
    let rows = match &lay.base {
        Base::Hold => {
            fr.regions.clear();
            draw_hold(f, app, &t, area);
            return draw_selection(f, app, &t);
        }
        Base::Terminal(n) => {
            fr.regions.clear();
            draw_cli(f, app, fr, &t, *n, area);
            return draw_selection(f, app, &t);
        }
        Base::Rows(rows) => rows,
    };
    f.render_widget(Block::new().style(Style::new().bg(t.bg).fg(t.fg)), area);
    let (main, rule) = (rows.main, rows.rule);
    fr.clear_places();
    f.render_widget(Paragraph::new("─".repeat(rule.width as usize)).style(Style::new().fg(t.line)), rule);
    fr.view_height = main.height as usize;

    match &rows.body {
        Body::Find => {
            let area = draw_find(f, app, fr, &t, main);
            fr.overlay = Some(area);
        }
        Body::Theme { read, themes } => {
            draw_read(f, app, fr, &t, *read);
            draw_themes(f, app, fr, &t, *themes);
        }
        Body::Panes(panes) => {
            draw_panes(f, app, fr, &t, panes);
            draw_chip_view(f, app, fr, &t);
            if app.mode == Mode::Help {
                // Over the panes and the top line, not over the status bar.
                fr.overlay = Some(draw_help(f, app, fr, &t, Rect { height: rule.y - area.y, ..area }));
            }
        }
    }
    // After the panes: the top line shows the blinking sessions whose buttons are not on the screen.
    draw_top(f, app, fr, &t, rows.top);
    draw_bottom(f, app, fr, &t, rows.status);
    draw_confirm(f, app, &t, area);
    draw_questions(f, app, fr, &t, area);
    tips::draw_tips(f, app, fr, &t, area);
    rekey::draw_key_float(f, app, fr, &t, area);

    draw_selection(f, app, &t);
}

/// The mouse selection on top of the frame; after the release, its text goes to the clipboard.
fn draw_selection(f: &mut Frame, app: &mut App, t: &Theme) {
    let Some(sel) = app.pointer.sel() else { return };
    // A selection in the transcript is one of its rows: the transcript paints it (PANES-50).
    if app.pointer.rows() {
        if app.pointer.take_copy_request() {
            let text = app.threads.transcript().text();
            if sel.chat { app.pointer.send_to_chat(text) } else { app.pointer.copy(text) }
        }
        return;
    }
    if app.pointer.take_copy_request() {
        let text = sel.text(f.buffer_mut());
        if sel.chat {
            // After the frame, the text goes to the chat input as a chip (PANES-44).
            app.pointer.send_to_chat(text);
            return;
        } else if !text.is_empty() {
            app.pointer.copy(text);
        }
    }
    sel.paint(f.buffer_mut(), t.acc2, t.bg);
}

/// The panes side by side, each in its area of the layout; their edges can be dragged.
fn draw_panes(f: &mut Frame, app: &mut App, fr: &mut Cache, t: &Theme, panes: &[(Focus, Rect)]) {
    fr.visible = panes.iter().map(|(pane, _)| *pane).collect();
    fr.pane_rects = panes.to_vec();
    for (i, (p, a)) in panes.iter().enumerate() {
        match p {
            Focus::Tree => draw_tree(f, app, fr, t, *a),
            Focus::Note => draw_left(f, app, fr, t, *a),
            Focus::Delta => draw_delta(f, app, fr, t, *a),
            Focus::Claude => draw_panel(f, app, fr, t, *a),
        }
        // The edge between panes: drag it to resize.
        if i > 0 {
            let dragging = app.pointer.grabbed().is_some_and(|(d, _, _)| d == *p || (d == panes[i - 1].0 && *p == Focus::Note));
            let style = Style::new().fg(if dragging { t.acc2 } else { t.line }).bg(t.bg);
            let rule: Vec<Line> = (0..a.height).map(|_| Line::styled("│", style)).collect();
            f.render_widget(Paragraph::new(rule), Rect { width: 1, ..*a });
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
