//! The commands that read the documents and the files of the repository through `crate::docs`:
//! the commands of the docs group, and the jobs and the chat inputs of the agent group. Each
//! function answers with the message of its owner only (COMP-6, ADR 0043); `perform` wraps it.
use super::perform_files as files;
use super::perform_undo as undo;
use super::tree_git;
use crate::core::docs;
use crate::core::shared::editor_io;
use crate::core::shared::find_io;
use crate::core::shared::library_io;
use crate::core::shared::tabs_io;
use crate::core::shared::tree_io;
use crate::docs::{disk as docs_disk, notes};
use crate::runtime::docs::disk_look;
use crate::runtime::perform::Context;
use crate::runtime::platform::clipboard;
use crate::runtime::platform::tree_walk;
use crate::text::{fnv, note_hash, shared};
use std::path::{Path, PathBuf};
use zendo_core::core::agent::RecapRead;
use zendo_core::core::agent::{ChipOpened, FilesDropped, FilesListed};
use zendo_core::core::shared::Ticket;

/// A command of a child of the docs group, for the one function of its owner, whose type holds
/// only the answers of that child (COMP-6, ADR 0043): a command of a backup that waits, the
/// question of the tabs of a session whose files they show, a write, a command of the work, of the
/// editor, of the find panel, of the file tree or of the library. Each answer is wrapped once,
/// with `From`, into the news of the group.
pub(in crate::runtime) fn docs_group(command: docs::Cmd, context: &Context) -> Vec<docs::News> {
    match command {
        docs::Cmd::Conflicts(r) => vec![super::perform_backup::reconcile(context, r).into()],
        docs::Cmd::Tabs {
            session,
            ask: tabs_io::Cmd::Whose { ticket, files },
        } => vec![super::tab_whose::perform(session, ticket, files, context.global_ignore).into()],
        docs::Cmd::Writes(write) => files::write_note(context, write)
            .into_iter()
            .map(docs::News::from)
            .collect(),
        docs::Cmd::Work(ask) => vec![super::perform_view::work(context, ask).into()],
        docs::Cmd::Editor(ask) => vec![editor(ask).into()],
        docs::Cmd::Find(ask) => find(ask, context)
            .map(docs::News::from)
            .into_iter()
            .collect(),
        docs::Cmd::Tree(ask) => vec![tree(ask).into()],
        docs::Cmd::Library(ask) => vec![library(ask, context).into()],
        docs::Cmd::Large(command) => {
            vec![super::range_read::perform(command, &context.locks).into()]
        }
        docs::Cmd::Base(command) => vec![super::tree_git_base::perform(command).into()],
        docs::Cmd::Link(ask) => vec![super::perform_link::link_open(ask, context).into()],
    }
}

/// A command of the library of documents: a load, an open, the folders of a question, a look at the
/// disk, the hashes of files and of a note, the changes of a worktree. The program gives a look to
/// its source (`Executor::run`); the driver of the tests, which has no source thread, does it here.
fn library(ask: library_io::Cmd, context: &Context) -> library_io::News {
    use crate::core::shared::library_io::{Cmd as Ask, News};
    use crate::docs::disk;
    match ask {
        Ask::LoadNotes {
            ticket,
            dir,
            extra,
            open,
        } => match super::perform_reads::load_notes(
            &context.locks,
            &dir,
            (&extra, open.as_deref()),
            context.large,
        ) {
            Ok((notes, gone, busy)) => News::Loaded {
                ticket,
                notes,
                gone,
                busy,
            },
            Err(error) => News::LoadFailed { ticket, error },
        },
        Ask::OpenDocument {
            ticket,
            path,
            text,
            wrap,
            visible,
        } => super::perform_reads::open_document(context, ticket, path, text, (wrap, visible)),
        Ask::WorktreeDiff {
            root,
            wt,
            base,
            name,
        } => worktree_diff(&root, wt, base, name),
        Ask::ListFolders { root, parent } => News::Folders {
            names: disk::folders_in(&root, &parent),
            parent,
        },
        Ask::CountFolder {
            ticket,
            root,
            path,
            text,
        } => undo::counted(&context.trusted, ticket, (root, path), text),
        Ask::CheckKeep { root, path } => undo::kept(&context.trusted, root, path),
        Ask::CleanTrash { trash } => undo::cleaned(&trash),
        Ask::FindLeft { roots } => super::perform_left::found(&roots),
        Ask::PutBackLeft { aside, path } => files::put_back_left(aside, path),
        Ask::Identify { undo, ws } => undo::identified(undo, ws),
        Ask::CheckUndo { entry } => undo::checked(entry),
        Ask::LookAtDisk(look) => News::Seen(Box::new(disk_look::look(&look))),
        Ask::HashFiles {
            ticket,
            root,
            known,
        } => News::Marked {
            ticket,
            marks: disk::changed_files(&root, &context.locks, &known),
        },
        Ask::HashNote { body } => News::Hashed {
            hash: note_hash::hash_text(&body),
            body,
        },
    }
}

