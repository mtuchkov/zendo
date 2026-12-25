//! The steps of a test with no key for the editing group, in plain data (decision D3 of #188):
//! the messages of the editor, its read view and the work that a test sends, as a key, a click or
//! a part of the core sends them. The docs group carries them in its `PlainMsg`.
pub use super::plain_editor::EditorPlain;
use super::{Msg, work};

/// The plain message of one child of the editing group.
#[derive(Debug)]
pub enum Plain {
    Editor(EditorPlain),
    Work(WorkPlain),
}

impl Plain {
    /// The message of the editing group that the step of a test names.
    pub(in crate::core::docs) fn into_msg(self) -> Msg {
        match self {
            Plain::Editor(msg) => Msg::Editor(msg.into_msg()),
            Plain::Work(msg) => Msg::Work(msg.into_msg()),
        }
    }
}

impl Msg {
    /// The step of a test that the message is, when it has a plain form; else the message.
    pub(in crate::core::docs) fn into_plain(self) -> Result<Plain, Box<Msg>> {
        match self {
            Msg::Editor(msg) => EditorPlain::try_from(msg)
                .map(Plain::Editor)
                .map_err(|msg| Box::new(Msg::Editor(msg))),
            Msg::Reader(msg) => super::editor::read::PlainMsg::try_from(msg)
                .map(|msg| Plain::Editor(EditorPlain::Read(msg)))
                .map_err(|msg| Box::new(Msg::Reader(msg))),
            Msg::Work(msg) => WorkPlain::try_from(msg)
                .map(Plain::Work)
                .map_err(|msg| Box::new(Msg::Work(msg))),
            other => Err(Box::new(other)),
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
    fn into_msg(self) -> work::Msg {
        match self {
            WorkPlain::Toggle => work::Msg::Toggle,
            WorkPlain::SwitchBase => work::Msg::SwitchBase,
            WorkPlain::Interact(n) => work::Msg::Interact(n),
            WorkPlain::SyncVisit => work::Msg::SyncVisit,
            WorkPlain::EndVisit => work::Msg::EndVisit,
        }
    }
}
