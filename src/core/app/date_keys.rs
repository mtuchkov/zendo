//! The keys of the date selector in the note in write mode, the float and the chat input: they come
//! before every other key while the selector is on (TEXT-15, TEXT-16, TEXT-17).
use super::*;
use crate::text::editor::{DateFormat, DateKey};

impl App {
    /// A key while the date selector is on. True when the selector took it.
    pub(crate) fn date_key(&mut self, pane: crate::keys::Pane, k: &KeyEvent) -> bool {
        use crate::keys::{ChatAct, Pane, WriteAct};
        // The moves of the pane: its arrows, and its enter that takes the date.
        let act = match pane {
            Pane::Write => match self.keys.get::<WriteAct>(k) {
                Some(WriteAct::Up) => Some(DateKey::Up),
                Some(WriteAct::Down) => Some(DateKey::Down),
                Some(WriteAct::Left) => Some(DateKey::Left),
                Some(WriteAct::Right) => Some(DateKey::Right),
                Some(WriteAct::Newline) => Some(DateKey::Enter),
                _ => None,
            },
            _ => match self.keys.get::<ChatAct>(k) {
                Some(ChatAct::Up) => Some(DateKey::Up),
                Some(ChatAct::Down) => Some(DateKey::Down),
                Some(ChatAct::Left) => Some(DateKey::Left),
                Some(ChatAct::Right) => Some(DateKey::Right),
                Some(ChatAct::Send) => Some(DateKey::Enter),
                _ => None,
            },
        };
        let e = match pane {
            Pane::Write => self.writer.editor_mut(),
            Pane::Chat => self.composer_mut().input_mut(),
            _ => return false,
        };
        if e.date.is_none() {
            return false;
        }
        let key = date_move(k, act);
        let took = e.date_key(key);
        if took && pane == Pane::Write {
            self.writer.touch(self.now.instant);
        }
        took
    }

    /// `/` was typed: `//` at the start of a word becomes the date of today (TEXT-15).
    pub(crate) fn slashes_to_date(e: &mut crate::text::editor::Editor, today: chrono::NaiveDate, dates: DateFormat) {
        e.slashes_to_date(today, dates);
    }
}

/// The move of the date selector for a key: the move of an action of the pane, `h`, `j`, `k` and
/// `l` typed alone (TEXT-16), and `esc`, which takes the date as `enter` does.
fn date_move(k: &KeyEvent, act: Option<DateKey>) -> DateKey {
    let alone = !k.modifiers.contains(KeyModifiers::ALT);
    match (act, crate::keys::typed(k).filter(|_| alone)) {
        (Some(key), _) => key,
        (None, Some('k')) => DateKey::Up,
        (None, Some('j')) => DateKey::Down,
        (None, Some('h')) => DateKey::Left,
        (None, Some('l')) => DateKey::Right,
        _ if k.code == KeyCode::Esc => DateKey::Enter,
        _ => DateKey::Other,
    }
}


