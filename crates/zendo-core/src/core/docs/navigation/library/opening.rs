//! The open of a document (DOC-9, DOC-12): one command reads, parses and wraps it, and the
//! current document stays until its answer comes.
use super::msg::Cmd;
use super::{Library, Out};
use crate::core::shared::note::Note;
use crate::core::shared::{Visible, Wrap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// An open whose answer has not come.
#[derive(Debug)]
pub(in crate::core) struct Opening {
    ticket: u64,
    path: PathBuf,
    /// Write mode starts when the document shows: a new file of the tree (FILES-19).
    write: bool,
    /// When the open started: after a while its name shimmers (DOC-13).
    since: Instant,
    /// The wrap of the read view now, and the wrap that each command of the open asked for
    /// (DOC-14).
    wrap: Option<Wrap>,
    asks: Vec<(u64, Wrap)>,
    /// Since when the read view has a wrap that no command asked for.
    changed: Option<Instant>,
}

/// A new width asks for a new wrap once it stays this long: a drag of the edge of the terminal
/// asks once (DOC-14, BUDGET-1).
const REWRAP_AFTER: Duration = Duration::from_millis(150);

impl Library {
    /// The open of `path`: one command reads, parses and wraps it, and the current document
    /// stays until its answer (DOC-9, DOC-12). The current document again drops the open that
    /// waits; the file that opens asks for nothing more (BUDGET-1). The place of an earlier open
    /// goes to no other document.
    pub(super) fn open(&mut self, path: PathBuf, at: Instant) -> Option<Out> {
        self.as_is = self.as_is.take().filter(|p| *p == path);
        // A current document that could not be read is read again (S71-24).
        if self.current.as_ref() == Some(&path) && self.refused().is_none() {
            self.drop_open();
            return None;
        }
        if self.opening() == Some(&path) {
            return None;
        }
        self.opens += 1;
        self.place = None;
        self.opening = Some(Opening {
            ticket: self.opens,
            path: path.clone(),
            write: false,
            since: at,
            wrap: None,
            asks: Vec::new(),
            changed: None,
        });
        Some(Out::Open {
            ticket: self.opens,
            text: self.body_of(&path).map(str::to_string),
            path,
        })
    }

    /// The answer of the open `ticket`: `path` is the current document, with the note `read` of
    /// its file in the library when it had none. An answer that is not of the open of now changes
    /// nothing.

    #[cfg(test)]
    pub(super) fn opened(&mut self, ticket: u64, path: PathBuf, read: Option<Note>) -> Option<Out> {
        self.opened_then(ticket, path, read, true)
    }

    /// As `opened`; `reload` tells whether a file that the library did not know asks for a load. A
    /// file that the open could not read does not: the load would read it again and wait for its
    /// lock a second time (#217). The file is in `extra`, and the loads read it again through the look of
    /// the disk (`came`), when the file is there and the library has no note of it.
    fn opened_then(
        &mut self,
        ticket: u64,
        path: PathBuf,
        read: Option<Note>,
        reload: bool,
    ) -> Option<Out> {
        let o = self.opening.as_mut().filter(|o| o.path == path)?;
        if !o.takes(ticket) {
            // The ask of a dropped answer is no ask any more: a way back to its wrap asks again.
            o.asks.retain(|(t, _)| *t != ticket);
            return None;
        }
        self.opening = None;
        // A file that the library does not know, also one that is not there: the loads look at
        // it from now on (FILES-40, FILES-44), and a load asked before has no answer that counts
        // (TICKET-1): its answer does not have the file.
        let unknown = self.body_of(&path).is_none();
        if unknown && !self.extra.contains(&path) {
            self.extra.push(path.clone());
        }
        if let Some(note) = read.filter(|_| unknown) {
            self.keep_note(note);
        }
        (self.current, self.refused) = (Some(path), None);
        (unknown && reload).then(|| self.reload())
    }

    /// The answer of the open `ticket` of `path`: when it is of the open of now, its document shows,
    /// after the load that a file that the library did not know asks for (DOC-9, TICKET-1).
    pub(super) fn answer_of_open(
        &mut self,
        ticket: u64,
        path: PathBuf,
        read: Option<Note>,
        answer: super::Answer,
    ) -> Vec<Out> {
        let Some(write) = self
            .opening
            .as_ref()
            .filter(|o| o.path == path)
            .map(|o| o.write)
        else {
            return Vec::new();
        };
        let reload = !matches!(answer, super::Answer::Refused(_));
        let load = self.opened_then(ticket, path.clone(), read, reload);
        let shown = self.opening.is_none() && self.current.as_ref() == Some(&path);
        if !shown {
            return load.into_iter().collect();
        }
        let then = match answer {
            super::Answer::Read => None,
            super::Answer::Refused(why) => Some(Out::Unreadable { path, why }),
            super::Answer::Large { budget, height } => {
                // The actions that need the whole text say why they do not run; no requirement
                // states these words.
                self.refused = Some((path.clone(), too_large(budget)));
                Some(Out::Large {
                    path,
                    budget,
                    height,
                })
            }
        };
        load.into_iter()
            .chain([Out::Shown { write }])
            .chain(then)
            .collect()
    }

    /// Why the document that shows could not be read: it is no new note (S71-21). A load that
    /// brings a text of the file ends it (S71-24).
    pub fn refused(&self) -> Option<&str> {
        let shows =
            |path: &PathBuf| self.current.as_ref() == Some(path) && self.body_of(path).is_none();
        self.refused
            .as_ref()
            .filter(|(path, _)| shows(path))
            .map(|(_, why)| why.as_str())
    }

    /// The document that opens, while its answer has not come.
    pub fn opening(&self) -> Option<&PathBuf> {
        self.opening.as_ref().map(|o| &o.path)
    }

    /// The document that opens, and when its open started (DOC-13).
    pub fn loading(&self) -> Option<(&PathBuf, Instant)> {
        self.opening.as_ref().map(|o| (&o.path, o.since))
    }

    /// The command of the open `ticket` of `path` with `text` asks for `wrap`, with the part of
    /// the screen `visible` (DOC-9, DOC-14).
    pub(super) fn ask_open(
        &mut self,
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
        (wrap, visible): (Wrap, Visible),
    ) -> Out {
        if let Some(o) = &mut self.opening {
            o.wrap.get_or_insert(wrap);
            o.asks.push((ticket, wrap));
        }
        Out::Do(Cmd::OpenDocument {
            ticket,
            path,
            text,
            wrap,
            visible,
        })
    }

    /// The read view has the wrap `wrap` at `now`: a wrap that no command asked for asks for the
    /// open again with a new ticket once it stays for a while; the answer of an ask with the wrap
    /// of now is the one that counts (DOC-14).
    pub(super) fn wrap_open(&mut self, wrap: Wrap, now: Instant) -> Option<Out> {
        let o = self.opening.as_mut().filter(|o| o.wrap.is_some())?;
        if o.wrap != Some(wrap) {
            o.wrap = Some(wrap);
            o.changed = (!o.asks.iter().any(|(_, w)| *w == wrap)).then_some(now);
        }
        o.changed
            .filter(|at| now.saturating_duration_since(*at) >= REWRAP_AFTER)?;
        o.changed = None;
        self.opens += 1;
        o.ticket = self.opens;
        let path = o.path.clone();
        Some(Out::Open {
            ticket: self.opens,
            text: self.body_of(&path).map(str::to_string),
            path,
        })
    }

    /// When a wrap that no command asked for has stayed long enough to ask.
    pub fn rewrap_at(&self) -> Option<Instant> {
        self.opening
            .as_ref()
            .and_then(|o| o.changed)
            .map(|at| at + REWRAP_AFTER)
    }

    /// Write mode starts on the document that opens, when it shows.
    pub(super) fn write_when_open(&mut self) {
        if let Some(o) = &mut self.opening {
            o.write = true;
        }
    }

    /// Write mode starts on the document that opens: true once its answer comes. The unit tests
    /// read it.
    #[cfg(test)]
    pub(in crate::core) fn writes_when_open(&self) -> bool {
        self.opening.as_ref().is_some_and(|o| o.write)
    }

    /// The user chose the document that shows another way: the open that waits is dropped
    /// (DOC-12), and its place goes to no document. A caller sets its own place after the open.
    pub(super) fn drop_open(&mut self) {
        self.opening = None;
        self.place = None;
    }

    /// The file that opens has the new name that `follow` gives it: the open goes on under that
    /// name with a new ticket, from when it started, at its place, with the note of a spec task,
    /// and starts write mode as it would have (B4B-262, B4B-283, B4B-312). None when no open moved.
    pub(super) fn open_moved(&mut self, follow: impl Fn(&Path) -> Option<PathBuf>) -> Option<Out> {
        let o = self.opening.as_ref()?;
        let (to, since, write) = (follow(&o.path)?, o.since, o.write);
        let place = self.place.take();
        // The note of a spec task that opens shows as it is under its new name (SPEC-11, B4B-312).
        if let Some(to) = self.as_is.as_deref().and_then(&follow) {
            self.as_is = Some(to);
        }
        self.drop_open();
        let effect = self.open(to, since);
        if let Some(o) = &mut self.opening {
            o.write = write;
        }
        self.place = place;
        effect
    }
}

/// Why the actions that need the whole text do not run on a document longer than `budget`: it
/// shows from the windows of a large document.
fn too_large(budget: u64) -> String {
    let size = if budget >= 1 << 20 {
        format!("{} MB", budget >> 20)
    } else {
        format!("{} KB", budget >> 10)
    };
    format!("the file is larger than {size}: zendo shows it from the disk")
}

impl Opening {
    /// The answer `ticket` counts: its ask has the wrap of now, or it is the last ask, of a wrap
    /// that no ask recorded.
    fn takes(&self, ticket: u64) -> bool {
        match self.asks.iter().find(|(t, _)| *t == ticket) {
            Some((_, wrap)) => self.changed.is_none() && self.wrap.is_none_or(|now| now == *wrap),
            None => ticket == self.ticket,
        }
    }
}

impl Library {
    /// The note `d` places after the open one shows, within the notes; with no notes none.
    pub(super) fn step_note(&mut self, d: isize) -> Option<Out> {
        let last = self.notes().len().checked_sub(1)?;
        let i = self.note_index().unwrap_or(0) as isize + d;
        self.show_note(i.clamp(0, last as isize) as usize);
        Some(Out::Stepped)
    }

    /// A move by hand drops the place of the open of the document that shows; the place of an open
    /// of another document stays for that document (A6W-140).
    pub(super) fn by_hand(&mut self) {
        let other = self
            .opening()
            .is_some_and(|p| Some(p) != self.current.as_ref());
        if !other {
            self.place = None;
        }
    }
}

impl Library {
    /// The document `path` could not be read, for the reason `why`: the reason stays while it
    /// shows (S71-21).
    pub(super) fn refused_open(&mut self, path: PathBuf, why: String) {
        let shows = self.current.as_ref() == Some(&path);
        self.refused = shows.then_some((path, why));
    }
}
