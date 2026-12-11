//! The model of code navigation (NAV-7, NAV-33): the request that waits for its place, where the
//! user asked it and about which name, and the place where a call opened. The root asks the server
//! and opens the places (`code_nav.rs`); more places show in the Symbols tab of the find panel
//! (NAV-6, `code_search.rs`).
use crate::core::app::{Focus, Mode};
use crate::lsp::client::{CallItem, Kind};
use std::path::PathBuf;

/// Where the user is and what takes the keys: the agent session, the document on the screen, the
/// mode of the note pane, the float of a new note, the pane in focus, and in write mode the version
/// of the text. A request that waits counts only while it stays (NAV-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub session: usize,
    pub doc: Option<PathBuf>,
    pub mode: Mode,
    pub float: bool,
    /// The find panel is open: a place that comes would open under it (NAV-7).
    pub find: bool,
    pub focus: Focus,
    /// The version of the text of the editor in write mode: an edit ends the request, whose place
    /// counts in the text before it.
    pub version: Option<u64>,
}

#[path = "code_hover_model.rs"]
pub mod hover;
#[path = "code_occurrences_model.rs"]
pub mod occ;
#[path = "code_comments_model.rs"]
pub mod comments;

/// The request that waits, the place where a call opened, the hover (NAV-11) and the occurrences
/// (NAV-28).
#[derive(Debug, Default)]
pub struct Nav {
    waits: Option<Asked>,
    landed: Option<Landed>,
    hover: hover::Hover,
    occ: occ::Occ,
    comments: comments::Comments,
}

/// A request that waits: its kind, where the user asked it, and the name under the cursor then.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Asked {
    kind: Kind,
    at: Spot,
    name: String,
}

/// The place where a call opened: the file, the line and the char of the call, the version of the
/// text once the file shows, and the function of the call with its item for the server.
/// `code.callers` or `code.callees` on the name there, in that text, shows the next level (NAV-33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    pub path: PathBuf,
    pub line: usize,
    pub column: usize,
    pub version: Option<u64>,
    pub name: String,
    pub item: CallItem,
}

impl Landed {
    /// The name with the chars `from..to` of the line `line` of `path` is the name of the call.
    pub fn under(&self, path: &std::path::Path, line: usize, (from, to): (usize, usize)) -> bool {
        self.path == path && self.line == line && (from..to).contains(&self.column)
    }
}

/// A message of navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A request of the kind went, here, about the name: it replaces the one that waits (NAV-7).
    Ask(Kind, Spot, String),
    /// The request that waits ends with no place (NAV-7).
    Cancel,
    /// The answer of the request that waits came, and the user is here: the request waits no more.
    Answer(Spot),
    /// The user is here now: a request that waits elsewhere ends (NAV-7).
    Follow(Spot),
    /// A place opened: where a call opened, the next level of the calls starts there (NAV-33).
    Landed(Option<Landed>),
    /// The document of the note pane shows this version of its text: an edit of the file where a
    /// call opened ends its place (NAV-33).
    Text(Option<(PathBuf, u64)>),
    /// A message of the hover (NAV-11).
    Hover(hover::Msg),
    /// A message of the occurrences (NAV-28).
    Occ(occ::Msg),
    /// A message of the comments of documentation (FILES-112).
    Comments(comments::Msg),
}

/// What navigation tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Done,
    /// A request waited and is cancelled.
    Cancelled(bool),
    /// The kind and the name of the request whose answer counts: the user is where it was asked.
    Counts(Option<(Kind, String)>),
    /// What the hover tells.
    Hover(hover::Out),
    /// What the occurrences tell.
    Occ(occ::Out),
    /// What the comments of documentation ask.
    Comments(comments::Out),
}

impl Nav {
    pub fn update(&mut self, msg: Msg) -> Out {
        match msg {
            Msg::Ask(kind, at, name) => self.waits = Some(Asked { kind, at, name }),
            Msg::Cancel => return Out::Cancelled(self.waits.take().is_some()),
            Msg::Answer(here) => return Out::Counts(self.waits.take().filter(|a| a.at == here).map(|a| (a.kind, a.name))),
            Msg::Follow(here) => return self.follow(&here),
            Msg::Landed(landed) => self.landed = landed,
            Msg::Text(Some((path, version))) => self.text(&path, version),
            Msg::Text(None) => {}
            Msg::Hover(msg) => return Out::Hover(self.hover.update(msg)),
            Msg::Occ(msg) => return Out::Occ(self.occ.update(msg)),
            Msg::Comments(msg) => return Out::Comments(self.comments.update(msg)),
        }
        Out::Done
    }

    /// The kind of the request that waits.
    pub fn waits(&self) -> Option<Kind> {
        self.waits.as_ref().map(|a| a.kind)
    }

    /// The place where a call opened last (NAV-33).
    pub fn landed(&self) -> Option<&Landed> {
        self.landed.as_ref()
    }

    pub fn hover(&self) -> &hover::Hover {
        &self.hover
    }

    pub fn occ(&self) -> &occ::Occ {
        &self.occ
    }

    pub fn comments(&self) -> &comments::Comments {
        &self.comments
    }

    /// The file where a call opened shows the text `version`: the first one counts, another one
    /// ends the place.
    fn text(&mut self, path: &std::path::Path, version: u64) {
        let Some(landed) = self.landed.as_mut().filter(|l| l.path == path) else { return };
        match landed.version {
            None => landed.version = Some(version),
            Some(v) if v != version => self.landed = None,
            Some(_) => {}
        }
    }

    /// The request that waits ends where the user is not where it was asked: the parent cancels it
    /// at its server.
    fn follow(&mut self, here: &Spot) -> Out {
        let left = self.waits.as_ref().is_some_and(|a| a.at != *here);
        if left {
            self.waits = None;
        }
        Out::Cancelled(left)
    }
}

#[cfg(test)]
#[path = "code_nav_model_tests.rs"]
mod tests;
