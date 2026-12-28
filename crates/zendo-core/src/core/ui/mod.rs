//! Drawing. One calm column of text, a status bar, and a side panel for Claude.

mod base_pick;
pub mod caret;
mod chat;
mod chat_buttons;
mod chat_input;
mod chat_plan;
mod chip_view;
pub(in crate::core) mod cli;
pub(in crate::core) mod code_hover;
mod code_pane;
mod codex_trust;
mod conflict;
mod delta_pane;
mod field;
mod find;
mod find_marks;
mod find_query;
mod find_symbols;
mod float;
pub mod frame;
mod hits;
mod layers;
mod layout;
mod quit_window;
use crate::core::app;
use crate::core::app::query;
use crate::text::decor::Decor;
pub use crate::text::memo::asked;
pub(in crate::core) use crate::text::memo::stamp;
mod back_button;
mod overlay_keys;
mod overlays;
mod paint;
mod read;
mod read_head;
mod read_hints;
mod read_large;
mod read_marks;
mod read_plan;
mod rekey;
mod review;
mod screen;
mod side_tabs;
mod status;
mod status_keys;
mod status_seq;
mod tab_row;
mod thread_chips;
mod tips;
mod watch_limit;
pub use thread_chips::{chip_spans_at, chip_styles};
mod tree;
mod tree_head;
mod tree_rows;
mod tree_strip;
mod write;

pub(in crate::core) use crate::core::shared::paint::say_arrow;
pub use crate::core::shared::paint::{SELECTION, SELECTION_DIM, cursor_line, paint};
pub(in crate::core) use crate::core::shared::paint::{tint, tint_keep};
use chat::draw_panel;
use chat_buttons::{BUTTON_W, agent_row};
pub use chat_plan::{ChatPlaces, ChatRows, chat_places, transcript_holds};
pub use chip_view::CHIP_DIM;
pub(in crate::core) use chip_view::chip_view_cells;
use chip_view::{chip_rects, draw_chip_view, draw_doc_line, transcript_chip_rects};
pub(in crate::core) use cli::blink;
use cli::{
    agent_bg, agent_label, button_label, draw_cli, draw_hold, draw_pane_terminal, pulse_bg, titled,
};
pub(in crate::core) use code_pane::code_column;
pub(in crate::core) use conflict::conflict_list_room;
pub(in crate::core) use delta_pane::draw_delta;
pub use delta_pane::{DeltaPlan, delta_plan};
use find::draw_find;
pub(in crate::core) use find::{find_list_rows, find_preview_size};
pub use float::float_rect;
use float::{draw_float, float_date, float_date_label, float_text_area};
use frame::Frame as Cache;
pub use layers::Layer;
pub use layout::{MUSIC, NOTE_MIN, SOUND, UPGRADE, panes, shown_sides, side_widths};
pub(in crate::core) use layout::{column, date_label, draw_left, draw_top};
use overlays::draw_themes;
pub(in crate::core) use paint::draw_over_limit;
pub(in crate::core) use read::{HEAD_ROWS, draw_read, draw_spec_button, note_head, shows_code};
pub(in crate::core) use read_head::title_rows;
pub(in crate::core) use read_marks::spec_button_on;
pub use read_plan::{
    ReadPlan, doc_lines, held_lines, read_area, read_body, read_key, read_key_in, read_key_of,
    read_plan,
};
use review::{confusing_lines, review_lines};
pub use screen::{Base, Body, Rows, ScreenLayout, layout};
use status::draw_bottom;
pub(in crate::core) use tree::draw_tree;
pub use tree::{TreePlan, tree_plan};
use write::draw_write;
pub(in crate::core) use write::live_at;
pub(in crate::core) use write::write_key;
pub use write::{WritePlan, write_columns, write_plan};

