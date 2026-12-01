//! The overlays over the panels: one stack in the order of opening (OVERLAY-1, OVERLAY-5). The top
//! overlay is the active panel: it takes the keys and the mouse, and the view draws the overlays
//! from the bottom to the top (OVERLAY-2). An overlay that closes leaves the stack, and the one
//! under it is active again (OVERLAY-3).
use super::App;

/// An overlay that takes every key and every click while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// The question about the music at the first start (LOFI-12).
    MusicQuestion,
    /// The tip menu (TIPS-3).
    Tips,
    /// The window of the change of a key (REKEY-2).
    KeyFloat,
    /// The question before the undo of a change of another writer (UNDO-12).
    ExternalQuestion,
}

/// The open overlays, the one opened last at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlays(Vec<Overlay>);

impl Overlays {
    /// Follow the overlays that are open now: one that closed leaves the stack, and one that
    /// opened goes on top.
    pub fn follow(&mut self, open: &[(Overlay, bool)]) {
        let is_open = |overlay: &Overlay| open.iter().any(|(each, on)| each == overlay && *on);
        self.0.retain(is_open);
        let new: Vec<Overlay> = open.iter().filter(|(each, on)| *on && !self.0.contains(each)).map(|(each, _)| *each).collect();
        self.0.extend(new);
    }

    /// The active overlay.
    pub fn top(&self) -> Option<Overlay> {
        self.0.last().copied()
    }

    /// The overlays from the bottom to the top: the order of the draw.
    pub fn bottom_up(&self) -> impl Iterator<Item = Overlay> + '_ {
        self.0.iter().copied()
    }
}

/// Which overlays are open in `app` now. The state of each is in its part: the stack keeps their
/// order.
pub(crate) fn open_now(app: &App) -> [(Overlay, bool); 4] {
    [
        (Overlay::MusicQuestion, app.music.asking),
        (Overlay::Tips, app.tips.open),
        (Overlay::KeyFloat, app.rekey.float().is_some()),
        (Overlay::ExternalQuestion, app.writer.asks_external()),
    ]
}

#[cfg(test)]
#[path = "overlays_tests.rs"]
mod tests;
