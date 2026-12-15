//! Without the kitty keyboard protocol, a terminal sends ctrl-shift-k as ctrl-k.
use super::{Key, KeyCode, Keymap, Pane};
use std::iter;

impl Keymap {
    /// Without the kitty keyboard protocol, ctrl-shift-k comes as ctrl-k: when ctrl-k has no action,
    /// it does the action of ctrl-shift-k.
    pub(super) fn shifted(&self, pane: Pane, key: Key) -> Option<&'static str> {
        self.alike(key)
            .nth(1)
            .and_then(|k| self.by_key.get(&(pane, k.into())).copied())
    }

    /// The key, then the key that it means without the kitty keyboard protocol: ctrl-k means
    /// ctrl-shift-k too.
    pub(super) fn alike(&self, key: Key) -> impl Iterator<Item = Key> {
        let alpha = matches!(key.code, KeyCode::Char(c) if c.is_ascii_alphabetic());
        iter::once(key).chain(
            (self.legacy && key.ctrl && !key.shift && alpha).then_some(Key { shift: true, ..key }),
        )
    }
}
