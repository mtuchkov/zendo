//! The step of a test with no key, which the test driver sends to the docs group in plain data, in
//! `News::Plain`: the root `Msg` is `Send`, and a message of the read view can carry rows in an
//! `Rc` (CORE-3, issue #188). The group takes it as the message that it names (COMP-5).
use super::Msg;
use crate::core::{editor, find, library, tree, work};

/// A request of the test driver to the docs group: the message of one child that a test sends, as
/// a key sends it. It carries none of the messages of the group itself, as a write of a document
/// or the follow of a move, which only the core decides; a message of the read view goes to the
/// editor in plain data (`editor::Msg::Read`).
#[derive(Debug)]
pub enum PlainMsg {
    Library(library::Msg),
    Editor(editor::Msg),
    Find(find::Msg),
    Tree(tree::Msg),
    Work(work::Msg),
}

impl From<PlainMsg> for Msg {
    fn from(msg: PlainMsg) -> Self {
        match msg {
            PlainMsg::Library(msg) => Msg::Library(msg),
            PlainMsg::Editor(msg) => Msg::Editor(msg),
            PlainMsg::Find(msg) => Msg::Find(msg),
            PlainMsg::Tree(msg) => Msg::Tree(msg),
            PlainMsg::Work(msg) => Msg::Work(msg),
        }
    }
}
