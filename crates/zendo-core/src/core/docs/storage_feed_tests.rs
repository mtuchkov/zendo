//! What the storage group tells the root through the docs group, alone (COMP-4): the model of the
//! group and its messages, and the outs that it gives. A move and a held write that waited go to
//! the root as outs of the group, which name no type of the root (COMP-2, COMP-3).
use crate::core::docs::{Cmd, Docs, Msg, Out};
use crate::core::shared::file_op::{FileOp, Follow};
use crate::core::shared::writes_io::Cmd as WritesCmd;
use crate::core::times;
use std::path::{Path, PathBuf};

/// The path of a note of the tests.
fn note(name: &str) -> PathBuf {
    PathBuf::from("/r/docs/notes").join(name)
}

/// The core asks for the move of `old` to `new`.
fn asked(old: &Path, new: &Path) -> Msg {
    Msg::Moved {
        old: old.to_path_buf(),
        new: new.to_path_buf(),
        follow: Follow::Asked,
    }
}

/// The runtime did the move of `old` to `target` that the core asked for.
fn done(old: &Path, target: &Path) -> Msg {
    let op = FileOp::Move {
        old: old.to_path_buf(),
        target: target.to_path_buf(),
        done: None,
    };
    Msg::library_done(op, Ok(None))
}

/// The move of `old` to `target` among `outs`, as an out of the group that waited.
fn waited_move(outs: &[Out], old: &Path, target: &Path) -> bool {
    outs.iter().any(|out| {
        matches!(
            out,
            Out::Move(FileOp::Move { old: o, target: t, done: None }) if o == old && t == target
        )
    })
}

/// A docs group where the move of a to b waits for its answer, and the move of b to c for the
/// answer of the first (S76-35).
fn two_moves() -> (Docs, [PathBuf; 3]) {
    let mut d = Docs::default();
    let (a, b, c) = (note("a.md"), note("b.md"), note("c.md"));
    let first = d.update(asked(&a, &b), times::now());
    assert!(
        first.iter().any(|out| matches!(out, Out::MoveNow(_))),
        "the first move goes now: {first:?}"
    );
    let second = d.update(asked(&b, &c), times::now());
    assert!(
        !second
            .iter()
            .any(|out| matches!(out, Out::MoveNow(_) | Out::Move(_))),
        "the second move waits: {second:?}"
    );
    (d, [a, b, c])
}

// S76-35, COMP-3, COMP-4: the answer of the first move sends the move that waited for it, as an out
// of the group that the root sends after its own commands.
#[test]
fn a_move_that_waited_goes_to_the_root_as_an_out_of_the_group() {
    let (mut d, [a, b, c]) = two_moves();
    let outs = d.update(done(&a, &b), times::now());
    assert!(waited_move(&outs, &b, &c), "{outs:?}");
    assert!(d.moves_from(&b) && !d.moves_from(&a));
}

// B4B-82, B4B-93, COMP-3, COMP-4: a write to the name of a held move waits for the answer of that
// move, and then goes to the root as a held write of the group.
#[test]
fn a_held_write_goes_to_the_root_as_an_out_of_the_group() {
    let (mut d, [a, b, c]) = two_moves();
    let write = Msg::Write {
        path: c.clone(),
        body: "# C\n".into(),
        new: false,
    };
    let saved = d.update(write, times::now());
    let goes = |outs: &[Out]| {
        outs.iter().any(|out| {
            matches!(
                out,
                Out::HeldWrite(Cmd::Writes(WritesCmd::Write { path, .. })) if path == &c
            )
        })
    };
    assert!(
        !goes(&saved) && !saved.iter().any(|out| matches!(out, Out::Write(_))),
        "the write waits for the move to its name: {saved:?}"
    );
    let first = d.update(done(&a, &b), times::now());
    assert!(
        !goes(&first),
        "the write waits for the second move: {first:?}"
    );
    let second = d.update(done(&b, &c), times::now());
    assert!(goes(&second), "{second:?}");
}
