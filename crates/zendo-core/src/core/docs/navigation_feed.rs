//! What the docs group gives the navigation group and takes from it (COMP-3, COMP-7): its
//! messages, with what the editors and the storage group know as facts, and what it asks of them,
//! which the group gives to them; the rest goes to the root as the outs of the group.
use super::{Cmd, Docs, Out, backups, editing, loads, navigation, storage};
use crate::core::shared::At;
use crate::core::shared::Ticket;
use crate::core::shared::library_io::Out as LibraryOut;
use crate::core::shared::library_io::{Asked, Cmd as LibraryCmd, News as LibraryNews};
use crate::core::shared::read_place::Pass;
use crate::core::shared::tree_io::Out as TreeOut;
use std::path::{Path, PathBuf};

/// A load of the documents as the navigation group asks it: the ticket, the load that it
/// replaces, the folder, the files that it reads too, and the open note (S76-22, A6W-91).
type Load = (
    Ticket,
    Option<Ticket>,
    PathBuf,
    Vec<PathBuf>,
    Option<PathBuf>,
);

impl Docs {
    /// A message of the navigation group: what it tells goes on.
    pub(super) fn navigation_update(&mut self, msg: navigation::Msg, at: At) -> Vec<Out> {
        let outs = self.navigation.update(msg, at);
        outs.into_iter()
            .flat_map(|out| self.navigation_said(out, at))
            .collect()
    }

    /// What the navigation group told: what the editors and the storage group take goes to
    /// them; the rest goes to the root.
    fn navigation_said(&mut self, out: navigation::Out, at: At) -> Vec<Out> {
        use navigation::Out as Said;
        match out {
            Said::Load {
                ticket,
                replaces,
                dir,
                extra,
                open,
            } => self.load((ticket, replaces, dir, extra, open)),
            Said::LoadNews(news) => self.library_news(news, at),
            Said::Backups(seen) => self.storage_update(storage::Msg::backups_seen(seen), at),
            Said::Large {
                path,
                budget,
                height,
            } => self.editing_update(editing::Msg::large_view(path, budget, height), at),
            Said::Touched => self.editing_update(editing::Msg::large_touched(), at),
            Said::Loaded => backups::loaded_into_editors(self, at),
            // `Docs::library_news` gives the blocks of an open that it holds.
            Said::Blocks => Vec::new(),
            Said::Followed { old, target } => self.followed(old, target, at),
            Said::Rebased { old, target } => self.rebased(old, target, at),
            Said::Renamed { old, new } => self.renamed(old, new, at),
            Said::SaveOn {
                path,
                body,
                new,
                known,
                waiting,
            } => {
                let save = storage::Msg::SaveOn {
                    path,
                    body,
                    new,
                    known,
                    waiting,
                };
                self.storage_update(save, at)
            }
            Said::BaseMoved => self.editing_update(editing::Msg::work_base_moved(), at),
            Said::Saw { there, gone } => {
                drop(self.storage_update(storage::Msg::Saw { there, gone }, at));
                Vec::new()
            }
            out => to_root(out),
        }
    }

    /// What the runtime tells the library goes to the navigation group, with the files whose write
    /// waits and the document of the note pane that write mode holds (TOOLS-16). The newest load
    /// tells the storage group whether the files of failed writes are there, first of what the
    /// library tells (S76-22); the blocks of an open go to the editor when the group tells that
    /// its document shows (DOC-9).
    pub(super) fn library_news(&mut self, mut news: LibraryNews, at: At) -> Vec<Out> {
        let waiting = self.storage.waiting_paths();
        let held = self
            .writes_in(Pass::Screen)
            .then(|| self.path_in(Pass::Screen).cloned())
            .flatten();
        let mut blocks = news.take_blocks();
        let news = navigation::Msg::LibraryNews {
            news,
            waiting,
            held,
        };
        let mut said = Vec::new();
        for out in self.navigation.update(news, at) {
            match (out, blocks.take()) {
                (navigation::Out::Blocks, Some((path, kept))) => {
                    let told = self.give_editing(editing::Msg::editor_blocks(path, kept), at);
                    said.extend(told.into_iter().flat_map(|out| self.editing_said(out, at)));
                }
                (out, held) => {
                    blocks = held;
                    said.extend(self.navigation_said(out, at));
                }
            }
        }
        said
    }

    /// A load of the documents goes on as a command, built here for each load of the docs group:
    /// it also looks whether the files of failed writes are there, so that its answer names the
    /// ones that are gone (S76-22). The load that it replaces is cancelled (TICKET-6).
    fn load(&self, (ticket, replaces, dir, mut extra, open): Load) -> Vec<Out> {
        let failed = self.storage.unsaved_paths().into_iter();
        extra.extend(
            failed
                .filter(|path| !extra.contains(path))
                .collect::<Vec<_>>(),
        );
        let load = LibraryCmd::LoadNotes {
            ticket,
            dir,
            extra,
            open,
        };
        let replaced = replaces.map(|ticket| loads::cancel_of(Asked::Notes, ticket));
        let load = Out::Do(Cmd::Library(load));
        replaced.into_iter().chain([load]).collect()
    }

    /// The review of the document `path`, `rel` in the repository, starts with the text of the
    /// model; a document whose text is gone gets none (WORK-13, seam 3).
    pub(super) fn review(&self, path: &Path, rel: String) -> Option<Out> {
        let text = self.body_of(path)?.to_string();
        Some(Out::Review { rel, text })
    }
}

/// What the navigation group tells the root, as the outs of the group.
fn to_root(out: navigation::Out) -> Vec<Out> {
    use navigation::{Cmd as Asked, Out as Said};
    let ask = |ask| match ask {
        Asked::Library(ask) => Cmd::Library(ask),
        Asked::Tree(ask) => Cmd::Tree(ask),
        Asked::Base(ask) => Cmd::Base(ask),
        Asked::Link(ask) => Cmd::Link(ask),
    };
    match out {
        // What a key did in a field goes up as the words of a field.
        Said::Library(LibraryOut::Typed(typed)) | Said::Tree(TreeOut::Typed(typed)) => {
            vec![Out::Typed(typed)]
        }
        Said::Library(out) => vec![Out::Library(out)],
        Said::Tree(out) => vec![Out::Tree(out)],
        Said::Find(out) => vec![super::find_said(out)],
        Said::Do(asked) => vec![Out::Do(ask(asked))],
        Said::Flash(words) => vec![Out::Flash(words)],
        Said::Cancel(asked, ticket) => vec![loads::cancel_of(asked, ticket)],
        Said::BaseCopy(text) => vec![Out::BaseCopy(text)],
        Said::BasePaste => vec![Out::BasePaste],
        Said::LinkCancel(ticket) => vec![Out::LinkCancel(ticket)],
        Said::LinkAsked => vec![Out::LinkAsked],
        Said::LinkFile(path, line) => vec![Out::LinkFile(path, line)],
        Said::NoLink(or) => vec![Out::NoLink(or)],
        // `Docs::navigation_said` gives these to the editors and the storage group.
        Said::Load { .. }
        | Said::LoadNews(_)
        | Said::Backups(_)
        | Said::Large { .. }
        | Said::Touched
        | Said::Loaded
        | Said::Blocks
        | Said::Followed { .. }
        | Said::Rebased { .. }
        | Said::Renamed { .. }
        | Said::BaseMoved
        | Said::SaveOn { .. }
        | Said::Saw { .. } => Vec::new(),
    }
}
