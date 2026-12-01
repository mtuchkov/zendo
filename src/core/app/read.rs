//! Read mode: the cursor line and its keys.
use super::*;
use crate::keys::ReadAct;

impl App {
    /// Move the read cursor by rows; the view follows it, the column stays where it can.
    pub fn move_cursor(&mut self, by: isize) {
        let rows = self.shown();
        self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::MoveRows { rows, by }));
        self.interact(1);
    }

    /// Move the read cursor by chars, across rows.
    pub(crate) fn move_col(&mut self, by: isize) {
        let rows = self.shown();
        self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::MoveCol { rows, right: by > 0 }));
        self.interact(1);
    }

    pub(crate) fn key_read(&mut self, act: Option<ReadAct>) {
        let page = self.view_height().saturating_sub(3).max(1) as isize;
        let Some(act) = act else { return };
        if act.name().starts_with("select_") {
            self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::Select));
        }
        let before = self.docs.writer.view().cursor();
        read_action(self, act, page);
        let rows = self.shown();
        self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::SoftStop { rows, act: act.name(), before, now: self.now.instant }));
    }

    pub(crate) fn step_note(&mut self, d: isize) {
        if self.docs.files.notes().is_empty() {
            return;
        }
        let i = self.note_index().unwrap_or(0) as isize + d;
        let i = i.clamp(0, self.docs.files.notes().len() as isize - 1) as usize;
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::ShowNote(i)));
        self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::ToStart));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
    }

    /// The cursor to the start of the next word, or of this or the previous word.
    pub(crate) fn move_word(&mut self, right: bool) {
        let rows = self.shown();
        let outs = self.docs.update(crate::core::docs::Msg::Reader(crate::core::reader::Msg::MoveWord { rows, right }));
        let steps = outs.iter().map(|out| if let crate::core::docs::Out::Reader(crate::core::reader::Out::Steps(n)) = out { *n } else { 0 }).sum();
        self.interact(steps);
    }
}

fn read_action(app: &mut App, act: ReadAct, page: isize) {
    match act {
        ReadAct::Back if app.docs.writer.say().is_some() => app.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay)),
        ReadAct::Back if app.docs.writer.view().anchor().is_some() => app.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::Unselect)),
        ReadAct::Back if app.agent.view.shown() => crate::app::events::agent_msg(app, crate::core::agent::Msg::View(crate::app::ViewMsg::Hide)),
        ReadAct::Back if app.docs.work.delta_open() => app.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Close)),
        ReadAct::Quit => app.quit = true,
        ReadAct::Write => app.start_write(false),
        ReadAct::New => crate::app::float::open_float(app),
        ReadAct::Notes => crate::app::modes::open_notes(app),
        ReadAct::Chat => app.toggle_chat(),
        ReadAct::Theme => crate::app::modes::picker_msg(app, crate::core::picker::Msg::Open),
        ReadAct::Help => app.open_help(crate::keys::Pane::Read),
        ReadAct::Delta => app.toggle_delta(),
        ReadAct::Tree => app.toggle_tree(),
        ReadAct::Upgrade => crate::app::upgrade::version_msg(app, crate::core::version::Msg::Upgrade),
        ReadAct::Recap => crate::agent::work::recap::recap_now(app),
        ReadAct::PeekMain => app.peek_at(version::Other::Main),
        ReadAct::PeekDisk => app.peek_at(version::Other::Disk),
        ReadAct::Review => crate::agent::work::review::review_key(app),
        ReadAct::RecapToggle => {
            app.state.show_recap = !app.state.show_recap;
            crate::app::cmd::save_state(app);
        }
        ReadAct::Down | ReadAct::SelectDown => app.move_cursor(1),
        ReadAct::Up | ReadAct::SelectUp => app.move_cursor(-1),
        ReadAct::Left | ReadAct::SelectLeft => app.move_col(-1),
        ReadAct::Right | ReadAct::SelectRight => app.move_col(1),
        ReadAct::SelectWordLeft => app.move_word(false),
        ReadAct::SelectWordRight => app.move_word(true),
        ReadAct::PageDown => app.move_cursor(page),
        ReadAct::PageUp => app.move_cursor(-page),
        ReadAct::Top => app.move_cursor(-(isize::MAX / 4)),
        ReadAct::Bottom => app.move_cursor(isize::MAX / 4),
        ReadAct::Select => app.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::ToggleSelect)),
        ReadAct::Ask => app.ask_about_selection(),
        ReadAct::AddToChat => app.add_to_chat(),
        ReadAct::Say => crate::app::say::start_say(app),
        ReadAct::Copy => app.copy_selection(),
        ReadAct::Split => app.split_document(),
        ReadAct::ToSpec => crate::app::spec::note_to_spec(app),
        ReadAct::NextNote => app.step_note(1),
        ReadAct::PrevNote => app.step_note(-1),
        _ => {}
    }
}
