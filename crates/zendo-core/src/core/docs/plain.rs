//! The step of a test with no key, which the test driver sends to the docs group in plain data, in
//! `News::Plain`: the root `Msg` is `Send`, and a message of the read view can carry rows in an
//! `Rc` (CORE-3, issue #188). The group takes it as the message that it names (COMP-5). The group
//! narrows the message of each child to the requests of a test: the news of the runtime, as a scan,
//! a diff or what the worker of the find panel found, has no plain form.
use super::{EditorPlain, LibraryPlain, Msg};
use crate::core::docs::editor::read;
use crate::core::docs::{find, tree, work};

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
/// document, a file operation of the tree with no question and the move of a file as a title does,
/// each as a step of the core with no message (`app::testing::write`, `tree_file` and
/// `move_as_title`); the program and the integration tests have no such message.
#[derive(Debug)]
pub enum PlainMsg {
    Library(LibraryPlain),
    Editor(EditorPlain),
    Find(FindPlain),
    Tree(TreePlain),
    Work(WorkPlain),
}

impl TryFrom<Msg> for PlainMsg {
    /// A message that a test does not send comes back.
    type Error = Msg;

    /// The plain form of a message of the group that a constructor of the group built: a test
    /// builds its requests as the root does, and the driver sends them in plain data.
    fn try_from(msg: Msg) -> Result<Self, Msg> {
        match msg {
            Msg::Library(msg) => LibraryPlain::try_from(msg)
                .map(PlainMsg::Library)
                .map_err(Msg::Library),
            Msg::Editor(msg) => EditorPlain::try_from(msg)
                .map(PlainMsg::Editor)
                .map_err(Msg::Editor),
            Msg::Reader(msg) => read::PlainMsg::try_from(msg)
                .map(|msg| PlainMsg::Editor(EditorPlain::Read(msg)))
                .map_err(Msg::Reader),
            Msg::Find(msg) => FindPlain::try_from(msg)
                .map(PlainMsg::Find)
                .map_err(Msg::Find),
            Msg::Tree(msg) => TreePlain::try_from(msg)
                .map(PlainMsg::Tree)
                .map_err(Msg::Tree),
            Msg::Work(msg) => WorkPlain::try_from(msg)
                .map(PlainMsg::Work)
                .map_err(Msg::Work),
            other => Err(other),
        }
    }
}

impl From<PlainMsg> for Msg {
    fn from(msg: PlainMsg) -> Self {
        match msg {
            PlainMsg::Library(msg) => Msg::Library(msg.into_msg()),
            PlainMsg::Editor(msg) => Msg::Editor(msg.into_msg()),
            PlainMsg::Find(msg) => Msg::Find(msg.into_msg()),
            PlainMsg::Tree(msg) => Msg::Tree(msg.into_msg()),
            PlainMsg::Work(msg) => Msg::Work(msg.into_msg()),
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
