//! The keys of the router for the platform, alone.
use super::change_of;
use crate::core::app::{Cmd, Own, SafeCmd};

// WRITE-7, FAIL-7 (S76-2): the router names what the user loses when a command of the lane is not
// done at the exit; a command that only gives an answer is dropped there, with no name.
#[test]
fn the_router_names_what_a_command_of_the_lane_changes() {
    let write = |file| Cmd::Write {
        file,
        text: String::new().into(),
    };
    let load = Cmd::LoadState {
        root: "/keys".into(),
    };
    let followed = Cmd::Safe(SafeCmd::NoteFollowed {
        asked: "/keys/a.md".into(),
    });
    assert_eq!(change_of(&load), None);
    assert_eq!(
        change_of(&write(Own::State)),
        Some("the write of the state of zendo")
    );
    assert_eq!(
        change_of(&write(Own::Logs)),
        Some("the write of the undo history")
    );
    assert_eq!(change_of(&followed), Some("the write of a document"));
}
