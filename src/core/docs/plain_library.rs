//! The messages of the library that a test sends, in plain data: a request of a test, not a fact
//! of the runtime (CORE-3, issue #188). The answers and the news of the runtime, as the documents
//! of a load, the end of a file operation, a save, a move, a hash or the label of the sync, have no
//! plain form: only the docs group gives them to the library.
use crate::core::library::Msg;
#[cfg(test)]
use crate::core::shared::FileOp;
use crate::core::shared::FileRequest;
use std::path::PathBuf;

/// A message of the library that a test sends, as a key, a click or a part of the core sends it:
/// each variant is the one of `library::Msg` with its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryPlain {
    NewFile {
        folder: bool,
        works: bool,
        at: String,
    },
    FileAct {
        rel: Option<PathBuf>,
        what: char,
        works: bool,
        at: String,
    },
    Reload,
    Request(FileRequest),
    KeepAsIs(PathBuf),
    /// The file operation of the tree, which only a unit test of the runtime sends.
    #[cfg(test)]
    File(FileOp),
}

impl TryFrom<Msg> for LibraryPlain {
    /// A message that a test does not send comes back.
    type Error = Msg;

    fn try_from(msg: Msg) -> Result<Self, Msg> {
        Ok(match msg {
            Msg::NewFile { folder, works, at } => LibraryPlain::NewFile { folder, works, at },
            Msg::FileAct {
                rel,
                what,
                works,
                at,
            } => LibraryPlain::FileAct {
                rel,
                what,
                works,
                at,
            },
            Msg::Reload => LibraryPlain::Reload,
            Msg::Request(request) => LibraryPlain::Request(request),
            Msg::KeepAsIs(path) => LibraryPlain::KeepAsIs(path),
            #[cfg(test)]
            Msg::File(op) => LibraryPlain::File(op),
            other => return Err(other),
        })
    }
}

impl LibraryPlain {
    /// The message of the child that it names.
    pub(super) fn into_msg(self) -> Msg {
        match self {
            LibraryPlain::NewFile { folder, works, at } => Msg::NewFile { folder, works, at },
            LibraryPlain::FileAct {
                rel,
                what,
                works,
                at,
            } => Msg::FileAct {
                rel,
                what,
                works,
                at,
            },
            LibraryPlain::Reload => Msg::Reload,
            LibraryPlain::Request(request) => Msg::Request(request),
            LibraryPlain::KeepAsIs(path) => Msg::KeepAsIs(path),
            #[cfg(test)]
            LibraryPlain::File(op) => Msg::File(op),
        }
    }
}
