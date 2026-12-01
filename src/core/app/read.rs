//! Read mode: the cursor line and its keys.
use super::*;
use crate::keys::ReadAct;

impl App {
    /// Move the read cursor by rows; the view follows it, the column stays where it can.
    pub fn move_cursor(&mut self, by: isize) {
        let shown = self.shown();
        self.writer.view_mut().move_rows(&shown.text, by);
        self.interact(1);
    }

    /// Move the read cursor by chars, across rows.
    pub(crate) fn move_col(&mut self, by: isize) {
        let shown = self.shown();
        self.writer.view_mut().move_col(&shown.text, by > 0);
        self.interact(1);
    }

    pub(crate) fn key_read(&mut self, act: Option<ReadAct>) {
        let page = self.view_height().saturating_sub(3).max(1) as isize;
        let Some(act) = act else { return };
        if act.name().starts_with("select_") {
            self.writer.view_mut().select();
        }
        let before = self.writer.view().cursor();
        self.read_action(act, page);
        let shown = self.shown();
        self.writer.view_mut().soft_stop(&shown.text, act.name(), before, self.now.instant);
    }

    fn read_action(&mut self, act: ReadAct, page: isize) {
        match act {
            ReadAct::Back if self.writer.say().is_some() => self.writer.end_say(),
            ReadAct::Back if self.writer.view().anchor().is_some() => self.writer.view_mut().unselect(),
            ReadAct::Back if self.threads.shown() => self.threads.hide(),
            ReadAct::Back if self.work.delta_open() => self.work.close_delta(),
            ReadAct::Quit => self.quit = true,
            ReadAct::Write => self.start_write(false),
            ReadAct::New => self.open_float(),
            ReadAct::Notes => self.open_notes(),
            ReadAct::Chat => self.toggle_chat(),
            ReadAct::Theme => {
                self.theme_before = self.theme;
                self.writer.set_mode(Mode::Theme);
                self.look_at_fonts();
            }
            ReadAct::Help => self.open_help(crate::keys::Pane::Read),
            ReadAct::Delta => self.toggle_delta(),
            ReadAct::Tree => self.toggle_tree(),
            ReadAct::Upgrade => self.upgrade(),
            ReadAct::Recap => self.recap_now(),
            ReadAct::PeekMain => self.peek_at(version::Other::Main),
            ReadAct::PeekDisk => self.peek_at(version::Other::Disk),
            ReadAct::Review => self.review_key(),
            ReadAct::RecapToggle => {
                self.state.show_recap = !self.state.show_recap;
                self.save_state();
            }
            ReadAct::Layout => self.toggle_layout(),
            ReadAct::Down | ReadAct::SelectDown => self.move_cursor(1),
            ReadAct::Up | ReadAct::SelectUp => self.move_cursor(-1),
            ReadAct::Left | ReadAct::SelectLeft => self.move_col(-1),
            ReadAct::Right | ReadAct::SelectRight => self.move_col(1),
            ReadAct::SelectWordLeft => self.move_word(false),
            ReadAct::SelectWordRight => self.move_word(true),
            ReadAct::PageDown => self.move_cursor(page),
            ReadAct::PageUp => self.move_cursor(-page),
            ReadAct::Top => self.move_cursor(-(isize::MAX / 4)),
            ReadAct::Bottom => self.move_cursor(isize::MAX / 4),
            ReadAct::Select => self.writer.view_mut().toggle_select(),
            ReadAct::Ask => self.ask_about_selection(),
            ReadAct::AddToChat => self.add_to_chat(),
            ReadAct::Say => self.start_say(),
            ReadAct::Copy => self.copy_selection(),
            ReadAct::Split => self.split_document(),
            ReadAct::ToSpec => self.note_to_spec(),
            ReadAct::NextNote => self.step_note(1),
            ReadAct::PrevNote => self.step_note(-1),
            _ => {}
        }
    }

    pub(crate) fn step_note(&mut self, d: isize) {
        if self.files.notes().is_empty() {
            return;
        }
        let i = self.note_index().unwrap_or(0) as isize + d;
        let i = i.clamp(0, self.files.notes().len() as isize - 1) as usize;
        self.files.show_note(i);
        self.writer.view_mut().to_start();
        self.threads.unpin();
    }

    /// The cursor to the start of the next word, or of this or the previous word.
    pub(crate) fn move_word(&mut self, right: bool) {
        let shown = self.shown();
        let steps = self.writer.view_mut().move_word(&shown.text, right);
        self.interact(steps);
    }
}
