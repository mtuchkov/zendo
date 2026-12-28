//! The clicks on the elements of the screen: the overlays, the question, the theme picker, the
//! chips, the buttons and the tree; a click elsewhere is a press in a region.
use super::buttons::{click_button, click_panel_button};
use super::{press, wheel_rows};
use crate::core::agent;
use crate::core::app::chip_keys::tools;
use crate::core::app::cli::codex_keys;
use crate::core::app::{
    App, Commands, Focus, MouseButton, MouseEventKind, Overlay, Pointed, PointerMsg, Target,
    base_pick, chip_keys, conflict, count, events, find, float, input, modes, note_tabs, overlays,
    pointer, rekey, side_info, sound, tips, tree, undo, watch_limit,
};
use crate::core::screen::look;
use crate::keys::Pane;

/// The top overlay takes the mouse: only its buttons count, also where they lie outside the
/// float (OVERLAY-2; TIPS-3, REKEY-12, REKEY-25, REKEY-29, LOFI-12, UNDO-12, FILES-91,
/// CODEXCLI-6, CMD-31). A click on its background, off its layer, is a click off it (MOUSE-5,
/// PANES-47). True when the overlay took the event.
pub(super) fn overlay_mouse(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let down = p.kind == MouseEventKind::Down(MouseButton::Left);
    let Some(top) = app.overlays.top() else {
        return false;
    };
    let off = down && p.on(&Target::Backdrop(top)) && !p.on(&Target::Layer(top));
    match top {
        Overlay::Help if off => app.overlays.update(overlays::Msg::Close(Overlay::Help)),
        Overlay::Find if off => find::close_find(app, cmds),
        // A click off the float closes it, as `esc` does (PANES-47).
        Overlay::Float if off => float::close_float(app, cmds),
        // The chip window takes the mouse: the wheel scrolls it, clicks do nothing (CLAUDE-50).
        Overlay::ChipView => wheel_rows(p)
            .into_iter()
            .for_each(|by| chip_keys::scroll_chip_view(app, cmds, by)),
        // The wheel moves the list of the changes of the question of a backup (S77-3).
        Overlay::Conflict if !down => wheel_rows(p)
            .into_iter()
            .for_each(|by| conflict::scroll_conflict(app, cmds, by)),
        // The wheel over the list of the find panel moves its selection.
        Overlay::Find if !down && p.on(&Target::FindList) && wheel_rows(p).is_some() => {
            find::wheel_find(app, cmds, wheel_rows(p) == Some(-1))
        }
        Overlay::Help
        | Overlay::Find
        | Overlay::Float
        | Overlay::WorktreeConfirm
        | Overlay::FilePrompt => return false,
        _ if !down => {}
        question => click_question(app, cmds, question, p),
    }
    true
}

/// A click while a question is the top overlay: only its buttons count.
fn click_question(app: &mut App, cmds: &mut Commands, question: Overlay, p: &Pointed) {
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    match question {
        Overlay::Tips => tips::click_tips(app, cmds, p),
        Overlay::KeyFloat => rekey::click_key_float(app, cmds, p),
        Overlay::MusicQuestion => sound::click_music(app, cmds, p),
        Overlay::WatchLimit => watch_limit::click_watch_limit(app, cmds, p),
        Overlay::BasePick => base_pick::click_window(app, cmds, p),
        Overlay::Conflict => conflict::click_conflict(app, cmds, p),
        Overlay::CodexTrust | Overlay::RecipeQuestion | Overlay::SyntaxQuestion => {
            codex_keys::click(app, cmds, question, p)
        }
        // The window of the quit takes its clicks before the overlays (`quit_wait::drops`).
        Overlay::QuitWindow => {}
        _ => undo::click_external_question(app, cmds, p),
    }
}

/// A click in the tree: a view letter (FILES-73), `[+]` or `[-]`, a row. True when it hit one.
fn click_tree(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if let Some(v) = p.find(|t| {
        if let Target::TreeView(v) = t {
            Some(*v)
        } else {
            None
        }
    }) {
        app.focus = Focus::Tree;
        count::did_by_mouse(app, cmds, Pane::Tree, "view");
        tree::show_tree_view(app, cmds, v);
    } else if let Some(open) = p.find(|t| {
        if let Target::TreeFold(open) = t {
            Some(*open)
        } else {
            None
        }
    }) {
        tree::fold_all(app, cmds, open);
    } else if let Some(to) = p.find(|t| {
        if let Target::TreeMove(to) = t {
            Some(to.clone())
        } else {
            None
        }
    }) {
        // FILES-86: `[→]` selects and opens the new place of a move; `[←]` selects the old one.
        tree::go_to(app, cmds, to);
    } else if let Some(i) = p.find(|t| {
        if let Target::TreeRow(i) = t {
            Some(*i)
        } else {
            None
        }
    }) {
        tree::select_row(app, cmds, i);
        count::did_by_mouse(app, cmds, Pane::Tree, "preview");
        tree::tree_activate(app, cmds, false);
    } else {
        return false;
    }
    true
}

/// A click: a row of the tree opens, a click in a text starts a selection and moves the focus.
pub(super) fn click(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    tools::click(app, cmds, p.on(&Target::DocLine));
    // The open theme picker has the click first: its font list and its font button (FONT-36).
    let held = match modes::look_msg(app, cmds, picker_hit(p)) {
        modes::Route::Took => return,
        route => route == modes::Route::Held,
    };
    if base_pick::click(app, cmds, p)
        || rekey::click_key(app, cmds, p)
        || note_tabs::click_tab(app, cmds, p)
    {
        return;
    }
    if !held {
        focus_pane_at(app, cmds, p);
    }
    if click_button(app, cmds, p) || click_panel_button(app, cmds, p) {
        return;
    }
    if let Some(label) = p.find(|t| {
        if let Target::Chip(label) = t {
            Some(label.clone())
        } else {
            None
        }
    }) {
        app.focus = Focus::Claude;
        let click = agent::Msg::chip_click(side_info::input_slot(app), label);
        return events::agent_msg(app, cmds, click);
    }
    if let Some(content) = p.find(|t| {
        if let Target::MessageChip(content) = t {
            Some(content.clone())
        } else {
            None
        }
    }) {
        let click = agent::Msg::chip_click_message(side_info::input_slot(app), content);
        return events::agent_msg(app, cmds, click);
    }
    if p.on(&Target::DocLine) {
        return tools::doc_msg(app, cmds, true);
    }
    if click_tree(app, cmds, p) {
        return;
    }
    press(app, cmds, p);
}

/// The click for the theme picker: on a font of its font list, or on its font button (FONT-36).
fn picker_hit(p: &Pointed) -> look::Msg {
    let font = p.find(|t| {
        if let Target::FontItem(i) = t {
            Some(*i)
        } else {
            None
        }
    });
    look::Msg::click(font, p.on(&Target::FontButton))
}

/// A click in a pane moves the focus there, as `tab` does; in the chat pane the keys go to the
/// input, and to the transcript only for a click in it (PANES-46).
fn focus_pane_at(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(pane) = p.find(|t| {
        if let Target::Pane(pane) = t {
            Some(*pane)
        } else {
            None
        }
    }) {
        input::focus_on(app, cmds, pane);
    }
}
