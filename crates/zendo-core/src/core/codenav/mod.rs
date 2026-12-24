//! The code group, the parent of the language servers and of code navigation (COMP-1, COMP-8,
//! COMP-10; docs/zendo/language-servers.md, docs/zendo/panes/code-navigation.md): navigation, its
//! hover, its occurrences and its comments of documentation ask the servers, cancel a request that
//! is not wanted any more, and take the answer of their kind (NAV-7, NAV-11, NAV-28, FILES-120).
//! They send each other out-messages, so they have one parent below the root, which decides these
//! messages; the root gets only what goes out of the group: the commands for the runtime, the
//! words of the flash line, the places to open, the symbols of the Symbols tab, the comments for
//! the document, and the facts of the screen that the group asks for (`Out::Locate`, `Out::Look`,
//! `Out::Hovered`, `Out::Tokens`), which only the root measures (COMP-3).
pub(in crate::core::codenav) mod lsp;
pub(in crate::core::codenav) mod nav;

use crate::core::shared::lsp::Language;
use crate::core::shared::lsp::client::{Answer, Kind};
use crate::core::shared::nav::{Here, Mark, Name, Shown, Spot};
use lsp::{Lsp, Want};
use nav::{Nav, comments, hover, occ};
use std::time::Instant;

pub(in crate::core::codenav) mod msgs;
pub(in crate::core::codenav) mod outs;
pub use msgs::Msg;
pub use outs::{Cmd, Out, Sub};
// What the commands, the news, the subscriptions and the facts of the servers carry (PILLAR-4),
// and the time after which the first indexing of a server is over (NAV-40, NAV-50).
pub use lsp::{Key, Looked, LspCmd, News, Run, SETTLE, State, Wanted};

/// The models of the code group.
#[derive(Debug, Default)]
pub struct CodeNav {
    /// The language servers of the run (ADR 0037).
    lsp: Lsp,
    /// The request of navigation that waits, its hover, its occurrences and its comments (NAV-7).
    nav: Nav,
}

/// What the screen draws of the group (VIEW-1): the hover over the code (NAV-11, NAV-13), and the
/// marks of the occurrences of the name under the cursor in the text of the note pane (NAV-28).
#[derive(Debug, PartialEq, Eq)]
pub struct View<'a> {
    pub hover: Option<&'a Shown>,
    pub marks: &'a [Mark],
}

impl CodeNav {
    /// The servers of the languages `langs` of `[lsp]`, and navigation with no request.
    pub fn new(langs: Vec<Language>) -> Self {
        CodeNav {
            lsp: Lsp::of(langs),
            nav: Nav::default(),
        }
    }

    /// The group takes a message at `at`, the time of the step of the parent (MSG-3), while the
    /// user is `here` (NAV-7).
    pub fn update(&mut self, msg: Msg, at: Instant, here: &Spot) -> Vec<Out> {
        let mut outs = Vec::new();
        let to = &mut Route {
            at,
            here,
            outs: &mut outs,
        };
        match msg {
            Msg::Lsp(msg) => {
                if let Some(indexing) = self.servers(msg, to) {
                    to.outs.push(Out::Asked { indexing });
                }
            }
            Msg::News(news) => {
                let asked = self.servers(lsp::Msg::News(news, at), to);
                debug_assert!(asked.is_none(), "news of the servers sends no request");
            }
            Msg::Nav(msg) => self.nav_msg(msg, to),
            Msg::Ask { send, kind, name } => self.ask(send, nav::Msg::Ask(kind, name), to),
            Msg::Hover {
                send,
                name,
                here: shown_at,
            } => self.hover(send, (name, shown_at, false), to),
            Msg::Call { call, kind } => self.call(call, kind, to),
        }
        outs
    }

