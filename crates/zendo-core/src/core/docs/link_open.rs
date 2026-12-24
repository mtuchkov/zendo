//! The search of a link of the note or of the transcript as a component (COMP-1, COMP-4;
//! docs/zendo/panes/links.md, ADR 0031): the parser gives the candidates at the cursor; in a code
//! file the runtime first tells the comments of the line from its highlight, where alone a note
//! link counts (LINK-5); the runtime tells the first candidate whose target exists, and the
//! component tells its parent what opens: a file in a tab of the note pane, or a web address,
//! which it asks the runtime to give to the program of the system. The root wraps its messages
//! and commands (COMP-5, COMP-6), and gives beside each message where the user is now.
use crate::core::shared::{Latest, Ticket};
use crate::text::link_ref::{Found, Target, links_at};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// What goes on where no target of a link is found: `enter` does what it did before (LINK-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLink {
    Nothing,
    /// `enter` in read mode starts write mode.
    Write,
    /// `enter` in the transcript goes back to the input.
    Input,
    /// A ctrl-click in a code file: the server of its language finds the definition of the name
    /// at this line and char, from 0 (NAV-1, NAV-5).
    Code {
        line: usize,
        column: usize,
    },
}

/// The candidates of the links at a cursor, and where their targets are (LINK-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkAsk {
    /// The candidates of each text of the cursor, in the order of the texts.
    pub found: Vec<Vec<Found>>,
    /// The folders of a relative path, in order.
    pub dirs: Vec<PathBuf>,
    pub notes: PathBuf,
    /// The document of the text.
    pub doc: Option<PathBuf>,
}

/// The line of the texts of an ask in a code file, as the runtime keeps the highlight of its run:
/// the language of the run and whether every language is on, the line in the run, from 0, and the
/// hash of each chunk of the run up to the one of the line (LINK-5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeLine {
    pub lang: String,
    pub every: bool,
    pub line: usize,
    pub hashes: Vec<u64>,
}

/// What a link opens, as the runtime found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    /// A file, with the line of the link.
    File(PathBuf, Option<u32>),
    Url(String),
    /// The target of a markdown or a note link that does not exist (LINK-11).
    Missing(String),
}

/// Where the user is: the agent session and the document on the screen.
pub type Here = (usize, Option<PathBuf>);

/// The search of a link that waits for its answer: only the answer of the latest search counts,
/// and only while the user is where the search was asked (LINK-8, TICKET-1).
#[derive(Debug, Default)]
pub struct LinkOpen {
    latest: Latest<Option<Wait>>,
}

/// A search that waits: where the user asked it, and, while it waits for the comments of the line
/// of a code file, its candidates and what the key does where no link is (LINK-5).
#[derive(Clone, Debug, PartialEq)]
struct Wait {
    here: Here,
    held: Option<(NoLink, Box<LinkAsk>)>,
}

/// A message of the search of a link.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Ask for the target of the link at the char of each text: `doc` is the document of the
    /// texts, `checkout` the checkout of the active agent session, and `notes` the folder of the
    /// notes (LINK-1, LINK-7, LINK-8).
    Ask {
        texts: Vec<(String, usize)>,
        doc: Option<PathBuf>,
        checkout: PathBuf,
        notes: PathBuf,
        or: NoLink,
        /// The highlight of the line of the texts in a code file, where the parent has it.
        code: Option<CodeLine>,
    },
    /// An answer of the runtime.
    News(News),
}

/// An answer of the runtime to a command of the search of a link (COMP-6).
#[derive(Clone, Debug)]
pub enum News {
    /// What the link opens; none where no target of it is there. `ticket` and `or` come back
    /// from the command (LINK-3, TICKET-1).
    Found {
        ticket: Ticket,
        or: NoLink,
        opening: Option<Opening>,
    },
    /// The chars of the comments of the line of a search, from 0, end exclusive: none while the
    /// highlight has no kinds of the line (LINK-5).
    Comments {
        ticket: Ticket,
        spans: Vec<Range<usize>>,
    },
    /// The program of the system took `target`, or failed (LINK-4, LINK-12).
    Opened {
        target: String,
        failure: Option<String>,
    },
}

/// A command of the search of a link for the runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Find the first candidate of a link whose target is there: a file, a note, a heading, a
    /// web address (LINK-3, LINK-7). `ticket` and `or` go back with the answer.
    Find {
        ticket: Ticket,
        or: NoLink,
        ask: Box<LinkAsk>,
    },
    /// Tell the comments of the line of a code file, from the highlight that the runtime has
    /// (LINK-5). `ticket` goes back with the answer.
    Comments { ticket: Ticket, code: CodeLine },
    /// Give a web address to the program of the system that opens it (LINK-4).
    Open(String),
}

/// What the search of a link tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A new search replaces the search with this ticket, whose task is cancelled (TICKET-6).
    Cancel(Ticket),
    /// A search of a link goes: the link is the latest wish of the user (A5R-11).
    Asked,
    /// A command for the runtime (COMP-6).
    Do(Cmd),
    /// Open the file at the line of the link (LINK-2).
    File(PathBuf, Option<u32>),
    /// Say this in the flash line (LINK-11, LINK-12).
    Flash(String),
    /// No target of the link is there: the key does what it did before (LINK-8).
    NoLink(NoLink),
}

