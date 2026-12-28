//! The layers of the overlays: the area of each open overlay, from the model alone, in the order
//! of the stack (LAYOUT-5). A layer changes no geometry under it (LAYOUT-6): the panels keep their
//! areas, and the view draws the layers over them.
use super::{App, Body, Focus, Pass, Rect, Rows};
use crate::core::app;
use crate::core::app::overlays::Overlay;
use crate::core::app::query;
use crate::core::app::{info, syntax_question as app_syntax_question};

/// One overlay and its area on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub overlay: Overlay,
    pub area: Rect,
}

/// The layers of the open overlays, from the bottom of the stack to the top.
pub(super) fn layers(app: &App, pass: Pass, screen: Rect, rows: Option<&Rows>) -> Vec<Layer> {
    query::overlays(app)
        .bottom_up()
        .map(|overlay| Layer {
            overlay,
            area: area_of(app, pass, overlay, screen, rows),
        })
        .collect()
}

fn area_of(app: &App, pass: Pass, overlay: Overlay, screen: Rect, rows: Option<&Rows>) -> Rect {
    let t = *info::theme(app);
    match overlay {
        // The find panel stands in the main area, between the top line and the rule.
        Overlay::Find => super::find::find_rect(rows.map_or(screen, |rows| rows.main)),
        // The float stands over the note pane of the screen behind it (FLOAT-8).
        Overlay::Float => query::docs(app).float_rect_in(pass).unwrap_or(screen),
        // The help over the float takes the screen; the other one leaves the status bar free.
        Overlay::Help if query::overlays(app).over(Overlay::Help, Overlay::Float) => {
            super::overlay_keys::help_rect(app, &t, screen)
        }
        Overlay::Help => super::overlay_keys::help_rect(
            app,
            &t,
            rows.map_or(screen, |rows| Rect {
                height: rows.rule.y - screen.y,
                ..screen
            }),
        ),
        Overlay::Tips => super::tips::tips_rect(app, &t, screen),
        Overlay::KeyFloat => super::rekey::key_float_rect(app, screen),
        Overlay::MusicQuestion => {
            super::overlays::question_rect(&t, screen, &super::overlay_keys::music_question(app))
        }
        Overlay::WatchLimit => super::watch_limit::watch_limit_rect(app, &t, screen),
        Overlay::ExternalQuestion => {
            super::overlays::question_rect(&t, screen, &app::external_question(app))
        }
        Overlay::Conflict => super::conflict::conflict_rect(app, &t, screen),
        Overlay::CodexTrust => super::codex_trust::rect(&t, screen),
        Overlay::RecipeQuestion => {
            super::overlays::question_rect(&t, screen, &recipe_question(app))
        }
        Overlay::KeepSettings => super::keep_settings::keep_settings_rect(app, &t, screen),
        Overlay::SyntaxQuestion => {
            super::overlays::question_rect(&t, screen, &syntax_question(app))
        }
        Overlay::WorktreeConfirm => super::overlays::confirm_rect(app, &t, screen),
        Overlay::FilePrompt => rows.map_or(Rect::default(), |rows| rows.status),
        Overlay::BasePick => super::base_pick::base_pick_rect(app, screen),
        Overlay::ChipView => chat_area(rows)
            .and_then(|chat| super::chip_view::chip_view_rect(app, chat))
            .unwrap_or_default(),
    }
}

/// The area of the chat pane, while it is on the screen.
fn chat_area(rows: Option<&Rows>) -> Option<Rect> {
    pane_area(rows, Focus::Claude)
}

/// The area of the pane `focus`, while it is on the screen.
fn pane_area(rows: Option<&Rows>, focus: Focus) -> Option<Rect> {
    match &rows?.body {
        Body::Panes(panes) => panes
            .iter()
            .find(|(pane, _)| *pane == focus)
            .map(|(_, area)| *area),
    }
}

/// The question of the font recipe after the upgrade of the top bar (CMD-31).
pub(super) fn recipe_question(_app: &App) -> String {
    "zendo cannot set the font of this terminal yet. Run `zendo setup fonts` in F5, where an agent finds how?".to_string()
}

/// The question at start about the extensions that no syntax covers (SYNTAX-2).
pub(super) fn syntax_question(app: &App) -> String {
    app_syntax_question::shown_question(app).unwrap_or_default()
}

/// An area of `width` × `height` at the center of `area`, cut to fit in it.
pub(super) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let (w, h) = (width.min(area.width), height.min(area.height));
    Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    }
}
