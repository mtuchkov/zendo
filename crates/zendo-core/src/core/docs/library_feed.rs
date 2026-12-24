//! What the docs group gives the library of documents and takes from it (COMP-7): its messages,
//! the news of the runtime, the documents of a load with the writes that wait, the blocks of an
//! open for the editor; and what the root reads of it: its view, and the questions about a path
//! that it answers with plain data (COMP-2, COMP-3).
use super::{Docs, Out};
use crate::core::docs::conflicts::Msg as ConflictsMsg;
use crate::core::docs::library::{Msg, News, Out as LibraryOut};
use crate::core::docs::{editor, large, library};
use crate::core::shared;
use crate::core::shared::At;
use crate::core::shared::note::Facts;
use crate::text::markdown;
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
        self.library_told(outs, at)
    }

    /// What the library told on a message or a news: it goes on.
    fn library_told(&mut self, outs: Vec<LibraryOut>, at: At) -> Vec<Out> {
        outs.into_iter()
            .flat_map(|out| match out {
                // A look that the library took gives the backups (COMP-3, TICKET-1).
                LibraryOut::Backups(seen) => {
                    super::backups::conflicts_msg(self, ConflictsMsg::Seen(seen), at)
                }
                // A large document that shows opens in its view, with the height of the screen
                // that the answer of its open brought; the view of another document closes
                // (COMP-7, DOC-27, A6W-130).
                LibraryOut::Large {
                    path,
                    budget,
                    height,
                } => {
                    let view = large::Msg::View {
                        path,
                        budget,
                        height,
                    };
                    self.update(super::Msg::Large(view), at)
                }
                LibraryOut::Seen(changed) => self.seen(changed, at),
                out => super::moves::library_said(self, out, at),
            })
            .collect()
    }

    /// What a look changed goes to the root. After a change of the notes or of the open document,
    /// the large document that shows scans again, at most once for each look (A6W-31, A6W-51), and
    /// the documents load again after the load that waits (SUB-3, S75-1).
    fn seen(&mut self, changed: shared::Changed, at: At) -> Vec<Out> {
        let notes = changed.notes;
        let mut said = super::moves::library_said(self, LibraryOut::Seen(changed), at);
        if notes {
            said.extend(self.update(super::Msg::Large(large::Msg::Touched), at));
            said.extend(self.library_update(Msg::ReloadSoon, at));
        }
        said
    }

    /// What the library told on the documents of a load. A document whose write waits has no
    /// news in a load: the writes tell the library, and the editors take the changes of the others.
    fn loaded(&mut self, outs: Vec<LibraryOut>, at: At) -> Vec<Out> {
        let into_editors = |docs: &mut Self, out: &LibraryOut| {
            let loaded = matches!(out, LibraryOut::Loaded);
            if loaded {
                super::backups::loaded_into_editors(docs, at)
            } else {
                Vec::new()
            }
        };
        // A move that the load found goes the way of a move: the editors follow it (TOOLS-16).
        let said = |docs: &mut Self, out: LibraryOut| {
            let editors = into_editors(docs, &out);
            editors
                .into_iter()
                .chain(super::moves::library_said(docs, out, at))
        };
        outs.into_iter()
            .flat_map(|out| said(self, out).collect::<Vec<_>>())
            .collect()
    }

    /// What the runtime tells the library goes to it, and the group routes what the library
    /// told: the writes see the documents of a load first, and the blocks of an open that shows go
    /// to the editor before the root takes the open (DOC-9).
    fn library_news(&mut self, mut news: News, at: At) -> Vec<Out> {
        let (load, open) = (
            matches!(news, News::Loaded { .. }),
            matches!(news, News::Opened { .. }),
        );
        if let News::Loaded {
            ticket,
            notes,
            gone,
            busy,
        } = &news
        {
            super::loads::seen_failed(self, *ticket, (notes, gone, busy));
        }
        let blocks = news.take_blocks();
        let waiting = if load {
            self.writes.waiting_paths()
        } else {
            Vec::new()
        };
        // The document of the note pane that write mode holds: the library keeps it open while
        // its file is gone, and follows its rename (TOOLS-16).
        let held = self
            .writes_in(editor::Pass::Screen)
            .then(|| self.path_in(editor::Pass::Screen).cloned())
            .flatten();
        let outs = self.library.update(
            Msg::News {
                news,
                waiting,
                held,
            },
            at,
        );
        match (load, open) {
            (true, _) => self.loaded(outs, at),
            (_, true) => self.opened(outs, blocks, at),
            _ => self.library_told(outs, at),
        }
    }

    /// What the library told on the answer of an open: when its document shows, the editor takes
    /// the `blocks` of its body, and then the root the open (DOC-9).
    fn opened(
        &mut self,
        outs: Vec<LibraryOut>,
        blocks: Option<(PathBuf, Box<markdown::Kept>)>,
        at: At,
    ) -> Vec<Out> {
        let mut blocks = blocks;
        let mut said = Vec::new();
        for out in outs {
            let shown = matches!(out, LibraryOut::Shown { .. });
            if let Some((path, kept)) = blocks.take_if(|_| shown) {
                let blocks = editor::Msg::Blocks { path, kept };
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

    /// The warning of a structure file that does not parse, while it does not (FAIL-4).
    pub fn structure_warning(&self) -> Option<String> {
        self.library.structure_warning()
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

    /// The review of the document `path`, `rel` in the repository, starts with the text of the
    /// model; a document whose text is gone gets none (WORK-13, seam 3).
    pub(super) fn review(&self, path: &Path, rel: String) -> Option<Out> {
        let text = self.body_of(path)?.to_string();
        Some(Out::Review { rel, text })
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
