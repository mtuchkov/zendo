//! The step of a test with no key, which the test driver sends to the docs group in plain data, in
//! `News::Plain`: the root `Msg` is `Send`, and a message of the read view can carry rows in an
//! `Rc` (CORE-3, issue #188). The group takes it as the message that it names (COMP-5). The group
//! narrows the message of each child to the requests of a test: the news of the runtime, as a scan,
//! a diff or what the worker of the find panel found, has no plain form.
use super::{EditorPlain, LibraryPlain, Msg};
use crate::core::docs::{find, tree, work};
#[cfg(test)]
use std::path::PathBuf;

/// A request of a test to the docs group, not a fact of the runtime: the plain message of one
/// child, as a key, a click or a part of the core sends it, narrowed to the requests that a test
/// sends (`EditorPlain`, `LibraryPlain`, `FindPlain`, `TreePlain` and `WorkPlain`, each with
/// `TryFrom` from the `Msg` of its child). It carries no message of the group itself, as a write
/// of a document or the follow of a move, no text or line that the editor saves, no path of a file
/// that a delete, a rename or a move changes, and no news of the runtime: a test does not make the
/// core write a text or move a file that it did not decide (CORE-3). Three messages that the core
/// composes keep a plain form, as they write nothing: the render of the rows of the read view and
/// the ask of annotations (`EditorPlain::Document`, `EditorPlain::AskAnnotations`), and the keep of
/// a document as it is after its move to spec (`LibraryPlain::KeepAsIs`). Only a
/// unit test of the runtime, which drives a model on a disk of its own, asks for the write of a
/// document (`Write`) or a file operation of the tree with no question (`LibraryPlain::File`),
/// and moves a file as a title does with no message (`app::testing::move_as_title`); the program
/// and the integration tests have no such message.
#[derive(Debug)]
pub enum PlainMsg {
    Library(LibraryPlain),
    Editor(EditorPlain),
    Find(FindPlain),
    Tree(TreePlain),
    Work(WorkPlain),
    /// The write of `body` to the document `path`, as a save asks for it (WRITE-13); `new` for
    /// the first save of a new note.
    #[cfg(test)]
    Write {
        path: PathBuf,
        body: String,
        new: bool,
    },
}

impl From<PlainMsg> for Msg {
    fn from(msg: PlainMsg) -> Self {
        match msg {
            PlainMsg::Library(msg) => Msg::Library(msg.into_msg()),
            PlainMsg::Editor(msg) => Msg::Editor(msg.into_msg()),
            PlainMsg::Find(msg) => Msg::Find(msg.into_msg()),
            PlainMsg::Tree(msg) => Msg::Tree(msg.into_msg()),
            PlainMsg::Work(msg) => Msg::Work(msg.into_msg()),
            #[cfg(test)]
            PlainMsg::Write { path, body, new } => Msg::Write {
                path,
                body: body.into(),
                new,
            },
        }
    }
}

/// A message of the tree that a test sends, as a key, a click or a part of the core sends it. It
/// keeps the message itself, which only `TryFrom` builds: a copy of `ShowView` would name the view
/// of `docs` a second time (`graph_cross_edges`).
#[derive(Debug)]
pub struct TreePlain(tree::Msg);

impl TryFrom<tree::Msg> for TreePlain {
    /// A message that a test does not send comes back.
    type Error = tree::Msg;

    fn try_from(msg: tree::Msg) -> Result<Self, tree::Msg> {
        match msg {
            tree::Msg::ExpandAll
            | tree::Msg::Fill
            | tree::Msg::LoadStructure(_)
            | tree::Msg::Reveal(_)
            | tree::Msg::RevealCurrent
            | tree::Msg::ScanAgain
            | tree::Msg::SelectRow(_)
            | tree::Msg::ShowView(_)
            | tree::Msg::Toggle => Ok(TreePlain(msg)),
            other => Err(other),
        }
    }
}

impl TreePlain {
    /// The message of the child that it names.
    pub(super) fn into_msg(self) -> tree::Msg {
        self.0
    }
}

/// A message of the work that a test sends, as a key or a part of the core sends it: each variant
/// is the one of `work::Msg` with its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkPlain {
    Toggle,
    SwitchBase,
    Interact(u32),
    SyncVisit,
    EndVisit,
}

impl TryFrom<work::Msg> for WorkPlain {
    /// A message that a test does not send comes back.
    type Error = work::Msg;

    fn try_from(msg: work::Msg) -> Result<Self, work::Msg> {
        Ok(match msg {
            work::Msg::Toggle => WorkPlain::Toggle,
            work::Msg::SwitchBase => WorkPlain::SwitchBase,
            work::Msg::Interact(n) => WorkPlain::Interact(n),
            work::Msg::SyncVisit => WorkPlain::SyncVisit,
            work::Msg::EndVisit => WorkPlain::EndVisit,
            other => return Err(other),
        })
    }
}

impl WorkPlain {
    /// The message of the child that it names.
    pub(super) fn into_msg(self) -> work::Msg {
        match self {
            WorkPlain::Toggle => work::Msg::Toggle,
            WorkPlain::SwitchBase => work::Msg::SwitchBase,
            WorkPlain::Interact(n) => work::Msg::Interact(n),
            WorkPlain::SyncVisit => work::Msg::SyncVisit,
            WorkPlain::EndVisit => work::Msg::EndVisit,
        }
    }
}

/// A message of the find panel that a test sends, as a key sends it: each variant is the one of
/// `find::Msg` with its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindPlain {
    Show,
}

impl TryFrom<find::Msg> for FindPlain {
    /// A message that a test does not send comes back.
    type Error = find::Msg;

    fn try_from(msg: find::Msg) -> Result<Self, find::Msg> {
        match msg {
            find::Msg::Show => Ok(FindPlain::Show),
            other => Err(other),
        }
    }
}

impl FindPlain {
    /// The message of the child that it names.
    pub(super) fn into_msg(self) -> find::Msg {
        match self {
            FindPlain::Show => find::Msg::Show,
        }
    }
}
