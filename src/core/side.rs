//! The side panels beside the note as a component (COMP-1, COMP-4; docs/zendo/panes/side-panels.md):
//! the open side panels in the order of their opening, and the class of the screen that the width
//! of the terminal window gives. Which panels are open the parts know; this component keeps their
//! order (COMP-9).

/// A side panel: the file tree on the left of the note; the chat, the delta and the theme picker
/// on its right (SIDE-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Tree,
    Chat,
    Delta,
    Theme,
}

impl Side {
    pub fn left(self) -> bool {
        self == Side::Tree
    }
}

/// The class of the screen, from the width of the terminal window in columns (SIDE-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Narrow,
    Standard,
    Ultrawide,
}

/// A screen narrower than this is narrow (SIDE-5): the note, the file tree and the chat need 118.
pub const NARROW_BELOW: u16 = 120;
/// A screen at least this wide is ultrawide (SIDE-5): the note and the three widest side panels
/// need 174.
pub const ULTRAWIDE_FROM: u16 = 180;

pub fn class(width: u16) -> Class {
    match width {
        w if w < NARROW_BELOW => Class::Narrow,
        w if w >= ULTRAWIDE_FROM => Class::Ultrawide,
        _ => Class::Standard,
    }
}

/// The open side panels, the one opened last at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SidePanels(Vec<Side>);

/// A message of the side panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Which side panels are open now: one that closed leaves the order, one that opened comes
    /// last (SIDE-6).
    Follow([(Side, bool); 4]),
}

impl SidePanels {
    pub fn update(&mut self, msg: Msg) {
        let Msg::Follow(open) = msg;
        self.0.retain(|side| open.iter().any(|(each, on)| each == side && *on));
        let new: Vec<Side> = open.iter().filter(|(side, on)| *on && !self.0.contains(side)).map(|(side, _)| *side).collect();
        self.0.extend(new);
    }

    /// The open side panels in the order of their opening.
    pub fn order(&self) -> &[Side] {
        &self.0
    }

    /// The side panels that the class of the screen shows, in the order of their opening: on a
    /// narrow screen the one opened last (SIDE-2); on a standard one the one opened last on each
    /// side (SIDE-3); on an ultrawide one all (SIDE-4). `open` tells which panels are open and
    /// have something to show; one that opened since the last `Follow` comes last, so the result
    /// is a function of the model as it is.
    pub fn shown(&self, class: Class, open: impl Fn(Side) -> bool) -> Vec<Side> {
        let mut order: Vec<Side> = self.0.iter().copied().filter(|side| open(*side)).collect();
        let new: Vec<Side> = [Side::Tree, Side::Chat, Side::Delta, Side::Theme].into_iter().filter(|side| open(*side) && !order.contains(side)).collect();
        order.extend(new);
        let open = order;
        match class {
            Class::Narrow => open.last().copied().into_iter().collect(),
            Class::Standard => {
                let last = |left: bool| open.iter().rev().find(|side| side.left() == left).copied();
                open.iter().copied().filter(|side| Some(*side) == last(side.left())).collect()
            }
            Class::Ultrawide => open,
        }
    }
}

#[cfg(test)]
#[path = "side_tests.rs"]
mod tests;
