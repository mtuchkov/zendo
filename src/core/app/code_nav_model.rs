//! The model of code navigation (NAV-6, NAV-7): the request that waits for its place, where the
//! user asked it, and the list of places over the note pane. The root asks the server and opens
//! the places (`code_nav.rs`).
use crate::core::app::{Focus, Mode};
use crate::lsp::client::{Kind, Place};
use std::path::PathBuf;

/// Where the user is and what takes the keys: the agent session, the document on the screen, the
/// mode of the note pane, the float of a new note, the pane in focus, and in write mode the version
/// of the text. A request that waits and the list of places count only while it stays (NAV-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub session: usize,
    pub doc: Option<PathBuf>,
    pub mode: Mode,
    pub float: bool,
    pub focus: Focus,
    /// The version of the text of the editor in write mode: an edit ends the request, whose place
    /// counts in the text before it.
    pub version: Option<u64>,
}

#[path = "code_hover_model.rs"]
pub mod hover;

/// The request that waits, the list of places, and the hover (NAV-11).
#[derive(Debug, Default)]
pub struct Nav {
    waits: Option<(Kind, Spot)>,
    list: Option<List>,
    hover: hover::Hover,
}

/// The places of an answer, in the order of the server, the one that is selected, and where the
/// list shows (NAV-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    pub kind: Kind,
    pub places: Vec<Place>,
    pub selected: usize,
    pub at: Spot,
}

/// A message of navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A request of the kind went, here: it replaces the one that waits (NAV-7).
    Ask(Kind, Spot),
    /// The request that waits ends with no place (NAV-7).
    Cancel,
    /// The answer of the request that waits came, and the user is here: the request waits no more.
    Answer(Spot),
    /// The list of the places shows here, with the first selected (NAV-6).
    Show(Kind, Vec<Place>, Spot),
    /// The selection of the list moves by this many places, within the list.
    Step(isize),
    /// The list closes and gives its place of this index (NAV-6).
    Take(usize),
    /// The list closes with no place.
    Close,
    /// The user is here now: a request that waits elsewhere ends, a list elsewhere closes (NAV-7).
    Follow(Spot),
    /// A message of the hover (NAV-11).
    Hover(hover::Msg),
}

/// What navigation tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Done,
    /// A request waited and is cancelled.
    Cancelled(bool),
    /// The kind of the request whose answer counts: the user is where it was asked.
    Counts(Option<Kind>),
    /// The place that the user chose in the list.
    Chosen(Option<Place>),
    /// What the hover tells.
    Hover(hover::Out),
}

impl Nav {
    pub fn update(&mut self, msg: Msg) -> Out {
        match msg {
            Msg::Ask(kind, at) => self.waits = Some((kind, at)),
            Msg::Cancel => return Out::Cancelled(self.waits.take().is_some()),
            Msg::Answer(here) => return Out::Counts(self.waits.take().filter(|(_, asked)| *asked == here).map(|(kind, _)| kind)),
            Msg::Show(kind, places, at) => self.list = Some(List { kind, places, selected: 0, at }),
            Msg::Step(by) => self.step(by),
            Msg::Take(i) => return Out::Chosen(self.list.take().and_then(|list| list.places.into_iter().nth(i))),
            Msg::Close => self.list = None,
            Msg::Follow(here) => return self.follow(&here),
            Msg::Hover(msg) => return Out::Hover(self.hover.update(msg)),
        }
        Out::Done
    }

    /// The kind of the request that waits.
    pub fn waits(&self) -> Option<Kind> {
        self.waits.as_ref().map(|(kind, _)| *kind)
    }

    pub fn list(&self) -> Option<&List> {
        self.list.as_ref()
    }

    pub fn hover(&self) -> &hover::Hover {
        &self.hover
    }

    fn step(&mut self, by: isize) {
        if let Some(list) = &mut self.list {
            let last = list.places.len().saturating_sub(1);
            list.selected = list.selected.saturating_add_signed(by).min(last);
        }
    }

    /// The list closes where the user is not where it showed; the request that waits ends where the
    /// user is not where it was asked: the parent cancels it at its server.
    fn follow(&mut self, here: &Spot) -> Out {
        if self.list.as_ref().is_some_and(|l| l.at != *here) {
            self.list = None;
        }
        let left = self.waits.as_ref().is_some_and(|(_, asked)| asked != here);
        if left {
            self.waits = None;
        }
        Out::Cancelled(left)
    }
}

#[cfg(test)]
#[path = "code_nav_model_tests.rs"]
mod tests;
