//! The messages of the code group (COMP-5): a message of one child, which the root builds with the
//! functions below and names no type of a child (COMP-2).
use crate::core::codenav::lsp::{self, Other, Want};
use crate::core::codenav::nav::{self, Landed, comments, hover, occ};
use crate::core::shared::lsp::client::{Kind, Symbol};
use crate::core::shared::nav::{At, Here, Name};
use std::ops::Range;
use std::path::PathBuf;
use std::time::Instant;

/// A message of the code group: the message of one child (COMP-5), or a request to a server with
/// what waits for its answer when it goes, which the group gives to navigation (NAV-7, NAV-12,
/// NAV-33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    Lsp(lsp::Msg),
    /// What the runtime tells about the servers (ADR 0037).
    News(lsp::News),
    Nav(nav::Msg),
    /// Ask a server about a name; when the request goes, navigation waits for its answer, of the
    /// kind, about the name (NAV-7, NAV-24).
    Ask {
        send: lsp::Msg,
        kind: Kind,
        name: String,
    },
    /// Ask the hover of the name under the cursor, while the server of the document reads no code;
    /// when the request goes, the hover waits for its answer where the user is (NAV-12, NAV-15).
    Hover {
        send: lsp::Msg,
        name: Name,
        here: Here,
    },
    /// The user asks the callers or the callees of a name: on the name of the call where a call
    /// opened, the group asks the next level of the calls (NAV-33).
    Call {
        call: nav::Msg,
        kind: Kind,
    },
}

impl From<lsp::News> for Msg {
    fn from(news: lsp::News) -> Self {
        Msg::News(news)
    }
}

impl Msg {
    /// What the servers see of the root at the end of a step at `now` (LSP-17, LSP-19, TRUST-7):
    /// whether servers may run, the repository, the checkout of the active agent session, and the
    /// document of the note pane with the version of its text, and its text where the servers
    /// want it (`CodeNav::wants_text`).
    pub fn servers(
        now: Instant,
        allowed: bool,
        root: PathBuf,
        active: Option<PathBuf>,
        held: Option<(PathBuf, u64, Option<String>)>,
    ) -> Self {
        let held = held.map(|(path, version, text)| lsp::Held {
            path,
            version,
            text,
        });
        Msg::Lsp(lsp::Msg::Follow(lsp::Seen {
            now,
            allowed,
            root,
            active,
            held,
        }))
    }

    /// Ask the server of `path` about the name `name` at the char `column` of the line `line`,
    /// both from 0, at `at` (NAV-1, NAV-2).
    pub fn ask(
        kind: Kind,
        path: PathBuf,
        (line, column): (usize, usize),
        at: Instant,
        name: String,
    ) -> Self {
        Msg::Ask {
            send: lsp::Msg::Ask {
                kind,
                path,
                line,
                column,
                at,
            },
            kind,
            name,
        }
    }

    /// Ask the server of `path` for the symbols of the project for `query`, with the dependencies
    /// where `deps` (NAV-29, NAV-37).
    pub fn symbols(path: PathBuf, query: String, deps: bool, at: Instant) -> Self {
        Msg::Lsp(lsp::Msg::Other {
            path,
            other: Other::Symbols { query, deps },
            at,
        })
    }

    /// The request of the Symbols tab that waits is not wanted any more (TICKET-6).
    pub fn cancel_symbols() -> Self {
        Msg::Lsp(lsp::Msg::Cancel(Want::Symbols))
    }

    /// The request of navigation that waits ends with no place, and its server forgets it (NAV-7).
    pub fn cancel() -> Self {
        Msg::Nav(nav::Msg::Cancel)
    }

    /// Where the user is now: a request that waits elsewhere ends (NAV-7).
    pub fn follow() -> Self {
        Msg::Nav(nav::Msg::Follow)
    }

    /// The document of the note pane shows this version of its text, while no file opens (NAV-33).
    pub fn text(text: Option<(PathBuf, u64)>) -> Self {
        Msg::Nav(nav::Msg::Text(text))
    }

    /// A place opens: the place where a call opened ends (NAV-33).
    pub fn unland() -> Self {
        Msg::Nav(nav::Msg::Landed(None))
    }

    /// The symbol `row` opened at its place: the place of a call keeps its function, so that the
    /// next level of the calls starts there (NAV-33).
    pub fn landed(row: Symbol) -> Self {
        let place = row.place;
        let (path, line, column, name) = (place.path, place.line, place.column, row.name);
        let landed = row.item.map(|item| Landed {
            path,
            line,
            column,
            version: None,
            name,
            item,
        });
        Msg::Nav(nav::Msg::Landed(landed))
    }

    /// The user asks the calls of the kind of the name with the chars `range` of the line `line`
    /// of `path` (NAV-33).
    pub fn call(kind: Kind, path: PathBuf, line: usize, range: (usize, usize)) -> Self {
        Msg::Call {
            call: nav::Msg::Call(path, line, range),
            kind,
        }
    }

