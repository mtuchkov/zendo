//! The step of a test with no key, which the test driver sends to the docs group in plain data, in
//! `News::Plain`: the root `Msg` is `Send`, and a message of the read view can carry rows in an
//! `Rc` (CORE-3, issue #188). The group takes it as the message that it names (COMP-5). The group
//! narrows the message of each child to the requests of a test: the news of the runtime, as a scan,
//! a diff or what the worker of the find panel found, has no plain form.
use super::{EditorPlain, LibraryPlain, Msg};
use crate::core::docs::editor::read;
use crate::core::docs::navigation::plain::{FindPlain, Plain, TreePlain};
use crate::core::docs::{navigation, work};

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
            Msg::Navigation(msg) => navigation::Msg::into_plain(msg)
                .map(|plain| match plain {
                    Plain::Library(msg) => PlainMsg::Library(msg),
                    Plain::Find(msg) => PlainMsg::Find(msg),
                    Plain::Tree(msg) => PlainMsg::Tree(msg),
                })
                .map_err(|msg| Msg::Navigation(*msg)),
            Msg::Editor(msg) => EditorPlain::try_from(msg)
                .map(PlainMsg::Editor)
                .map_err(Msg::Editor),
            Msg::Reader(msg) => read::PlainMsg::try_from(msg)
                .map(|msg| PlainMsg::Editor(EditorPlain::Read(msg)))
                .map_err(Msg::Reader),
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
            PlainMsg::Library(msg) => navigation_plain(Plain::Library(msg)),
            PlainMsg::Editor(msg) => Msg::Editor(msg.into_msg()),
            PlainMsg::Find(msg) => navigation_plain(Plain::Find(msg)),
            PlainMsg::Tree(msg) => navigation_plain(Plain::Tree(msg)),
            PlainMsg::Work(msg) => Msg::Work(msg.into_msg()),
        }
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

/// The step of a test for the navigation group, as its message.
fn navigation_plain(plain: Plain) -> Msg {
    Msg::Navigation(navigation::Msg::Plain(plain))
}
