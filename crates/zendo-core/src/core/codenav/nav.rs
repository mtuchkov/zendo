//! The model of code navigation (NAV-7, NAV-33), a component: the request that waits for its place,
//! where the user asked it and about which name, and the place where a call opened, with its
//! children: the hover (NAV-11), the occurrences (NAV-28) and the comments of documentation
//! (FILES-120). Its parent, the code group (`core::codenav`), asks the server; the root opens the
//! places (`app/code_nav.rs`); more places show in the Symbols tab of the find panel (NAV-6,
//! `app/code_search.rs`).
use crate::core::shared::lsp::client::{CallItem, Kind};
use crate::core::shared::nav::{Mark, Shown, Spot};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub(in crate::core::codenav) mod comments;
pub(in crate::core::codenav) mod hover;
pub(in crate::core::codenav) mod occ;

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

/// What the screen draws of navigation (VIEW-1): the hover over the code (NAV-11, NAV-13), and the
/// marks of the occurrences of the name under the cursor in the text of the note pane (NAV-28).
#[derive(Debug, PartialEq, Eq)]
pub struct View<'a> {
    pub hover: Option<&'a Shown>,
    pub marks: &'a [Mark],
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
    fn under(&self, path: &Path, line: usize, (from, to): (usize, usize)) -> bool {
        self.path == path && self.line == line && (from..to).contains(&self.column)
    }
}

/// A message of navigation. Navigation takes each one with where the user is (`Nav::update`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A request of the kind went, where the user is, about the name: it replaces the one that
    /// waits (NAV-7).
    Ask(Kind, String),
    /// The request that waits ends with no place (NAV-7).
    Cancel,
    /// The answer of the request that waits came: the request waits no more.
    Answer,
    /// Where the user is now: a request that waits elsewhere ends (NAV-7).
    Follow,
    /// A place opened: where a call opened, the next level of the calls starts there (NAV-33).
    Landed(Option<Landed>),
    /// The document of the note pane shows this version of its text: an edit of the file where a
    /// call opened ends its place (NAV-33).
    Text(Option<(PathBuf, u64)>),
    /// The user asks the callers or the callees of the name with the chars `from..to` of the line of
    /// the file: on the name of the call where a call opened, the next level starts there (NAV-33).
    Call(PathBuf, usize, (usize, usize)),
    /// A message of the hover (NAV-11).
    Hover(hover::Msg),
    /// A message of the occurrences (NAV-28).
    Occ(occ::Msg),
    /// A message of the comments of documentation (FILES-120).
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
    /// The name and the item of the function where a call opened, when the user asks the calls of
    /// the name of that call: the next level of the calls starts there (NAV-33).
    Call(Option<(String, CallItem)>),
    /// What the hover tells.
    Hover(hover::Out),
    /// What the occurrences tell.
    Occ(occ::Out),
    /// What the comments of documentation ask.
    Comments(comments::Out),
}

impl Nav {
    /// Navigation takes a message while the user is `here`, which the parent gives beside it.
    pub fn update(&mut self, msg: Msg, here: &Spot) -> Out {
        match msg {
            Msg::Ask(kind, name) => {
                self.waits = Some(Asked {
                    kind,
                    at: here.clone(),
                    name,
                })
            }
            Msg::Cancel => return Out::Cancelled(self.waits.take().is_some()),
            Msg::Answer => {
                return Out::Counts(
                    self.waits
                        .take()
                        .filter(|a| a.at == *here)
                        .map(|a| (a.kind, a.name)),
                );
            }
            Msg::Follow => return self.follow(here),
            Msg::Landed(landed) => self.landed = landed,
            Msg::Text(Some((path, version))) => self.text(&path, version),
            Msg::Text(None) => {}
            Msg::Call(path, line, range) => {
                let landed = self.landed.as_ref().filter(|l| l.under(&path, line, range));
                return Out::Call(landed.map(|l| (l.name.clone(), l.item.clone())));
            }
            Msg::Hover(msg) => return Out::Hover(self.hover.update(msg)),
            Msg::Occ(msg) => return Out::Occ(self.occ.update(msg)),
            Msg::Comments(msg) => return Out::Comments(self.comments.update(msg)),
        }
        Out::Done
    }

    /// What the screen draws, where the note pane shows the text `text`, its document and the
    /// version of its text: the marks of the occurrences show only in the text that they came for
    /// (NAV-31).
    pub fn view(&self, text: Option<(&Path, u64)>) -> View<'_> {
        View {
            hover: self.hover.view().shown,
            marks: self.occ.view(text).marks,
        }
    }

    /// The kind of the request that waits.
    pub fn waits(&self) -> Option<Kind> {
        self.waits.as_ref().map(|a| a.kind)
    }

    /// The time at which the pause of the pointer on a name is over (NAV-11).
    pub fn hover_due_at(&self) -> Option<Instant> {
        self.hover.due_at()
    }

    /// The time at which the rest of the cursor on a name is over (NAV-28).
    pub fn occ_due_at(&self) -> Option<Instant> {
        self.occ.due_at()
    }

    /// The file where a call opened shows the text `version`: the first one counts, another one
    /// ends the place.
    fn text(&mut self, path: &Path, version: u64) {
        let Some(landed) = self.landed.as_mut().filter(|l| l.path == path) else {
            return;
        };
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
#[path = "nav_tests.rs"]
mod tests;
