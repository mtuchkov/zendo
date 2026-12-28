//! The overlays over the panels: one stack in the order of opening (OVERLAY-1, OVERLAY-5). The top
//! overlay is the active panel: it takes the keys and the mouse, and the view draws the overlays
//! from the bottom to the top (OVERLAY-2). An overlay that closes leaves the stack, and the one
//! under it is active again (OVERLAY-3).
use super::App;
use crate::core::app::{quit_wait, side_info};
use crate::core::screen::side;

/// An overlay that takes every key and every click while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// The question about the music at the first start (LOFI-12).
    MusicQuestion,
    /// The question of the limit of the watches of the tree (FILES-104, FILES-105).
    WatchLimit,
    /// The tip menu (TIPS-3).
    Tips,
    /// The window of the change of a key (REKEY-2).
    KeyFloat,
    /// The question before the undo of a change of another writer (UNDO-12).
    ExternalQuestion,
    /// The keys of a pane (PANES-30); any key closes it (PANES-47).
    Help,
    /// The find panel over the panes (FIND-1, FIND-12).
    Find,
    /// The float with a new note: a second editor over the screen (FLOAT-1).
    Float,
    /// The window with the text of a chip of the chat (CLAUDE-50).
    ChipView,
    /// The question of a backup `name~~` that waits: which version stays (WRITE-18, WRITE-23).
    Conflict,
    /// The question before a file action in a worktree while its agent answers (FILES-37).
    WorktreeConfirm,
    /// The question or the field of a file action in the status bar (FILES-30).
    FilePrompt,
    /// The base window of the worktree changed view (FILES-91).
    BasePick,
    /// The question whether Codex may trust the hooks of zendo (CODEXCLI-6).
    CodexTrust,
    /// The question of the font recipe after the upgrade of the top bar (CMD-31).
    RecipeQuestion,
    /// The question at start about the extensions that no syntax covers (SYNTAX-2).
    SyntaxQuestion,
    /// The window of the quit: writes that failed or gave no answer for 10 s (WRITE-42,
    /// WRITE-43).
    QuitWindow,
}

/// The panel that has the keys (ACTIVE-1): the top overlay, else the pane in focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Pane(super::Focus),
    Overlay(Overlay),
}

/// The active panel of `app` (ACTIVE-1, OVERLAY-2).
pub fn active(app: &App) -> Panel {
    app.overlays
        .top()
        .map_or(Panel::Pane(app.focus), Panel::Overlay)
}

/// The open overlays, the one opened last at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlays(Vec<Overlay>);

/// A message of the stack of the overlays.
#[derive(Clone, Debug)]
pub enum Msg {
    /// The parts that keep whether their overlay is open: the stack follows them.
    Follow(Vec<(Overlay, bool)>),
    /// The overlay opens on top of the others; it closes, and the one under it is active again
    /// (OVERLAY-3).
    Open(Overlay),
    Close(Overlay),
}

impl Overlays {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Follow(open) => self.follow(&open),
            Msg::Open(overlay) => self.open(overlay),
            Msg::Close(overlay) => self.close(overlay),
        }
    }

    /// Follow the parts that keep whether their overlay is open: one that closed leaves the
    /// stack, and one that opened goes on top. The other overlays stay as they are.
    fn follow(&mut self, open: &[(Overlay, bool)]) {
        let kept = |overlay: &Overlay| open.iter().all(|(each, on)| each != overlay || *on);
        self.0.retain(kept);
        let new: Vec<Overlay> = open
            .iter()
            .filter(|(each, on)| *on && !self.0.contains(each))
            .map(|(each, _)| *each)
            .collect();
        self.0.extend(new);
    }

    /// Open `overlay` on top of the others.
    fn open(&mut self, overlay: Overlay) {
        self.close(overlay);
        self.0.push(overlay);
    }

    /// Close `overlay`; the one under it is active again (OVERLAY-3).
    fn close(&mut self, overlay: Overlay) {
        self.0.retain(|each| *each != overlay);
    }

    pub fn has(&self, overlay: Overlay) -> bool {
        self.0.contains(&overlay)
    }

    /// The active overlay.
    pub fn top(&self) -> Option<Overlay> {
        self.0.last().copied()
    }

    /// `upper` is open, and over `lower` when that is open too.
    pub fn over(&self, upper: Overlay, lower: Overlay) -> bool {
        let at = |overlay: Overlay| self.0.iter().position(|each| *each == overlay);
        at(upper).is_some_and(|upper| at(lower).is_some_and(|lower| lower < upper))
    }

    /// The overlays from the bottom to the top: the order of the draw.
    pub fn bottom_up(&self) -> impl Iterator<Item = Overlay> + '_ {
        self.0.iter().copied()
    }
}

/// Which overlays are open in `app` now. The state of each is in its part: the stack keeps their
/// order. The key float and the music question open and close the stack with their messages
/// (`rekey::Out`, `music::Out`).
pub(in crate::core) fn open_now(app: &App) -> [(Overlay, bool); 13] {
    [
        (
            Overlay::ChipView,
            app.agent.chip_window_open(side_info::input_slot(app)),
        ),
        (Overlay::WorktreeConfirm, app.docs.library_view().confirm),
        (
            Overlay::FilePrompt,
            app.docs.library_view().prompt.is_some(),
        ),
        (Overlay::BasePick, app.docs.base_open()),
        (Overlay::Float, app.docs.float_open()),
        (Overlay::WatchLimit, app.watch_limit.asking().is_some()),
        (Overlay::Tips, app.tips.open()),
        (Overlay::ExternalQuestion, app.docs.asks_external()),
        (Overlay::Conflict, app.docs.conflicts_view().shows),
        (Overlay::CodexTrust, app.machine.codex.asking()),
        (Overlay::RecipeQuestion, app.machine.codex.asking_recipe()),
        (Overlay::SyntaxQuestion, app.syntaxes.asking()),
        (Overlay::QuitWindow, quit_wait::window(app).is_some()),
    ]
}

/// Which side panels are open in `app` now; the side panels keep their order (SIDE-6).
pub(in crate::core) fn sides_now(app: &App) -> [(side::Side, bool); 4] {
    use crate::core::screen::side::Side;
    [
        (Side::Tree, app.state.tree),
        (Side::Chat, app.agent.chat_shown()),
        (Side::Delta, app.docs.delta_open()),
        (Side::Theme, app.look.open()),
    ]
}

#[cfg(test)]
#[path = "overlays_tests.rs"]
mod tests;
