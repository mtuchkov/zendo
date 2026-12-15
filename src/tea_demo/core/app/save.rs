//! What the runtime writes to the disk: the version and the text of the saved part of the model,
//! and the base of the write (WRITE-9, WRITE-13). The store knows whether a version waits, the
//! board knows its text, and only their parent knows both.

use super::{Model, Msg};
use crate::tea_demo::core::board::Snapshot;
use crate::tea_demo::core::file::{FileText, Hash};
use crate::tea_demo::core::store;

/// A version that waits for its write. It builds no text, so the runtime can ask after each cycle.
#[derive(Debug)]
pub struct Unsaved<'m> {
    pub version: u64,
    base: Option<Hash>,
    state: Snapshot<'m>,
}

/// One write of the state file.
#[derive(Debug, PartialEq, Eq)]
pub struct Save {
    pub version: u64,
    pub text: String,
    pub base: Option<Hash>,
}

/// The version to write, if one may be written now. A seed that came while the screen was too
/// small has no tiles yet, so it has nothing to write (TEA-5): the tiles of the larger screen are
/// the change that is saved.
pub fn unsaved(model: &Model) -> Option<Unsaved<'_>> {
    let (version, base) = model.store.pending()?;
    Some(Unsaved {
        version,
        base,
        state: model.board.snapshot()?,
    })
}

impl Unsaved<'_> {
    pub fn save(&self) -> Save {
        Save {
            version: self.version,
            text: self.state.text(),
            base: self.base,
        }
    }
}

/// The answers to the write are messages of the store: the parent gives them their address
/// (COMP-6), and the runtime only reports what the disk did.
impl Save {
    pub fn written(&self, hash: Hash) -> Msg {
        Msg::Store(store::Msg::Written {
            version: self.version,
            hash,
        })
    }

    /// The file holds `disk`, which is not the base: nothing was written (WRITE-10).
    pub fn conflict(self, disk: FileText) -> Msg {
        Msg::Store(store::Msg::Conflict {
            mine: self.text,
            disk,
        })
    }

    pub fn failed(&self, error: String) -> Msg {
        Msg::Store(store::Msg::WriteFailed {
            version: self.version,
            error,
        })
    }
}
