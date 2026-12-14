//! `m` and `u` held in read mode show the version of `main` and of the main checkout on disk
//! (docs/zendo/files/files-worktree-note.md, FILES-45 to FILES-48): the held key as a model with
//! its messages. A terminal tells no release of a key, so the key counts as up when its
//! auto-repeat stops (FILES-46).
use super::{Latest, Note, Ticket};
use std::time::{Duration, Instant};

/// A held key is up when no auto-repeat came for this long: before the first repeat, and after it
/// (FILES-46).
const FIRST_REPEAT: Duration = Duration::from_millis(700);
const NEXT_REPEAT: Duration = Duration::from_millis(250);

/// The version that a held key shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Other {
    /// The last commit of `main` (FILES-45).
    Main,
    /// The main checkout on disk (FILES-47).
    Disk,
}

impl Other {
    /// The name of the version in the head of the note and in the message when it does not exist.
    pub fn name(self) -> &'static str {
        match self {
            Other::Main => "main",
            Other::Disk => "disk",
        }
    }
}

/// `m` or `u` held in read mode: the version it shows, and when its last auto-repeat came.
pub struct Peek {
    on: Option<Other>,
    last: Option<Instant>,
    repeated: bool,
    /// The other version, when the runtime read it; none while it comes, and when there is none.
    note: Latest<Option<Note>>,
}

impl Default for Peek {
    fn default() -> Self {
        Peek {
            on: None,
            last: None,
            repeated: false,
            note: Latest::new(None),
        }
    }
}

/// A message of the held key.
#[derive(Clone, Debug)]
pub enum Msg {
    /// The key of `other` came at `at`: the other version shows, or the key repeats. `doc`: a
    /// document of the repository is open, so the runtime can read its other version.
    Hold {
        other: Other,
        at: Instant,
        doc: bool,
    },
    /// The other version came for `ticket`; none: there is none.
    Read {
        ticket: Ticket,
        note: Option<Box<Note>>,
    },
    /// The key went up, or another key came: the version of the session again.
    End,
    /// The time is `at`: the held key is up when no auto-repeat of it came for a while (FILES-46).
    Tick(Instant),
    /// A key event while a key may be held: its release (`up`), or a key that is no key of another
    /// version (`held` false), ends the hold (FILES-45).
    Key { up: bool, held: bool },
}

impl Peek {
    /// The ticket of the read of the other version, when the message starts one, and the ticket
    /// of the read that it makes old, which the caller cancels (TICKET-6, TICKET-7).
    pub fn update(&mut self, msg: Msg) -> (Option<Ticket>, Option<Ticket>) {
        match msg {
            Msg::Hold { other, at, doc } => {
                self.last = Some(at);
                if self.on == Some(other) {
                    self.repeated = true;
                    return (None, None);
                }
                *self.note.edit() = None;
                (self.on, self.repeated) = (Some(other), false);
                if !doc {
                    return (None, self.note.cancel());
                }
                let (ticket, replaced) = self.note.start();
                (Some(ticket), replaced)
            }
            Msg::Read { ticket, note } => {
                self.note.resolve(ticket, note.map(|note| *note));
                (None, None)
            }
            Msg::Tick(at) if self.is_up(at) => self.update(Msg::End),
            Msg::Key { up, held } if self.on.is_some() && (up || !held) => self.update(Msg::End),
            Msg::Tick(_) | Msg::Key { .. } => (None, None),
            Msg::End => {
                self.on = None;
                *self.note.edit() = None;
                (None, self.note.cancel())
            }
        }
    }

    /// The version that the held key shows.
    pub fn on(&self) -> Option<Other> {
        self.on
    }

    /// The other version, when the runtime read it.
    pub fn note(&self) -> Option<&Note> {
        self.note.value().as_ref()
    }

    /// How long the key stays down with no auto-repeat.
    fn wait(&self) -> Duration {
        if self.repeated {
            NEXT_REPEAT
        } else {
            FIRST_REPEAT
        }
    }

    /// The time at which the held key counts as up, when no auto-repeat comes before. A key
    /// that shows a version came at a time, which `Hold` keeps.
    pub fn ends(&self) -> Option<Instant> {
        self.on
            .and(self.last)
            .map(|last| last + self.wait() + Duration::from_millis(1))
    }

    /// No auto-repeat of the held key came for a while before `now`: it is up (FILES-46).
    fn is_up(&self, now: Instant) -> bool {
        self.on.is_some()
            && self
                .last
                .is_none_or(|last| now.saturating_duration_since(last) > self.wait())
    }
}

#[cfg(test)]
#[path = "peek_tests.rs"]
mod tests;
