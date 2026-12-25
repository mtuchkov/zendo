//! The lane and the order of the commands of the library, which the docs group decides (ADR 0009,
//! COMP-3): base holds the commands as plain data.
use super::{library_in_order, library_with_root};
use crate::core::shared::library_io::Cmd;
use crate::core::shared::{Latest, Ticket};
use std::path::PathBuf;

fn ticket() -> Ticket {
    Latest::<()>::default().start().0
}

fn hash_note() -> Cmd {
    Cmd::HashNote {
        body: "x".to_string().into(),
    }
}

// ADR 0009, BUDGET-1: the folders of a question, a look at the disk, the hashes of the files and
// the changes of a worktree go with the commands of the root; a load, an open and the hash of a
// note go after them.
#[test]
fn the_library_names_the_commands_that_go_with_the_root() {
    let folders = Cmd::ListFolders {
        root: PathBuf::from("/r"),
        parent: "docs".into(),
    };
    let hashes = Cmd::HashFiles {
        ticket: ticket(),
        root: PathBuf::from("/r"),
        known: Vec::new(),
    };
    let load = Cmd::LoadNotes {
        ticket: ticket(),
        dir: PathBuf::from("/r/docs"),
        extra: Vec::new(),
        open: None,
    };
    assert!(library_with_root(&folders) && library_with_root(&hashes));
    assert!(!library_with_root(&load) && !library_with_root(&hash_note()));
}

// ADR 0009: only a load of the documents keeps its order among the commands of its kind: it reads
// after the writes that were asked for before it.
#[test]
fn only_a_load_keeps_its_order() {
    let load = Cmd::LoadNotes {
        ticket: ticket(),
        dir: PathBuf::from("/r/docs"),
        extra: Vec::new(),
        open: None,
    };
    assert!(library_in_order(&load));
    assert!(!library_in_order(&hash_note()));
}
