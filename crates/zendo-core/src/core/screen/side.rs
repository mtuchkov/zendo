//! The side panels beside the note as a component (COMP-1, COMP-4; docs/zendo/panes/side-panels.md):
//! the open side panels in the order of their opening. Which panels are open the parts know; this
//! component keeps their order (COMP-9), and its view chooses the ones that show by the class of
//! the screen that the width of the terminal window gives.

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
enum Class {
    Narrow,
    Standard,
    Ultrawide,
}

/// A screen narrower than this is narrow (SIDE-5): the note, the file tree and the chat need 118.
const NARROW_BELOW: u16 = 120;
/// A screen at least this wide is ultrawide (SIDE-5): the note and the three widest side panels
/// need 174.
const ULTRAWIDE_FROM: u16 = 180;

fn class(width: u16) -> Class {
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
        self.0
            .retain(|side| open.iter().any(|(each, on)| each == side && *on));
        let new: Vec<Side> = open
            .iter()
            .filter(|(side, on)| *on && !self.0.contains(side))
            .map(|(side, _)| *side)
            .collect();
        self.0.extend(new);
    }

    /// The open side panels in the order of their opening.
    pub fn order(&self) -> &[Side] {
        &self.0
    }

    /// What the screen draws of the side panels (VIEW-1): the ones that show, from left to right.
    /// The class of the screen chooses them by the order of their opening: on a narrow screen
    /// the one opened last (SIDE-2); on a standard one the one opened last on each side (SIDE-3);
    /// on an ultrawide one all (SIDE-4). With the widths that the user gave them, the one opened
    /// first hides while the note has less than its least width, and the one opened last always
    /// shows (SIDE-10, SIDE-11). The file tree and the chat stand next to the note; the delta and
    /// the theme picker beyond the chat, in the order of their opening (SIDE-1, SIDE-4). A panel
    /// that opened since the last `Follow` comes last, so the result is a function of the model
    /// as it is.
    ///
    /// The parent tells what it holds of the screen: the `width` of the terminal window in
    /// columns, `None` before its first size comes; the least width of the `note` (PANES-11);
    /// and for each side panel, in the order of `Msg::Follow`, whether it is `open` and has
    /// something to show, its `least` width (SIDE-5), and the width that the user `given` it by a
    /// drag or by the keys (PANES-12).
    pub fn view(
        &self,
        width: Option<u16>,
        note: u16,
        open: [(Side, bool); 4],
        least: [(Side, u16); 4],
        given: [(Side, Option<u16>); 4],
    ) -> Vec<Side> {
        let open = |side: Side| of(&open, side);
        let mut order: Vec<Side> = self.0.iter().copied().filter(|side| open(*side)).collect();
        let new: Vec<Side> = ALL
            .into_iter()
            .filter(|side| open(*side) && !order.contains(side))
            .collect();
        order.extend(new);
        // Before the first size of the screen comes, the open side panels are all there.
        let mut shown = by_class(order, width.map_or(Class::Ultrawide, class));
        let need = |side: &Side| of(&given, *side).unwrap_or_else(|| of(&least, *side));
        let by_user = |shown: &[Side]| shown.iter().any(|side| of(&given, *side).is_some());
        let room = |shown: &[Side], width: u16| shown.iter().map(need).sum::<u16>() + note <= width;
        let fits = |shown: &[Side]| width.is_none_or(|width| !by_user(shown) || room(shown, width));
        while shown.len() > 1 && !fits(&shown) {
            shown.remove(0);
        }
        shown.sort_by_key(|side| match side {
            Side::Tree => 0,
            Side::Chat => 1,
            Side::Delta | Side::Theme => 2,
        });
        shown
    }
}

/// The side panels in the order of `Msg::Follow`.
const ALL: [Side; 4] = [Side::Tree, Side::Chat, Side::Delta, Side::Theme];

/// The value of `side` in a list of the parent; a side that the list lacks has the default.
fn of<T: Copy + Default>(list: &[(Side, T); 4], side: Side) -> T {
    list.iter()
        .find(|(each, _)| *each == side)
        .map(|(_, value)| *value)
        .unwrap_or_default()
}

/// Of the open side panels `open`, in the order of their opening, the ones that `class` holds.
fn by_class(open: Vec<Side>, class: Class) -> Vec<Side> {
    match class {
        Class::Narrow => open.last().copied().into_iter().collect(),
        Class::Standard => {
            let last = |left: bool| open.iter().rev().find(|side| side.left() == left).copied();
            open.iter()
                .copied()
                .filter(|side| Some(*side) == last(side.left()))
                .collect()
        }
        Class::Ultrawide => open,
    }
}

#[cfg(test)]
#[path = "side_tests.rs"]
mod tests;