impl LinkOpen {
    /// The search takes a message while the user is `here`, which the root gives beside it.
    pub fn update(&mut self, msg: Msg, here: Here) -> Vec<Out> {
        match msg {
            Msg::Ask {
                texts,
                doc,
                checkout,
                notes,
                or,
                code,
            } => {
                let markdown = doc
                    .as_deref()
                    .is_none_or(|d| d.extension().is_some_and(|e| e == "md"));
                let parent = doc.as_deref().and_then(Path::parent).map(Path::to_path_buf);
                let dirs = parent.into_iter().chain([checkout]).collect();
                let found = candidates(&texts);
                let ask = Box::new(LinkAsk {
                    found,
                    dirs,
                    notes,
                    doc,
                });
                // In a code file a note link counts only in a comment, which the highlight of its
                // line tells; without it, in no place (LINK-5).
                match code.filter(|_| !markdown && ask.has_note()) {
                    Some(code) => {
                        let wait = Wait {
                            here,
                            held: Some((or, ask)),
                        };
                        self.start(wait, true, |ticket| Cmd::Comments { ticket, code })
                    }
                    None if markdown => self.find(here, or, ask, true),
                    None => self.find(here, or, ask.notes_in(&[]), true),
                }
            }
            Msg::News(News::Found {
                ticket,
                or,
                opening,
            }) => {
                let asked = self.latest.value().as_ref().map(|wait| wait.here.clone());
                let counts = self.latest.resolve(ticket, None) && asked == Some(here);
                counts.then(|| opened(opening, or)).into_iter().collect()
            }
            Msg::News(News::Comments { ticket, spans }) => self.commented(ticket, &spans, here),
            Msg::News(News::Opened { target, failure }) => failure
                .map(|error| Out::Flash(format!("could not open {target}: {error}")))
                .into_iter()
                .collect(),
        }
    }

    /// The comments of the line came: the search goes on with the note links in them, while it
    /// waits for them and the user is where it was asked (LINK-5, TICKET-1).
    fn commented(&mut self, ticket: Ticket, spans: &[Range<usize>], here: Here) -> Vec<Out> {
        if self.latest.waiting() != Some(ticket) {
            return Vec::new();
        }
        let wait = self.latest.edit().take();
        self.latest.resolve(ticket, None);
        match wait {
            Some(Wait {
                here: asked,
                held: Some((or, ask)),
            }) if asked == here => self.find(here, or, ask.notes_in(spans), false),
            _ => Vec::new(),
        }
    }

    /// Ask for the target of the candidates of `ask`. With none, nothing is asked on the ask of
    /// the parent, and after the comments the key does what it did before (LINK-8).
    fn find(&mut self, here: Here, or: NoLink, ask: Box<LinkAsk>, asked: bool) -> Vec<Out> {
        match ask.found.is_empty() {
            true if asked => Vec::new(),
            true => vec![Out::NoLink(or)],
            false => self.start(Wait { here, held: None }, asked, |ticket| Cmd::Find {
                ticket,
                or,
                ask,
            }),
        }
    }

    /// A new request of the search, here: the one that waits is cancelled. `asked`: a search of
    /// a link starts, which the parent hears.
    fn start(&mut self, wait: Wait, asked: bool, cmd: impl FnOnce(Ticket) -> Cmd) -> Vec<Out> {
        let (ticket, replaced) = self.latest.start();
        *self.latest.edit() = Some(wait);
        let asked = asked.then_some(Out::Asked);
        let cancel = replaced.map(Out::Cancel);
        cancel
            .into_iter()
            .chain(asked)
            .chain([Out::Do(cmd(ticket))])
            .collect()
    }
}

impl LinkAsk {
    /// Whether a candidate is a note link.
    fn has_note(&self) -> bool {
        self.found
            .iter()
            .flatten()
            .any(|f| matches!(f.target, Target::Note(_)))
    }

    /// The ask with no note link but those in one of the comments `spans`, and with no text that
    /// has no candidate left (LINK-5).
    fn notes_in(mut self: Box<Self>, spans: &[Range<usize>]) -> Box<Self> {
        let inside = |f: &Found| spans.iter().any(|s| s.start <= f.start && f.end <= s.end);
        let counts = |f: &Found| !matches!(f.target, Target::Note(_)) || inside(f);
        self.found.iter_mut().for_each(|found| found.retain(counts));
        self.found.retain(|found| !found.is_empty());
        self
    }
}

/// The candidates of the link at the char of each text that has one, in the order of the texts.
fn candidates(texts: &[(String, usize)]) -> Vec<Vec<Found>> {
    let at = |(text, col): &(String, usize)| links_at(text, *col);
    texts
        .iter()
        .map(at)
        .filter(|found| !found.is_empty())
        .collect()
}

/// What the parent does with the target that the runtime found.
fn opened(opening: Option<Opening>, or: NoLink) -> Out {
    match opening {
        Some(Opening::File(path, line)) => Out::File(path, line),
        Some(Opening::Url(url)) => Out::Do(Cmd::Open(url)),
        Some(Opening::Missing(target)) => Out::Flash(format!("{target} is not found")),
        None => Out::NoLink(or),
    }
}

#[cfg(test)]
#[path = "link_open_tests.rs"]
mod tests;
