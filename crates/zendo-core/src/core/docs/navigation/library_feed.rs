//! What the navigation group gives the library of documents and takes from it (COMP-7): its
//! messages, the news of the runtime with the writes that wait, and what it tells, which goes to
//! the docs group: a look gives the backups, a large document that shows opens in its view, the
//! newest load goes into the editors, the blocks of an open go to the editor, and a move is
//! followed by the editors and the writes (COMP-3).
use super::{Cmd, Navigation, Out};
use crate::core::docs::navigation::library::{Msg, News, Out as LibraryOut};
use crate::core::shared::note::Note;
use crate::core::shared::{At, Changed, Ticket};
use std::mem;
use std::path::PathBuf;

impl Navigation {
    /// A message of the library: what it tells goes on.
    pub(super) fn library_update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        let outs = self.library.update(msg, at);
        self.library_told(outs, at)
    }

    /// What a save of the document whose names since the last write are `names` goes on, as the
    /// library tells it: the note that it knows under one of them, and its load that waits
    /// (WRITE-13, WRITE-31, S76-27). The library tells nothing else on it.
    pub(super) fn save_base(
        &mut self,
        names: Vec<PathBuf>,
        at: At,
    ) -> (Option<Note>, Option<Ticket>) {
        let outs = self.library.update(Msg::SaveBase { names }, at);
        outs.into_iter()
            .find_map(|out| match out {
                LibraryOut::SaveBase { known, waiting } => Some((known, waiting)),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// What the library told on a message or a news: it goes on.
    fn library_told(&mut self, outs: Vec<LibraryOut>, at: At) -> Vec<Out> {
        outs.into_iter()
            .flat_map(|out| match out {
                // A look that the library took gives the backups (COMP-3, TICKET-1).
                LibraryOut::Backups(seen) => vec![Out::Backups(seen)],
                // A large document that shows opens in its view, with the height of the screen
                // that the answer of its open brought; the view of another document closes
                // (COMP-7, DOC-27, A6W-130).
                LibraryOut::Large {
                    path,
                    budget,
                    height,
                } => vec![Out::Large {
                    path,
                    budget,
                    height,
                }],
                LibraryOut::Seen(changed) => self.seen(changed, at),
                out => self.library_said(out),
            })
            .collect()
    }

    /// What a look changed goes to the root. After a change of the notes or of the open document,
    /// the large document that shows scans again, at most once for each look (A6W-31, A6W-51), and
    /// the documents load again after the load that waits (SUB-3, S75-1).
    fn seen(&mut self, changed: Changed, at: At) -> Vec<Out> {
        let notes = changed.notes;
        let mut said = self.library_said(LibraryOut::Seen(changed));
        if notes {
            said.push(Out::Touched);
            said.extend(self.library_update(Msg::ReloadSoon, at));
        }
        said
    }

    /// What the library told on the documents of a load. A document whose write waits has no
    /// news in a load: the writes tell the library, and the editors take the changes of the others.
    fn loaded(&mut self, outs: Vec<LibraryOut>) -> Vec<Out> {
        // A move that the load found goes the way of a move: the editors follow it (TOOLS-16).
        let said = |nav: &mut Self, out: LibraryOut| {
            let editors = matches!(out, LibraryOut::Loaded).then_some(Out::Loaded);
            editors.into_iter().chain(nav.library_said(out))
        };
        outs.into_iter()
            .flat_map(|out| said(self, out).collect::<Vec<_>>())
            .collect()
    }

    /// What the runtime tells the library goes to it, with `waiting`, the files whose write waits,
    /// and `held`, the document of the note pane that write mode holds, and the group routes what
    /// the library told: the editors see the documents of a load, and the blocks of an open that
    /// shows go to the editor before the root takes the open (DOC-9).
    pub(super) fn library_news(
        &mut self,
        news: News,
        (waiting, held): (Vec<PathBuf>, Option<PathBuf>),
        at: At,
    ) -> Vec<Out> {
        let (load, open) = (
            matches!(news, News::Loaded { .. }),
            matches!(news, News::Opened { .. }),
        );
        let waiting = if load { waiting } else { Vec::new() };
        let outs = self.library.update(
            Msg::News {
                news,
                waiting,
                held,
            },
            at,
        );
        match (load, open) {
            (true, _) => self.loaded(outs),
            (_, true) => self.opened(outs),
            _ => self.library_told(outs, at),
        }
    }

    /// What the library told on the answer of an open: when its document shows, the editor takes
    /// the blocks of its body, which the docs group holds, and then the root the open (DOC-9).
    fn opened(&mut self, outs: Vec<LibraryOut>) -> Vec<Out> {
        let mut blocks = true;
        let mut said = Vec::new();
        for out in outs {
            let shown = matches!(out, LibraryOut::Shown { .. });
            if shown && mem::take(&mut blocks) {
                said.push(Out::Blocks);
            }
            said.extend(self.library_said(out));
        }
        said
    }

    /// What the library said goes on: a move that it followed, that is done or that came from
    /// outside goes to the docs group, which the editors, the writes and the visit follow (S76-35,
    /// B4B-82, B4B-93, TOOLS-16).
    fn library_said(&mut self, effect: LibraryOut) -> Vec<Out> {
        let followed = match &effect {
            // The visit followed at the ask; the editors and the writes follow now (S76-26). The
            // waiting moves have the names of this move since its ask (B4B-220).
            LibraryOut::Followed { old, target } => Some(Out::Followed {
                old: old.clone(),
                target: target.clone(),
            }),
            // The waiting moves asked before the answer take the file or the folder where it is
            // now (B4B-190).
            LibraryOut::Moved { old, target, .. } => Some(Out::Rebased {
                old: old.clone(),
                target: target.clone(),
            }),
            // A rename from outside: the editors, the writes and the visit follow (TOOLS-16).
            LibraryOut::MovedOutside { old, target } => Some(Out::Renamed {
                old: old.clone(),
                new: target.clone(),
            }),
            _ => None,
        };
        self.said(effect).into_iter().chain(followed).collect()
    }

    /// What the library said goes on; a load goes on with the open note that the library names,
    /// which keeps its mode while it is open: the load reads it whatever its size, so that it does
    /// not leave the library when it grows past the budget (A6W-91). The docs group adds the files
    /// of the failed writes. A command of the library goes up as a command of the group.
    pub(super) fn said(&self, out: LibraryOut) -> Vec<Out> {
        match out {
            LibraryOut::Load {
                ticket,
                replaces,
                dir,
                extra,
                open,
            } => vec![Out::Load {
                ticket,
                replaces,
                dir,
                extra,
                open,
            }],
            LibraryOut::Cancel(asked, ticket) => vec![Out::Cancel(asked, ticket)],
            LibraryOut::Saw { there, gone } => vec![Out::Saw { there, gone }],
            LibraryOut::Do(cmd) => vec![Out::Do(Cmd::Library(cmd))],
            // The group gives them to the backups, and a large document that shows to its view,
            // before it asks this (`library_told`).
            // The base of a save goes on with the save (`save_base`), the notes to the tree
            // (`give_tree`).
            LibraryOut::Backups(_)
            | LibraryOut::Large { .. }
            | LibraryOut::SaveBase { .. }
            | LibraryOut::Notes { .. } => Vec::new(),
            out @ (LibraryOut::Flash(_)
            | LibraryOut::Deleted(_)
            | LibraryOut::Moved { .. }
            | LibraryOut::MadeFile(_)
            | LibraryOut::Request(_)
            | LibraryOut::Open { .. }
            | LibraryOut::Shown { .. }
            | LibraryOut::Unreadable { .. }
            | LibraryOut::Stepped
            | LibraryOut::Again
            | LibraryOut::WriteNow
            | LibraryOut::Unwritable(_)
            | LibraryOut::MadeFolder(_)
            | LibraryOut::File(_)
            | LibraryOut::Followed { .. }
            | LibraryOut::MovedOutside { .. }
            | LibraryOut::Refused { .. }
            | LibraryOut::Loaded
            | LibraryOut::Watched
            | LibraryOut::Seen(_)
            | LibraryOut::Unknown(_)
            | LibraryOut::Peek { .. }
            | LibraryOut::PeekEnded
            | LibraryOut::Place(_)
            | LibraryOut::WorktreeDiff { .. }
            | LibraryOut::Typed(_)) => vec![Out::Library(out)],
        }
    }
}