    /// A message of the servers, and the answer of a request that went: the name of its server
    /// while it is in its first indexing. The answer of a request goes to the part of navigation
    /// that waits for its kind (TICKET-2).
    fn servers(&mut self, msg: lsp::Msg, to: &mut Route) -> Option<Option<String>> {
        let mut asked = None;
        for out in self.lsp.update(msg) {
            match out {
                lsp::Out::Do(ask) => to.outs.push(Out::Ask(Cmd::Lsp(ask))),
                lsp::Out::Say(text) => to.outs.push(Out::Flash(text)),
                lsp::Out::Asked { indexing } => asked = Some(indexing),
                lsp::Out::Answered(want, answer) => self.answered(want, answer, to),
            }
        }
        asked
    }

    /// The request of the kind `want` that waits is not wanted any more (NAV-7).
    fn cancel(&mut self, want: Want, to: &mut Route) {
        let asked = self.servers(lsp::Msg::Cancel(want), to);
        debug_assert!(asked.is_none(), "a cancel sends no request");
    }

    /// The answer of the latest request of the kind `want`: navigation takes a place where the user
    /// asked it (NAV-7), the occurrences their list (NAV-28); the root lays the hover, gives the
    /// comments the text that it holds, and shows the symbols (NAV-15, FILES-119, NAV-29).
    fn answered(&mut self, want: Want, answer: Answer, to: &mut Route) {
        match want {
            Want::Places => {
                if let nav::Out::Counts(Some((kind, name))) =
                    self.nav.update(nav::Msg::Answer, to.here)
                {
                    to.outs.push(Out::Places { kind, name, answer });
                }
            }
            Want::Hover => to.outs.push(Out::Hovered(match answer {
                Answer::Hover(text) => text,
                _ => None,
            })),
            Want::Occurrences => {
                let list = match answer {
                    Answer::Occurrences(list) => list,
                    _ => Vec::new(),
                };
                self.nav_msg(nav::Msg::Occ(occ::Msg::Answer(list)), to);
            }
            Want::Symbols => to.outs.push(Out::Symbols(answer)),
            Want::Tokens => to.outs.push(Out::Tokens(match answer {
                Answer::Comments(lines) => Some(lines),
                _ => None,
            })),
        }
    }

    /// A message of navigation: a request that waited and is not wanted any more ends at its
    /// server (NAV-7, COMP-7).
    fn nav_msg(&mut self, msg: nav::Msg, to: &mut Route) {
        match self.nav.update(msg, to.here) {
            nav::Out::Done | nav::Out::Cancelled(false) => {}
            // Only the answer of a request gives `Counts` and only the calls of a name give
            // `Call`: the group sends both itself (`answered`, `call`), never through here.
            nav::Out::Counts(_) | nav::Out::Call(_) => {
                debug_assert!(
                    false,
                    "only the group sends the answer and the calls to navigation"
                );
            }
            nav::Out::Cancelled(true) => {
                self.cancel(Want::Places, to);
                to.outs.push(Out::Cancelled);
            }
            nav::Out::Hover(out) => self.hover_out(out, to),
            nav::Out::Occ(out) => self.occ_out(out, to),
            nav::Out::Comments(out) => self.comments_out(out, to),
        }
    }

    /// A request of navigation: when it goes, navigation waits for its answer where the user is
    /// (NAV-7, NAV-24).
    fn ask(&mut self, send: lsp::Msg, wait: nav::Msg, to: &mut Route) {
        if let Some(indexing) = self.servers(send, to) {
            self.nav_msg(wait, to);
            to.outs.push(Out::Asked { indexing });
        }
    }

    /// The callers or the callees of the name of the call where a call opened: the next level of
    /// the calls, from the function of that call; on another name, the root asks about the name
    /// (NAV-33).
    fn call(&mut self, call: nav::Msg, kind: Kind, to: &mut Route) {
        // `Msg::call` builds the one message of navigation that gives `Call` (NAV-33).
        let nav::Out::Call(landed) = self.nav.update(call, to.here) else {
            return debug_assert!(false, "`Msg::Call` carries the calls of a name");
        };
        let Some((name, item)) = landed else {
            return to.outs.push(Out::NoLevel);
        };
        self.nav_msg(nav::Msg::Cancel, to);
        let Some(path) = to.here.doc.clone() else {
            return;
        };
        let other = lsp::Other::Calls {
            item,
            outgoing: kind == Kind::Callees,
        };
        self.ask(
            lsp::Msg::Other {
                path,
                other,
                at: to.at,
            },
            nav::Msg::Ask(kind, name),
            to,
        );
    }

