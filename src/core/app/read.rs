//! Read mode: the cursor line and its keys.
use super::*;
use crate::keys::ReadAct;

#[path = "read_large.rs"]
pub(crate) mod large;

/// Move the read cursor by rows; the view follows it, the column stays where it can.
fn move_cursor(app: &mut App, cmds: &mut Commands, by: isize) {
    crate::core::app::fit::reach(app, cmds, by);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::MoveRows { by }));
    crate::core::app::work::interact(app, cmds, 1);
}

/// A turn of the wheel over the read view of the note pane.
pub(crate) fn wheel(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    if !large::wheel(app, cmds, up, n) {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Wheel { up, n }));
        crate::core::app::work::interact(app, cmds, 1);
    }
}

/// Move the read cursor by chars, across rows.
pub(crate) fn move_col(app: &mut App, cmds: &mut Commands, by: isize) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::MoveCol { right: by > 0 }));
    crate::core::app::work::interact(app, cmds, 1);
}

pub(crate) fn key_read(app: &mut App, cmds: &mut Commands, act: Option<ReadAct>) {
    let page = crate::core::app::fit::view_height(app).saturating_sub(3).max(1) as isize;
    let Some(act) = act else { return };
    if large::key(app, cmds, act, page) {
        return;
    }
    if act.name().starts_with("select_") {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Select));
    }
    let before = app.docs.writer().view().cursor();
    read_action(app, cmds, act, page);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::SoftStop { act: act.name(), before, now: app.now.instant }));
}

fn step_note(app: &mut App, cmds: &mut Commands, d: isize) {
    if app.docs.files().notes().is_empty() {
        return;
    }
    let i = crate::core::app::info::note_index(app).unwrap_or(0) as isize + d;
    let i = i.clamp(0, app.docs.files().notes().len() as isize - 1) as usize;
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::ShowNote(i)));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::ToStart));
    // A note that another tab holds shows in that tab, at its place (TABS-4, TABS-16).
    crate::core::app::note_tabs::show_tab_of_open(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unpin));
}

/// The cursor to the start of the next word, or of this or the previous word.
pub(crate) fn move_word(app: &mut App, cmds: &mut Commands, right: bool) {
    let outs = crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::MoveWord { right }));
    let steps = outs.iter().map(|out| if let crate::core::docs::Out::Editor(crate::core::editor::Out::Steps(n)) = out { *n } else { 0 }).sum();
    outs.into_iter().for_each(|out| crate::core::app::files_apply::docs_said(app, cmds, out));
    crate::core::app::work::interact(app, cmds, steps);
}

fn read_action(app: &mut App, cmds: &mut Commands, act: ReadAct, page: isize) {
    match act {
        ReadAct::Back if app.docs.writer().say().is_some() => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay)),
        ReadAct::Back if app.docs.writer().view().anchor().is_some() => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect)),
        ReadAct::Back if app.agent.view().shown() => {
            crate::core::app::steps::drop_step_read(app, cmds);
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Hide));
        }
        ReadAct::Back if app.docs.work_view().open => crate::core::app::delta::close(app, cmds),
        ReadAct::Quit => crate::core::app::conflict::quit(app, cmds),
        ReadAct::Write => crate::core::app::files::start_write(app, cmds, false),
        // `enter` opens the link under the cursor; elsewhere it starts write mode (LINK-8).
        ReadAct::OpenLink if crate::core::app::link_open::open_link_at_reader(app, cmds, crate::core::link_open::NoLink::Write) => {}
        ReadAct::OpenLink => crate::core::app::files::start_write(app, cmds, false),
        ReadAct::JumpBack | ReadAct::JumpForward => drop(crate::core::app::jumps::go(app, cmds, act == ReadAct::JumpForward)),
        // `g d` opens the link under the cursor; elsewhere it does nothing (HIST-5).
        ReadAct::FollowLink => drop(crate::core::app::link_open::open_link_at_reader(app, cmds, crate::core::link_open::NoLink::Nothing)),
        ReadAct::New => crate::core::app::float::open_float(app, cmds),
        ReadAct::Notes => crate::core::app::modes::open_notes(app, cmds),
        ReadAct::Chat => crate::core::app::chat::toggle_chat(app, cmds),
        ReadAct::Theme => crate::core::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Open),
        ReadAct::Help => crate::core::app::input::open_help(app, crate::keys::Pane::Read),
        ReadAct::Delta => crate::core::app::work::toggle_delta(app, cmds),
        ReadAct::Tree => crate::core::app::modes::toggle_tree(app, cmds),
        ReadAct::Upgrade => crate::core::app::upgrade::version_msg(app, cmds, crate::core::version::Msg::Upgrade),
        ReadAct::Recap => crate::core::app::work::recap::recap_now(app, cmds),
        ReadAct::PeekMain => crate::core::app::version::peek_at(app, cmds, version::Other::Main),
        ReadAct::PeekDisk => crate::core::app::version::peek_at(app, cmds, version::Other::Disk),
        ReadAct::Review => crate::core::app::work::review::review_key(app, cmds),
        ReadAct::RecapToggle => {
            app.state.show_recap = !app.state.show_recap;
            crate::core::app::cmd::save_state(app, cmds);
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
        ReadAct::Select => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::ToggleSelect)),
        ReadAct::Ask => crate::core::app::selection::ask_about_selection(app, cmds),
        ReadAct::AddToChat => crate::core::app::selection::add_to_chat(app, cmds),
        ReadAct::Say => crate::core::app::say::start_say(app, cmds),
        ReadAct::Copy => crate::core::app::selection::copy_selection(app, cmds),
        ReadAct::Split => crate::core::app::info::split_document(app, cmds),
        ReadAct::ToSpec => crate::core::app::spec::note_to_spec(app, cmds),
        ReadAct::NextNote => step_note(app, cmds, 1),
        ReadAct::PrevNote => step_note(app, cmds, -1),
        _ => {}
    }
}

/// A click on the row `row` of the read view: on an annotation, the read view asks its source to
/// take the message of the annotation, and the cursor does not go into it (DOC-22, DOC-23). The
/// rows of the head are no rows of the document.
pub(crate) fn click_annotation(app: &mut App, cmds: &mut Commands, row: usize) -> bool {
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    if shown.note.get(row) != Some(&true) {
        return false;
    }
    let click = crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Click(row - shown.head));
    let outs = crate::core::app::docs_calls::docs_update(app, cmds, click);
    let on = |o: &crate::core::docs::Out| matches!(o, crate::core::docs::Out::Editor(crate::core::editor::Out::OnAnnotation));
    let (on, said): (Vec<_>, Vec<_>) = outs.into_iter().partition(on);
    said.into_iter().for_each(|out| crate::core::app::files_apply::docs_said(app, cmds, out));
    if on.is_empty() {
        return false;
    }
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    true
}
