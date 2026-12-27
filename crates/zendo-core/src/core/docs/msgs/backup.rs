//! The messages of the backup that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::Msg;
use crate::core::docs::storage;
use crate::core::shared::backup::Side;
use crate::core::shared::backup_io::Light;
use std::path::PathBuf;

impl Msg {
    /// The text of zendo `text` and a change of the file `path` from outside meet (WRITE-19).
    /// `chosen`: the file holds the version that the user chose before (S74-22).
    pub fn backup_keep(path: PathBuf, text: String, chosen: bool) -> Msg {
        Msg::Storage(storage::Msg::backup_keep(path, text, chosen))
    }

    /// A write of `path` met a backup that waits: its writes wait, and the backups look at the two
    /// files (WRITE-26).
    pub fn backup_look(path: PathBuf) -> Msg {
        Msg::Storage(storage::Msg::backup_look(path))
    }

    /// The answer of the user to the question that shows: a side, or later.
    pub fn backup_answer(side: Option<Side>) -> Msg {
        Msg::Storage(storage::Msg::backup_answer(side))
    }

    /// A change of the file `path` waits for the choice: the question comes again (S74-7).
    pub fn backup_show(path: PathBuf) -> Msg {
        Msg::Storage(storage::Msg::backup_show(path))
    }

    /// The list of the changes of the question that shows moves by `by` rows; it shows in `room`
    /// rows of the screen (WRITE-20, S77-1).
    pub fn backup_scroll(by: isize, room: usize) -> Msg {
        Msg::Storage(storage::Msg::backup_scroll(by, room))
    }

    /// The list moves by a page, `up` or down, in `room` rows of the screen (S77-3, S77-9).
    pub fn backup_page(up: bool, room: usize) -> Msg {
        Msg::Storage(storage::Msg::backup_page(up, room))
    }

    /// The user asks the agent `agent` to explain the lost changes of the question that shows
    /// (WRITE-20).
    pub fn backup_explain(agent: String) -> Msg {
        Msg::Storage(storage::Msg::backup_explain(agent))
    }

    /// The light model that asks for the explanations changed, as the root knows it (WRITE-20,
    /// NAMES-21).
    pub fn backup_light(light: Light) -> Msg {
        Msg::Storage(storage::Msg::backup_light(light))
    }
}