/// The changes of the worktree `wt` of the repository `root` from its base, at most `DIFF_MAX`.
fn worktree_diff(root: &Path, wt: PathBuf, base: Option<String>, name: String) -> library_io::News {
    let diff = tree_git::diff(&root.join(&wt), DIFF_MAX, base.as_deref());
    library_io::News::WorktreeDiff {
        wt,
        diff,
        name,
        base,
    }
}

/// A command of the file tree: the read of `project-structure.toml`, or a scan. The program gives a
/// scan to the source of the tree (`Executor::run`); the driver of the tests, which has no source
/// thread, does it here.
fn tree(ask: tree_io::Cmd) -> tree_io::News {
    match ask {
        tree_io::Cmd::LoadStructure { root } => {
            tree_io::News::Structure(Box::new(docs_disk::load_structure(&root)))
        }
        tree_io::Cmd::ScanTree(scan) => tree_io::News::Scanned(Box::new(tree_git::perform(scan))),
    }
}

/// A command of the find panel: the titles of files and the file of its preview, in the news of the
/// find panel (COMP-6); the service of the worker took each command of the worker before
/// (`Services::take`, ADR 0017).
fn find(ask: find_io::Cmd, context: &Context) -> Option<find_io::News> {
    match ask {
        find_io::Cmd::Worker(_) => None,
        find_io::Cmd::Titles { paths } => Some(find_io::News::Titles(
            paths
                .into_iter()
                .map(|path| file_meta(&context.locks, path))
                .collect(),
        )),
        find_io::Cmd::Preview {
            ticket,
            path,
            line,
            width,
            height,
        } => Some(super::perform_reads::find_preview(
            context,
            ticket,
            &path,
            line,
            (width, height),
        )),
    }
}

/// A command of the editor: the room for the text of a save, made off the loop, in the news of the
/// editor (BUDGET-1).
fn editor(ask: editor_io::Cmd) -> editor_io::News {
    let editor_io::Cmd::Spare { bytes } = ask;
    editor_io::News::Spare(shared::spare(bytes))
}

/// The read of the input of a recap of the first file of `candidates` that needs one, from the
/// root of the repository (WORK-12); `auto`: a recap that the user did not ask for. The answer is
/// the answer of this effect only (COMP-6, ADR 0043).
pub(in crate::runtime) fn read_recap(
    candidates: &[(String, Option<String>)],
    auto: bool,
    context: &Context,
) -> RecapRead {
    let read = docs_disk::recap_input(&context.root, &context.locks, candidates, auto, fnv::hash);
    RecapRead::read(auto, read)
}

/// The files of the repository for the `@` suggestions of agent session `session` (CLAUDE-49):
/// the answer of the list only (ADR 0043).
pub(in crate::runtime) fn files_listed(session: usize, context: &Context) -> FilesListed {
    FilesListed::listed(session, docs_disk::repo_files(&context.root))
}

/// The file `path` of the chip `label` for its window, or the program of the system for an
/// `image` (CLAUDE-52): the answer of the open only (ADR 0043).
pub(in crate::runtime) fn chip_opened(
    (session, ticket, label): (usize, Ticket, String),
    (path, image): (&Path, bool),
    context: &Context,
) -> ChipOpened {
    let opened = docs_disk::open_chip(path, image, context.opener);
    ChipOpened::opened(session, ticket, label, opened)
}

/// The files that the pasted text `text` names (CLAUDE-16): the answer of the paste only (ADR
/// 0043).
pub(in crate::runtime) fn files_dropped(text: String) -> FilesDropped {
    let files = clipboard::dropped_files(&text);
    FilesDropped::dropped(text, files)
}

/// The most chars of the changes of a worktree that go into its recap.
const DIFF_MAX: usize = 60_000;

/// The title of a file for a row of the find panel, and whether the file is text.
fn file_meta(locks: &Path, path: PathBuf) -> (PathBuf, String, bool) {
    let md = path.extension().is_some_and(|e| e == "md");
    let (title, text) = match md {
        true => (
            notes::load_in(locks, &path)
                .map(|n| n.title)
                .unwrap_or_default(),
            true,
        ),
        false => (
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            tree_walk::is_text(&path),
        ),
    };
    (path, title, text)
}