    /// The request of the hover of `name` went where the user is `at`, for the cursor or the
    /// pointer: a test sets a hover up with it, with no server (NAV-12).
    #[cfg(test)]
    pub(in crate::core) fn hover_asked(name: Name, pointer: bool, at: Here) -> Self {
        hover_msg(hover::Msg::Asked { name, pointer, at })
    }

    /// The pointer moved, onto the text of the note pane or onto the hover (NAV-11, BUDGET-1).
    pub fn moving(text: bool, over: bool) -> Self {
        hover_msg(hover::Msg::Moving { text, over })
    }

    /// The pointer moved onto the name `on` at a char of its line, or off any name; `over`: onto
    /// the hover; at `now`, where the user is (NAV-11, NAV-14, NAV-16).
    pub fn moved(on: Option<(Name, usize)>, over: bool, now: Instant, at: Here) -> Self {
        hover_msg(hover::Msg::Moved { on, over, now, at })
    }

    /// The pointer moved where the hover does not apply (NAV-14).
    pub fn off(over: bool, now: Instant) -> Self {
        hover_msg(hover::Msg::Off { over, now })
    }

    /// The end of a step: the hover asks where the user is while it has something to follow
    /// (NAV-14, BUDGET-1).
    pub fn hover_step() -> Self {
        hover_msg(hover::Msg::Step)
    }

    /// A key, a click, the wheel over the code or the loss of the focus closes the hover (NAV-14).
    pub fn close_hover() -> Self {
        hover_msg(hover::Msg::Close)
    }

    /// The user is here now: a hover, a request or a pause of another place goes (NAV-14).
    pub fn hover_at(here: Here) -> Self {
        hover_msg(hover::Msg::Follow(here))
    }

    /// The time is `now`: a pause of the pointer that is over asks its hover once (NAV-11).
    pub fn due(now: Instant) -> Self {
        hover_msg(hover::Msg::Due(now))
    }

    /// The rows of the answer of the server for the hover, and their widest row, where the user
    /// is (NAV-15).
    pub fn hovered(laid: Option<hover::Laid>, here: Here) -> Self {
        hover_msg(hover::Msg::Answer(laid, here))
    }

    /// The wheel over the hover, whose text shows `height` rows: `by` rows up or down (NAV-13).
    pub fn scroll(by: isize, height: usize) -> Self {
        hover_msg(hover::Msg::Scroll(by, height))
    }

    /// Ask the hover of `name` at the char `column` of the line `line` of `path`, at `at`, where
    /// the user is `here` (NAV-12).
    pub fn hover(
        path: PathBuf,
        (line, column): (usize, usize),
        at: Instant,
        name: Name,
        here: Here,
    ) -> Self {
        Msg::Hover {
            send: lsp::Msg::Ask {
                kind: Kind::Hover,
                path,
                line,
                column,
                at,
            },
            name,
            here,
        }
    }

    /// The cursor is seen as `seen` at `now`, none where the occurrences do not apply; `ready`: the
    /// server reads no code (NAV-28, NAV-31).
    pub fn seen(seen: Option<occ::Seen>, now: Instant, ready: bool) -> Self {
        Msg::Nav(nav::Msg::Occ(occ::Msg::Seen { seen, now, ready }))
    }

    /// The root looked: the cursor seen as `seen` is on the name `on`, or on none (NAV-28).
    pub fn looked(seen: Option<occ::Seen>, on: Option<At>, now: Instant, ready: bool) -> Self {
        Msg::Nav(nav::Msg::Occ(occ::Msg::Looked {
            seen,
            on,
            now,
            ready,
        }))
    }

    /// What the note pane shows of a code file in read mode, `doc` with the version of its text;
    /// whether its server runs and reads no code; and the version whose comments the document has,
    /// and whether it shows comments (FILES-120).
    pub fn comments(
        doc: Option<(PathBuf, u64)>,
        (served, ready): (bool, bool),
        has: Option<u64>,
        shows: bool,
    ) -> Self {
        let seen = comments::Seen {
            doc,
            served,
            ready,
            has,
            shows,
        };
        Msg::Nav(nav::Msg::Comments(comments::Msg::Follow(seen)))
    }

    /// The lines of the comments that the server gave, none for an error, and the text that the
    /// note pane holds now (FILES-119).
    pub fn tokens(lines: Option<Vec<Range<usize>>>, held: Option<(PathBuf, u64)>) -> Self {
        Msg::Nav(nav::Msg::Comments(comments::Msg::Answer { lines, held }))
    }
}

fn hover_msg(msg: hover::Msg) -> Msg {
    Msg::Nav(nav::Msg::Hover(msg))
}
