//! The font list of the theme picker under the root (docs/zendo/fonts-tip.md): the root gives it
//! its messages, passes its commands to the runtime, and shows its lines in the flash line
//! (COMP-3, COMP-6).
use super::{App, Cmd, Commands, KeyCode, KeyEvent, Pointed, SafeCmd, Target};
use crate::core::app::info;
use crate::core::fonts::{Key, Msg as FontsMsg, Out as FontsOut};
use crate::keys;

/// A message of the font list. False when the list is closed and leaves the key or the click to
/// the root (COMP-3).
pub(crate) fn fonts_msg(app: &mut App, cmds: &mut Commands, msg: FontsMsg) -> bool {
    let mut used = true;
    for out in app.font_tip.update(msg) {
        match out {
            FontsOut::Do(ask) => cmds.push(Cmd::Fonts(ask)),
            FontsOut::Safe(ask) => cmds.push(Cmd::Safe(SafeCmd::Fonts(ask))),
            FontsOut::Flash(text) => info::flash(app, text),
            FontsOut::Unused => used = false,
        }
    }
    used
}

/// A key of the theme picker as the font list takes it: the keys of the theme picker move, keep
/// and close the open list (FONT-36).
pub(super) fn font_key(k: &KeyEvent, act: Option<keys::ThemeAct>) -> Key {
    use crate::keys::ThemeAct;
    match (k.code, act) {
        (_, Some(ThemeAct::Down)) => Key::Down,
        (_, Some(ThemeAct::Up)) => Key::Up,
        (_, Some(ThemeAct::Keep)) => Key::Keep,
        (KeyCode::Esc, _) | (_, Some(ThemeAct::Cancel | ThemeAct::Font)) => Key::Close,
        _ => Key::Other,
    }
}

/// A click on a font of the open list sets it; true when the list took the click (FONT-35,
/// FONT-36).
pub(super) fn click_font_list(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let hit = p.find(|t| {
        if let Target::FontItem(i) = t {
            Some(*i)
        } else {
            None
        }
    });
    hit.is_some_and(|i| fonts_msg(app, cmds, FontsMsg::Pick(i)))
}
