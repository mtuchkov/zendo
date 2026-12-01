//! The keys of the date selector in the note in write mode, the float and the chat input: they come
//! before every other key while the selector is on (TEXT-15, TEXT-16, TEXT-17).
use super::*;
use crate::text::editor::{DateFormat, DateKey};

impl App {
    /// A key while the date selector is on. True when the selector took it.
    pub(crate) fn date_key(&mut self, pane: crate::keys::Pane, k: &KeyEvent) -> bool {
        use crate::keys::{DateAct, Pane};
        // The actions of `[date]`, and `esc`, which takes the date as `done` does (TEXT-16, TEXT-17).
        let key = match self.keys.get::<DateAct>(k) {
            Some(DateAct::Greater) => DateKey::Up,
            Some(DateAct::Smaller) => DateKey::Down,
            Some(DateAct::PrevPart) => DateKey::Left,
            Some(DateAct::NextPart) => DateKey::Right,
            Some(DateAct::Done) => DateKey::Enter,
            None if k.code == KeyCode::Esc => DateKey::Enter,
            None => DateKey::Other,
        };
        let e = match pane {
            Pane::Write => self.docs.writer.editor_mut(),
            Pane::Chat => self.composer_mut().input_mut(),
            _ => return false,
        };
        if e.date.is_none() {
            return false;
        }
        let took = e.date_key(key);
        if took && pane == Pane::Write {
            self.docs.writer.touch(self.now.instant);
        }
        took
    }

    /// `/` was typed: `//` at the start of a word becomes the date of today (TEXT-15).
    pub(crate) fn slashes_to_date(e: &mut crate::text::editor::Editor, today: chrono::NaiveDate, dates: DateFormat) {
        e.slashes_to_date(today, dates);
    }
}