use crate::core::app::{
    ALL_KEY, App, DEFAULT_WORDS, Focus, Target, cli as app_cli, info, overlays as app_overlays,
    selection as app_selection, wake,
};
use crate::core::shared::note::Facts;
pub use crate::core::shared::read_place::Pass;
use crate::core::shared::theme;
use crate::core::shared::theme::{THEMES, Theme, blend};
use crate::text::code;
use crate::text::markdown;
use crate::text::select::{Region, Selection};
use chrono::Local;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use unicode_width::UnicodeWidthStr;

/// The width of the text column when the config sets none.
pub const COLUMN: u16 = 76;

/// Draw the screen at the time `at`, which the runtime reads for each frame (VIEW-2, VIEW-8),
/// with the cache of the view `decor`, which the runtime fills (DOC-3). The result names the
/// elements of the frame for the mouse: the runtime keeps them, and the model holds no place of a
/// frame (MOUSE-2). A frame of another size than the model has stays empty: the message with the
/// new size is on its way (LAYOUT-4).
pub fn draw_screen(f: &mut Frame, app: &App, at: app::At, decor: &Decor) -> Vec<(Rect, Target)> {
    if f.area().as_size() != query::screen(app) {
        return Vec::new();
    }
    // The screen: its editor is the note pane. With a float open it is the screen behind the
    // float, without the float and its mouse selection, and the float is the pass in front. The
    // view changes nothing: each pass reads the editor that it draws (VIEW-1, FLOAT-8).
    let screen = draw(f, app, at, Pass::Screen, decor);
    if !query::docs(app).float_open() {
        return screen.hits();
    }
    draw_over(f, app, screen).hits()
}

/// Draw the screen of the model (VIEW-1, VIEW-3): the view reads the model and the cache of the
/// view `decor`, changes nothing, and builds the whole frame. The result names the elements of
/// the frame for the mouse.
pub fn draw<'d>(f: &mut Frame, app: &App, now: app::At, pass: Pass, decor: &'d Decor) -> Cache<'d> {
    let mut fr = Cache::sized(
        f.area().height.saturating_sub(4) as usize,
        70,
        DEFAULT_WORDS,
        now,
    );
    (fr.pass, fr.decor) = (pass, Some(decor));
    draw_into(f, app, &mut fr);
    draw_saving(f, app);
    fr
}

/// While a write runs or waits, "saving…" stands at the right of the bottom row, over each
/// screen: the status bar with a message, the full-screen terminal, the hold screen (WRITE-4,
/// WRITE-7, S76-4); while the quit waits, the line of the wait stands there (WRITE-41).
fn draw_saving(f: &mut Frame, app: &App) {
    let area = f.area();
    // A write that runs or waits shows once it has run a moment (WRITE-4, S76-50); a move that
    // waits holds the exit too (S76-38).
    // The window of the quit names the writes itself (WRITE-42, WRITE-43).
    if app::quit_wait::window(app).is_some() {
        return;
    }
    let text = match app::quit_wait::line(app) {
        Some(line) => format!(" {line} "),
        None if app_cli::writes_done(app) || !wake::saving_shows(app) => return,
        None => " saving… ".to_string(),
    };
    if area.height == 0 {
        return;
    }
    let t = info::theme(app);
    let width = (text.chars().count() as u16).min(area.width);
    let at = Rect {
        x: area.right() - width,
        y: area.bottom() - 1,
        width,
        height: 1,
    };
    f.render_widget(
        Paragraph::new(text).style(Style::new().fg(t.fg).bg(t.panel)),
        at,
    );
}

/// The selection of the mouse that the pass shows: the one of the float is not on the screen
/// behind it.
pub(in crate::core) fn selection(app: &App, pass: Pass) -> Option<Selection> {
    query::pointer(app)
        .view(app_selection::pointer_context(app))
        .sel
        .filter(|_| pass == Pass::Front || !query::docs(app).float_open())
}

