//! Read mode: the cursor line and its keys.
use super::*;
use crate::keys::ReadAct;

/// Move the read cursor by rows; the view follows it, the column stays where it can.
pub fn move_cursor(app: &mut App, cmds: &mut Commands, by: isize) {
    let rows = crate::app::fit::shown(app);
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::MoveRows { rows, by }));
    crate::agent::work::interact(app, cmds, 1);
}

/// Move the read cursor by chars, across rows.
pub(crate) fn move_col(app: &mut App, cmds: &mut Commands, by: isize) {
    let rows = crate::app::fit::shown(app);
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::MoveCol { rows, right: by > 0 }));
    crate::agent::work::interact(app, cmds, 1);
}

pub(crate) fn key_read(app: &mut App, cmds: &mut Commands, act: Option<ReadAct>) {
    let page = crate::app::fit::view_height(app).saturating_sub(3).max(1) as isize;
    let Some(act) = act else { return };
    if act.name().starts_with("select_") {
        crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Select));
    }
    let before = app.docs.writer.view().cursor();
    read_action(app, cmds, act, page);
    let rows = crate::app::fit::shown(app);
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::SoftStop { rows, act: act.name(), before, now: app.now.instant }));
}

pub(crate) fn step_note(app: &mut App, cmds: &mut Commands, d: isize) {
    if app.docs.files.notes().is_empty() {
        return;
    }
    let i = crate::app::info::note_index(app).unwrap_or(0) as isize + d;
    let i = i.clamp(0, app.docs.files.notes().len() as isize - 1) as usize;
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::app::FilesMsg::ShowNote(i)));
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::ToStart));
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
}

/// The cursor to the start of the next word, or of this or the previous word.
pub(crate) fn move_word(app: &mut App, cmds: &mut Commands, right: bool) {
    let rows = crate::app::fit::shown(app);
    let outs = crate::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::MoveWord { rows, right }));
    let steps = outs.iter().map(|out| if let crate::core::docs::Out::Reader(crate::core::reader::Out::Steps(n)) = out { *n } else { 0 }).sum();
    crate::agent::work::interact(app, cmds, steps);
}

fn read_action(app: &mut App, cmds: &mut Commands, act: ReadAct, page: isize) {
    match act {
        ReadAct::Back if app.docs.writer.say().is_some() => crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay)),
        ReadAct::Back if app.docs.writer.view().anchor().is_some() => crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Unselect)),
        ReadAct::Back if app.agent.view.shown() => crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Hide)),
        ReadAct::Back if app.docs.work.delta_open() => crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::app::WorkMsg::Close)),
        ReadAct::Quit => app.quit = true,
        ReadAct::Write => crate::app::files::start_write(app, cmds, false),
        ReadAct::New => crate::app::float::open_float(app, cmds),
        ReadAct::Notes => crate::app::modes::open_notes(app, cmds),
        ReadAct::Chat => crate::app::chat::toggle_chat(app, cmds),
        ReadAct::Theme => crate::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Open),
        ReadAct::Help => crate::app::input::open_help(app, crate::keys::Pane::Read),
        ReadAct::Delta => crate::agent::work::toggle_delta(app, cmds),
        ReadAct::Tree => crate::app::tree::toggle_tree(app, cmds),
        ReadAct::Upgrade => crate::app::upgrade::version_msg(app, cmds, crate::core::version::Msg::Upgrade),
        ReadAct::Recap => crate::agent::work::recap::recap_now(app, cmds),
        ReadAct::PeekMain => crate::app::version::peek_at(app, cmds, version::Other::Main),
        ReadAct::PeekDisk => crate::app::version::peek_at(app, cmds, version::Other::Disk),
        ReadAct::Review => crate::agent::work::review::review_key(app, cmds),
        ReadAct::RecapToggle => {
            app.state.show_recap = !app.state.show_recap;
            crate::app::cmd::save_state(app, cmds);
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
        ReadAct::Select => crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::reader::Msg::ToggleSelect)),
        ReadAct::Ask => crate::app::selection::ask_about_selection(app, cmds),
        ReadAct::AddToChat => crate::app::selection::add_to_chat(app, cmds),
        ReadAct::Say => crate::app::say::start_say(app, cmds),
        ReadAct::Copy => crate::app::selection::copy_selection(app, cmds),
        ReadAct::Split => crate::app::info::split_document(app, cmds),
        ReadAct::ToSpec => crate::app::spec::note_to_spec(app, cmds),
        ReadAct::NextNote => step_note(app, cmds, 1),
        ReadAct::PrevNote => step_note(app, cmds, -1),
        _ => {}
    }
}
