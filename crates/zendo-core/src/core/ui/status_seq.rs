//! The status bar while the first key of a sequence waits (docs/zendo/panes/code-keys.md, NAV-19):
//! the key, and each key that can follow with its action.
use super::{App, Color, Theme};
use crate::core::app::input;
use crate::keys::Pane;

/// The hints of the status bar: the key, the text, and the actions of the key.
type Hints = Vec<(String, String, Vec<(Pane, &'static str)>)>;

/// The badge, its color and the hints while a sequence waits: the first key, the keys that can
/// follow, and `esc`, which drops it. None when no sequence waits.
pub(super) fn sequence(app: &App, t: &Theme) -> Option<(&'static str, Color, Hints)> {
    let (first, follows) = input::seq_follows(app)?;
    let mut hints: Hints = vec![(first.label(), "then".into(), Vec::new())];
    hints.extend(
        follows
            .into_iter()
            .map(|(k, name)| (k.label(), name.replace('_', " "), Vec::new())),
    );
    hints.push(("esc".into(), "cancel".into(), Vec::new()));
    Some(("SEQUENCE", t.acc2, hints))
}