/// The float with a new note, over the screen behind it that `draw` drew. The overlays of the
/// stack come over the float too, with their buttons (VIEW-12).
pub fn draw_over<'d>(f: &mut Frame, app: &App, behind: Cache<'d>) -> Cache<'d> {
    let mut fr = behind;
    fr.pass = Pass::Front;
    draw_float(f, app, &mut fr);
    overlays::draw_overlays(f, app, &mut fr, &layout(app, Pass::Front), Pass::Front);
    draw_saving(f, app);
    fr
}

fn draw_into(f: &mut Frame, app: &App, fr: &mut Cache) {
    let pass = fr.pass;
    let t = *info::theme(app);
    // The geometry is the one that `update` corrected the model with (LAYOUT-2).
    let lay = layout(app, pass);
    let area = lay.area;
    fr.screen = area;
    fr.clear_buttons();
    let rows = match &lay.base {
        Base::Hold => {
            fr.regions.clear();
            draw_hold(f, app, &t, area, (fr.now(), fr.decor()));
            return draw_selection(f, app, fr, &t);
        }
        Base::Terminal(n) => {
            fr.regions.clear();
            draw_cli(f, app, fr, &t, *n, area);
            return draw_selection(f, app, fr, &t);
        }
        Base::Rows(rows) => rows,
    };
    f.render_widget(Block::new().style(Style::new().bg(t.bg).fg(t.fg)), area);
    let (main, rule) = (rows.main, rows.rule);
    fr.clear_places();
    f.render_widget(
        Paragraph::new("─".repeat(rule.width as usize)).style(Style::new().fg(t.line)),
        rule,
    );
    fr.view_height = main.height as usize;

    match &rows.body {
        // The find panel covers the main area: the panes keep their places under it, and are not
        // drawn (LAYOUT-6).
        _ if lay.layer(app_overlays::Overlay::Find).is_some() => {}
        Body::Panes(panes) => {
            draw_panes(f, app, fr, &t, panes);
            tab_row::draw_tabs(f, app, fr, &t, rows.tabs);
            back_button::draw_back(f, app, fr, &t);
            code_hover::draw_hover(f, app, fr, &t);
        }
    }
    // The theme picker is a side panel at the right of the note (SIDE-1).
    if let Some(themes) = rows
        .themes
        .filter(|_| lay.layer(app_overlays::Overlay::Find).is_none())
    {
        draw_themes(f, app, fr, &t, themes);
    }
    // After the panes: the top line shows the blinking sessions whose buttons are not on the screen.
    draw_top(f, app, fr, &t, rows.top);
    draw_bottom(f, app, fr, &t, rows.status);
    overlays::draw_overlays(f, app, fr, &lay, Pass::Screen);

    draw_selection(f, app, fr, &t);
}

/// The mouse selection on top of the frame. A selection in the transcript is one of its rows:
/// the transcript paints it (PANES-50).
pub(super) fn draw_selection(f: &mut Frame, app: &App, fr: &Cache, t: &Theme) {
    let Some(sel) = selection(app, fr.pass).filter(|_| {
        !query::pointer(app)
            .view(app_selection::pointer_context(app))
            .rows
    }) else {
        return;
    };
    // The model has the selection in the cells of its region; the frame knows where the region is.
    if let Some((_, area)) = fr.regions.iter().find(|(region, _)| *region == sel.region) {
        sel.at(Position::new(area.x, area.y))
            .paint(f.buffer_mut(), t.acc2, t.bg);
    }
}

/// The panes side by side, each in its area of the layout; their edges can be dragged.
fn draw_panes(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, panes: &[(Focus, Rect)]) {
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
            let dragging = query::pointer(app)
                .view(app_selection::pointer_context(app))
                .grabbed
                .is_some_and(|(d, _, _)| d == *p || (d == panes[i - 1].0 && *p == Focus::Note));
            let style = Style::new()
                .fg(if dragging { t.acc2 } else { t.line })
                .bg(t.bg);
            let rule: Vec<Line> = (0..a.height).map(|_| Line::styled("│", style)).collect();
            f.render_widget(Paragraph::new(rule), Rect { width: 1, ..*a });
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
