//! Read mode: the cursor line and its keys.
use super::{App, Commands, Pass, PointerMsg, version};
use crate::core::app::work::{recap, review};
use crate::core::app::{
    ViewMsg, chat, cmd, conflict, delta, docs_calls, events, files, files_apply, fit, float, info,
    input, jumps, library, link_open, modes, note_tabs, pointer, say, selection, spec, steps,
    upgrade, work,
};
use crate::core::docs::editor;
use crate::core::docs::editor::read;
use crate::core::docs::link_open::NoLink;
use crate::core::machine::version as core_version;
use crate::core::screen::look;
use crate::core::{agent, docs};
use crate::keys::{Pane, ReadAct};

#[path = "read_large.rs"]
pub(in crate::core) mod large;

/// Move the read cursor by rows; the view follows it, the column stays where it can.
fn move_cursor(app: &mut App, cmds: &mut Commands, by: isize) {
    fit::reach(app, cmds, by);
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::MoveRows { by }));
    work::interact(app, cmds, 1);
}

/// A turn of the wheel over the read view of the note pane.
pub(in crate::core) fn wheel(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    if !large::wheel(app, cmds, up, n) {
        files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Wheel { up, n }));
        work::interact(app, cmds, 1);
    }
}

/// Move the read cursor by chars, across rows.
pub(in crate::core) fn move_col(app: &mut App, cmds: &mut Commands, by: isize) {
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Reader(read::Msg::MoveCol { right: by > 0 }),
    );
    work::interact(app, cmds, 1);
}

pub(in crate::core) fn key_read(app: &mut App, cmds: &mut Commands, act: Option<ReadAct>) {
    let page = fit::view_height(app).saturating_sub(3).max(1) as isize;
    let Some(act) = act else { return };
    if large::key(app, cmds, act, page) {
        return;
    }
    if act.name().starts_with("select_") {
        files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Select));
    }
    let before = app.docs.read_cursor();
    read_action(app, cmds, act, page);
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Reader(read::Msg::SoftStop {
            act: act.name(),
            before,
        }),
    );
}

fn step_note(app: &mut App, cmds: &mut Commands, d: isize) {
    if !library::step_note(app, cmds, d) {
        return;
    }
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::ToStart));
    // A note that another tab holds shows in that tab, at its place (TABS-4, TABS-16).
    note_tabs::show_tab_of_open(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unpin));
}

/// The cursor to the start of the next word, or of this or the previous word.
pub(in crate::core) fn move_word(app: &mut App, cmds: &mut Commands, right: bool) {
    let outs = docs_calls::docs_update(app, cmds, docs::Msg::Reader(read::Msg::MoveWord { right }));
    let steps = outs
        .iter()
        .map(|out| {
            if let docs::Out::Editor(editor::Out::Steps(n)) = out {
                *n
            } else {
                0
            }
        })
        .sum();
    outs.into_iter()
        .for_each(|out| files_apply::docs_said(app, cmds, out));
    work::interact(app, cmds, steps);
}

fn read_action(app: &mut App, cmds: &mut Commands, act: ReadAct, page: isize) {
    match act {
        ReadAct::Back if app.docs.say_key().is_some() => {
            files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::EndSay))
        }
        ReadAct::Back if app.docs.read_selects() => {
            files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Unselect))
        }
        ReadAct::Back if app.agent.view().shown() => {
            steps::drop_step_read(app, cmds);
            events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Hide));
        }
        ReadAct::Back => delta::close(app, cmds),
        ReadAct::Quit => conflict::quit(app, cmds),
        ReadAct::Write => files::start_write(app, cmds, false),
        // `enter` opens the link under the cursor; elsewhere it starts write mode (LINK-8).
        ReadAct::OpenLink if link_open::open_link_at_reader(app, cmds, NoLink::Write) => {}
        ReadAct::OpenLink => files::start_write(app, cmds, false),
        ReadAct::JumpBack | ReadAct::JumpForward => {
            jumps::go(app, cmds, act == ReadAct::JumpForward);
        }
        // `g d` opens the link under the cursor; elsewhere it does nothing (HIST-5).
        ReadAct::FollowLink => drop(link_open::open_link_at_reader(app, cmds, NoLink::Nothing)),
        ReadAct::New => float::open_float(app, cmds),
        ReadAct::Notes => modes::open_notes(app, cmds),
        ReadAct::Chat => chat::toggle_chat(app, cmds),
        ReadAct::Theme => {
            modes::look_msg(app, cmds, look::Msg::open());
        }
        ReadAct::Help => input::open_help(app, Pane::Read),
        ReadAct::Delta => work::toggle_delta(app, cmds),
        ReadAct::Tree => modes::toggle_tree(app, cmds),
        ReadAct::Upgrade => upgrade::version_msg(app, cmds, core_version::Msg::Upgrade),
        ReadAct::Recap => recap::recap_now(app, cmds),
        ReadAct::PeekMain => version::peek_at(app, cmds, version::Other::Main),
        ReadAct::PeekDisk => version::peek_at(app, cmds, version::Other::Disk),
        ReadAct::Review => review::review_key(app, cmds),
        ReadAct::RecapToggle => {
            app.state.show_recap = !app.state.show_recap;
            cmd::save_state(app, cmds);
        }
        ReadAct::Down | ReadAct::SelectDown => move_cursor(app, cmds, 1),
        ReadAct::Up | ReadAct::SelectUp => move_cursor(app, cmds, -1),
        ReadAct::Left | ReadAct::SelectLeft => move_col(app, cmds, -1),
        ReadAct::Right | ReadAct::SelectRight => move_col(app, cmds, 1),
        ReadAct::SelectWordLeft => move_word(app, cmds, false),
        ReadAct::SelectWordRight => move_word(app, cmds, true),
        ReadAct::PageDown => move_cursor(app, cmds, page),
        ReadAct::PageUp => move_cursor(app, cmds, -page),
        ReadAct::Top => move_cursor(app, cmds, -(isize::MAX / 4)),
        ReadAct::Bottom => move_cursor(app, cmds, isize::MAX / 4),
        ReadAct::Select => {
            files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::ToggleSelect))
        }
        ReadAct::Ask => selection::ask_about_selection(app, cmds),
        ReadAct::AddToChat => selection::add_to_chat(app, cmds),
        ReadAct::Say => say::start_say(app, cmds),
        ReadAct::Copy => selection::copy_selection(app, cmds),
        ReadAct::Split => info::split_document(app, cmds),
        ReadAct::ToSpec => spec::note_to_spec(app, cmds),
        ReadAct::NextNote => step_note(app, cmds, 1),
        ReadAct::PrevNote => step_note(app, cmds, -1),
    }
}

/// A click on the row `row` of the read view: on an annotation, the read view asks its source to
/// take the message of the annotation, and the cursor does not go into it (DOC-22, DOC-23). The
/// rows of the head are no rows of the document.
pub(in crate::core) fn click_annotation(app: &mut App, cmds: &mut Commands, row: usize) -> bool {
    let key = fit::shown_key(app, Pass::Front);
    if !app.docs.read_row_is_note(key, row) {
        return false;
    }
    let click = docs::Msg::Reader(read::Msg::Click(row - app.docs.read_head_rows(key)));
    let outs = docs_calls::docs_update(app, cmds, click);
    let on = |o: &docs::Out| matches!(o, docs::Out::Editor(editor::Out::OnAnnotation { .. }));
    let (on, said): (Vec<_>, Vec<_>) = outs.into_iter().partition(on);
    said.into_iter()
        .for_each(|out| files_apply::docs_said(app, cmds, out));
    if on.is_empty() {
        return false;
    }
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    true
}
