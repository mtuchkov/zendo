//! The steps of a test with no key for the navigation group, in plain data (decision D3 of #188):
//! the messages of the library, the tree and the find panel that a test sends, as a key, a click or
//! a part of the core sends them. The docs group carries them in its `PlainMsg`.
pub use super::plain_library::LibraryPlain;
use super::{Msg, find, tree};

/// The step of a test with no key for a child of the navigation group.
#[derive(Debug)]
pub enum Plain {
    Library(LibraryPlain),
    Find(FindPlain),
    Tree(TreePlain),
}

impl Plain {
    /// The message of the group that the step names.
    pub(super) fn into_msg(self) -> Msg {
        match self {
            Plain::Library(msg) => Msg::Library(msg.into_msg()),
            Plain::Find(msg) => Msg::Find(msg.into_msg()),
            Plain::Tree(msg) => Msg::Tree(msg.into_msg()),
        }
    }
}

impl Msg {
    /// The plain form of the message, when a test may send it; else the message.
    pub(in crate::core::docs) fn into_plain(self) -> Result<Plain, Box<Msg>> {
        match self {
            Msg::Library(msg) => LibraryPlain::try_from(msg)
                .map(Plain::Library)
                .map_err(|msg| Box::new(Msg::Library(msg))),
            Msg::Find(msg) => FindPlain::try_from(msg)
                .map(Plain::Find)
                .map_err(|msg| Box::new(Msg::Find(msg))),
            Msg::Tree(msg) => TreePlain::try_from(msg)
                .map(Plain::Tree)
                .map_err(|msg| Box::new(Msg::Tree(msg))),
            other => Err(Box::new(other)),
        }
    }
}

/// A message of the tree that a test sends, as a key, a click or a part of the core sends it. It
/// keeps the message itself, which only `TryFrom` builds: a copy of `ShowView` would name the view
/// of the tree a second time (a pair across two top modules).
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
