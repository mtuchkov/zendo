//! The font list of the theme picker under the root (docs/zendo/fonts-tip.md): the root gives it
//! its messages, passes its commands to the runtime, and shows its lines in the flash line
//! (COMP-3, COMP-6).
use super::{App, Cmd, Commands, SafeCmd};
use crate::core::app::info;
use crate::core::fonts::{Key, Msg as FontsMsg, Out as FontsOut};
use crate::core::picker;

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
pub(super) fn font_key(key: picker::Key) -> Key {
    match key {
        picker::Key::Down => Key::Down,
        picker::Key::Up => Key::Up,
        picker::Key::Keep => Key::Keep,
        picker::Key::Cancel | picker::Key::Font => Key::Close,
        picker::Key::Other => Key::Other,
    }
}
