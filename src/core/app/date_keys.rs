//! The keys of the date selector in the note in write mode, the float and the chat input: they come
//! before every other key while the selector is on (TEXT-15, TEXT-16, TEXT-17).
use super::{App, Commands, KeyCode, KeyEvent};
use crate::text::editor::DateKey;

/// A key while the date selector is on. True when the selector took it.
pub(crate) fn date_key(app: &mut App, cmds: &mut Commands, pane: crate::keys::Pane, k: &KeyEvent) -> bool {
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
            let outs = crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Date(key)));
            outs.iter().any(|o| matches!(o, crate::core::docs::Out::Editor(crate::core::editor::Out::Edited)))
        }
        Pane::Chat => super::chat::input(app, cmds, crate::core::app::ComposerMsg::Date(key)).iter().any(|o| matches!(o, crate::core::app::ComposerOut::Took)),
        _ => false,
    };
    if took && pane == Pane::Write {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(app.now.instant)));
    }
    took
}