    /// Ask the hover of a name, of the pointer or of the cursor, while the server of the document
    /// reads no code: while it does, nothing shows (NAV-15). When the request goes, the hover waits
    /// for its answer where the user is.
    fn hover(&mut self, send: lsp::Msg, (name, at, pointer): (Name, Here, bool), to: &mut Route) {
        if !to
            .here
            .doc
            .as_deref()
            .is_some_and(|doc| self.lsp.ready(doc))
        {
            return;
        }
        if self.servers(send, to).is_some() {
            self.nav_msg(nav::Msg::Hover(hover::Msg::Asked { name, pointer, at }), to);
        }
    }

    /// What the hover tells: a pause that is over asks the server, a request that is not wanted
    /// any more ends at its server (NAV-11, NAV-14).
    fn hover_out(&mut self, out: hover::Out, to: &mut Route) {
        match out {
            hover::Out::Done => {}
            hover::Out::Locate => to.outs.push(Out::Locate),
            hover::Out::Ask(name, (line, column), at) => {
                let Some(path) = to.here.doc.clone() else {
                    return;
                };
                let send = lsp::Msg::Ask {
                    kind: Kind::Hover,
                    path,
                    line,
                    column,
                    at: to.at,
                };
                self.hover(send, (name, at, true), to);
            }
            hover::Out::Cancelled => self.cancel(Want::Hover, to),
            hover::Out::Closed { cancelled } => {
                if cancelled {
                    self.cancel(Want::Hover, to);
                }
                to.outs.push(Out::HoverClosed);
            }
            hover::Out::Scrolled => to.outs.push(Out::Scrolled),
        }
    }

    /// What the occurrences tell: a rest of the cursor that is over asks the server of the
    /// document, a request that is not wanted any more ends at its server (NAV-28, NAV-31).
    fn occ_out(&mut self, out: occ::Out, to: &mut Route) {
        match out {
            occ::Out::Done => {}
            occ::Out::Look => to.outs.push(Out::Look),
            occ::Out::Ask(on) => {
                let Some(path) = to.here.doc.clone() else {
                    return;
                };
                let send = lsp::Msg::Ask {
                    kind: Kind::Highlights,
                    path,
                    line: on.line,
                    column: on.from,
                    at: to.at,
                };
                drop(self.servers(send, to));
            }
            occ::Out::Cancelled => self.cancel(Want::Occurrences, to),
        }
    }

    /// What the comments ask: the tokens of a text from its server, once it goes; or lines for the
    /// document (FILES-119, FILES-120).
    fn comments_out(&mut self, out: comments::Out, to: &mut Route) {
        match out {
            comments::Out::Done => {}
            comments::Out::Ask(text) => {
                let send = lsp::Msg::Other {
                    path: text.0.clone(),
                    other: lsp::Other::Tokens,
                    at: to.at,
                };
                if self.servers(send, to).is_some() {
                    self.nav_msg(nav::Msg::Comments(comments::Msg::Asked(text)), to);
                }
            }
            comments::Out::Clear(path) => to.outs.push(Out::Comments {
                path,
                version: None,
                lines: Vec::new(),
            }),
            comments::Out::Give((path, version), lines) => {
                to.outs.push(Out::Comments {
                    path,
                    version: Some(version),
                    lines,
                });
            }
        }
    }
}

/// Where the outs of one message go, with the time of its step and where the user is.
struct Route<'a> {
    at: Instant,
    here: &'a Spot,
    outs: &'a mut Vec<Out>,
}

pub(in crate::core::codenav) mod queries;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
