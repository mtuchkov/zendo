//! What the docs group gives the library of documents and takes from it (COMP-7): its messages,
//! the news of the runtime, the documents of a load with the writes that wait, the blocks of an
//! open for the editor; and what the root reads of it: its view, and the questions about a path
//! that it answers with plain data (COMP-2, COMP-3).
use super::{Docs, Out};
use crate::core::conflicts::Msg as ConflictsMsg;
use crate::core::library::{Msg, News, Out as LibraryOut};
use crate::core::shared::At;
use crate::core::shared::note::{Facts, Note};
use crate::core::{editor, large, library, shared};
use crate::text::{markdown, windows};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// A message of the library: what it tells goes on.
pub(super) fn update(docs: &mut Docs, msg: Msg, at: At) -> Vec<Out> {
    docs.library_update(msg, at)
}

/// What the runtime tells the library goes to it.
pub(super) fn news(docs: &mut Docs, news: News, at: At) -> Vec<Out> {
    docs.library_news(news, at)
}

impl Docs {
    /// A message of the library: what it tells goes on.
    fn library_update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        let outs = self.library.update(msg, at);
        outs.into_iter()
            .flat_map(|out| match out {
                // A look that the library took gives the backups (COMP-3, TICKET-1).
                LibraryOut::Backups(seen) => {
                    super::backups::conflicts_msg(self, ConflictsMsg::Seen(seen), at)
                }
                // A large document that shows opens in its view, with the height of the screen
                // that the answer of its open brought (COMP-7, DOC-27).
                LibraryOut::Large {
                    path,
                    budget,
                    height,
                } => self.large_opened(path, budget, height, at),
                out => super::moves::library_said(self, out, at),
            })
            .collect()
    }

    /// The large document `path`, longer than `budget`, shows: its view opens at its top, on a
    /// screen of `height` lines; the view of another document closes (A6W-130).
    fn large_opened(&mut self, path: PathBuf, budget: u64, height: usize, at: At) -> Vec<Out> {
        let shape = windows::Shape {
            budget,
            margin: windows::MARGIN,
        };
        let view = large::Msg::View {
            path,
            shape,
            height,
        };
        self.update(super::Msg::Large(view), at)
    }

    /// The documents of the load `ticket` came. A document whose write waits has no news in a
    /// load: the writes tell the library, and the editors take the changes of the others.
    fn loaded(
        &mut self,
        ticket: shared::Ticket,
        notes: Vec<Note>,
        (gone, busy): (Vec<PathBuf>, Vec<PathBuf>),
        at: At,
    ) -> Vec<Out> {
        super::loads::seen_failed(self, ticket, (&notes, &gone, &busy));
        let mut waiting = self.writes.waiting_paths();
        waiting.extend(busy.iter().cloned());
        let loaded = Msg::Loaded {
            ticket,
            notes,
            gone,
            waiting,
            busy,
        };
        let outs = self.library.update(loaded, at);
        let into_editors = |docs: &mut Self, out: &LibraryOut| {
            let loaded = matches!(out, LibraryOut::Loaded);
            if loaded {
                super::backups::loaded_into_editors(docs, at)
            } else {
                Vec::new()
            }
        };
        let said = |docs: &mut Self, out: LibraryOut| {
            let editors = into_editors(docs, &out);
            editors.into_iter().chain(super::loads::said(docs, out))
        };
        outs.into_iter()
            .flat_map(|out| said(self, out).collect::<Vec<_>>())
            .collect()
    }

    /// What the runtime tells the library goes to it. The blocks of an open that shows go to the
    /// editor before the root takes the open (DOC-9).
    fn library_news(&mut self, news: News, at: At) -> Vec<Out> {
        use crate::core::library::Answer;
        let msg = match news {
            News::Loaded {
                ticket,
                notes,
                gone,
                busy,
            } => return self.loaded(ticket, notes, (gone, busy), at),
            News::Opened {
                ticket,
                path,
                read,
                kept,
                refused,
            } => {
                let answer = refused.map_or(Answer::Read, Answer::Refused);
                let opened = Msg::Opened {
                    ticket,
                    path: path.clone(),
                    read,
                    answer,
                };
                return self.opened(opened, (path, kept), at);
            }
            News::LargeOpened {
                ticket,
                path,
                budget,
                height,
            } => Msg::Opened {
                ticket,
                path,
                read: None,
                answer: Answer::Large { budget, height },
            },
            News::LoadFailed { ticket, error } => Msg::LoadFailed { ticket, error },
            News::Hashed { body, hash } => Msg::Hashed { body, hash },
            News::Folders { parent, names } => Msg::Folders { parent, names },
            News::Seen(seen) => Msg::Seen(seen),
            News::Marked { ticket, marks } => Msg::Marked { ticket, marks },
            News::Sync(label) => Msg::Sync(label),
            News::WorktreeDiff {
                wt,
                diff,
                name,
                base,
            } => Msg::WorktreeDiff {
                wt,
                diff,
                name,
                base,
            },
        };
        self.library_update(msg, at)
    }

    /// The answer of an open: when its document shows, the editor takes its blocks `kept`, and then
    /// the root the open (DOC-9).
    fn opened(
        &mut self,
        opened: Msg,
        (path, kept): (PathBuf, Option<Box<markdown::Kept>>),
        at: At,
    ) -> Vec<Out> {
        let outs = self.library.update(opened, at);
        let mut kept = kept;
        let mut said = Vec::new();
        for out in outs {
            let shown = matches!(out, LibraryOut::Shown { .. });
            if let Some(blocks) = kept.take_if(|_| shown) {
                let blocks = editor::Msg::Blocks {
                    path: path.clone(),
                    kept: blocks,
                };
                let told = editor::update(&mut self.writer, blocks, at);
                said.extend(told.into_iter().map(super::editor_said));
            }
            said.extend(super::moves::library_said(self, out, at));
        }
        said
    }

    /// What the root and the screen read of the library (VIEW-1): the view of the library.
    pub fn library_view(&self) -> library::View<'_> {
        self.library.view()
    }

    /// The facts of the document on the screen: the version that a held key shows, else the open
    /// one.
    pub fn note_facts(&self) -> Option<Facts<'_>> {
        self.library.note_facts()
    }

    /// The place of the open document among the documents.
    pub fn note_index(&self) -> Option<usize> {
        self.library.note_index()
    }

    /// The whole text of the document `path` as the library knows its file.
    pub fn body_of(&self, path: &Path) -> Option<&str> {
        self.library.body_of(path)
    }

    /// The text of the document `path` as the library knows its file, without the new lines at
    /// its end.
    pub fn text_of(&self, path: &Path) -> Option<String> {
        self.library.text_of(path)
    }

    /// The worktree of agent session `n`, from the repo root, when the last look found it
    /// (SESSIONS-23).
    pub fn worktree_of(&self, n: usize) -> Option<PathBuf> {
        self.library.worktree_of(n)
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub fn branch_at(&self, path: &Path) -> Option<String> {
        self.library.branch_at(path)
    }

    /// The file or folder `path` is there, as the last look found it.
    pub fn is_there(&self, path: &Path) -> bool {
        self.library.is_there(path)
    }

    /// `path` is the note of a spec task that shows as it is (SPEC-11).
    pub fn as_is(&self, path: &Path) -> bool {
        self.library.as_is(path)
    }

    /// The path `path` from the root of the repository, when it is in the repository.
    pub fn in_root(&self, path: &Path) -> Option<PathBuf> {
        self.library.in_root(path)
    }

    /// A path for a note with `title` in `dir` that no document of the library has and that
    /// `known` does not take (NOTE-35).
    pub fn free_path(
        &self,
        dir: &Path,
        title: &str,
        date: chrono::NaiveDate,
        known: impl Fn(&Path) -> bool,
    ) -> PathBuf {
        self.library.free_path(dir, title, date, known)
    }

    /// The best folder for the last part of a typed path of the question about a file.
    pub fn complete_folder(&self, text: &str) -> Option<String> {
        self.library.complete_folder(text)
    }

    /// The text of the popup before a file action, for agent session `session`; `yes` names the
    /// key of yes (FILES-37, KEYMAP-11).
    pub fn confirm_text(&self, session: usize, yes: &str) -> Option<String> {
        self.library.confirm_text(session, yes)
    }

    /// The documents, the newest first, each with its title (FIND-2).
    pub fn titles(&self) -> Vec<(PathBuf, String)> {
        self.library.titles()
    }

    /// The templates that `project-structure.toml` names, each with the folder that uses it
    /// (STRUCT-13).
    pub fn templates(&self) -> Vec<(String, String)> {
        self.library.templates()
    }

    /// The rules of `project-structure.toml` for the file `rel` of the repository.
    pub fn rules_for(&self, rel: &Path) -> String {
        self.library.rules_for(rel)
    }

    /// The word limit of the file `rel` of the repository that `project-structure.toml` sets.
    pub fn words_for(&self, rel: &Path) -> Option<usize> {
        self.library.words_for(rel)
    }

    /// The forms of a requirement ID that `project-structure.toml` names (FIND-34).
    pub fn tag_patterns(&self) -> Vec<String> {
        self.library.tag_patterns()
    }

    /// The document that the user chose: the one that opens, else the open one (DOC-12).
    pub fn chosen_document(&self) -> Option<&PathBuf> {
        self.library.chosen()
    }

    /// `path` is the open document, and no other one opens (DOC-12).
    pub fn shows(&self, path: &Path) -> bool {
        self.library.shows(path)
    }

    /// The screen waits for a look to follow the active agent session (FILES-38, TABS-3).
    pub fn follows(&self) -> bool {
        self.library.follows()
    }

    /// The move that the operation of the open question about a file waits for (B4B-261).
    pub fn prompt_waits(&self) -> Option<&Path> {
        self.library.prompt_waits()
    }

    /// When zendo looks next whether the recap of the worktree is out of date; none: now
    /// (FILES-29).
    pub fn recap_next(&self) -> Option<Instant> {
        self.library.recap_next()
    }

    /// When the head of git moved, as the last look found it (TABS-22).
    pub fn head_moved(&self) -> Option<SystemTime> {
        self.library.head_moved()
    }

    /// The stamps of the files of the rules of git, as the last look found them (TABS-22).
    pub fn rule_stamps(&self) -> Vec<(PathBuf, Option<(SystemTime, u64)>)> {
        self.library.rule_stamps().to_vec()
    }

    /// The number of the last look that the library asked for: the source of the disk looks with
    /// it (SUB-3).
    pub fn last_look(&self) -> u64 {
        self.library.last_look()
    }

    /// The load of the documents that waits for its answer (TICKET-1).
    pub fn waiting_load(&self) -> Option<shared::Ticket> {
        self.library.waiting_load()
    }
}
