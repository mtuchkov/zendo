//! The keys of the date selector in the note in write mode, the float and the chat input: they come
//! before every other key while the selector is on (TEXT-15, TEXT-16, TEXT-17).
use super::{App, Commands, KeyCode, KeyEvent};
use crate::core::app::{docs_calls, files_apply};
use crate::core::docs;
use crate::core::shared::editor_io;
use crate::keys;
use crate::text::editor::DateKey;

/// A key while the date selector is on. True when the selector took it.
pub(in crate::core) fn date_key(
    app: &mut App,
    cmds: &mut Commands,
    pane: keys::Pane,
    k: &KeyEvent,
) -> bool {
    use crate::keys::{DateAct, Pane};
    // The actions of `[date]`, and `esc`, which takes the date as `done` does (TEXT-16, TEXT-17).
    let key = match app.keys.get::<DateAct>(k) {
        Some(DateAct::Greater) => DateKey::Up,
        Some(DateAct::Smaller) => DateKey::Down,
        Some(DateAct::PrevPart) => DateKey::Left,
        Some(DateAct::NextPart) => DateKey::Right,
        Some(DateAct::Done) => DateKey::Enter,
        None if k.code == KeyCode::Esc => DateKey::Enter,
        None => DateKey::Other,
    };
    let took = match pane {
        Pane::Write => {
            let outs = docs_calls::docs_update(
                app,
                cmds,
                docs::Msg::editor_key(editor_io::Key::Date(key)),
            );
            outs.iter()
                .any(|o| matches!(o, docs::Out::Editor(editor_io::Out::Edited)))
        }
        Pane::Chat => super::chat::date_key(app, cmds, key),
        _ => false,
    };
    if took && pane == Pane::Write {
        files_apply::docs_msg(app, cmds, docs::Msg::editor_touch());
    }
    took
}
