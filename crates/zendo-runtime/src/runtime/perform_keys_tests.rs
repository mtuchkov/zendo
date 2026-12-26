//! The keys of the router for the platform, alone.
use super::{WRITES, change_of, effect, to_sources};
use crate::core::app::{BaseHash, Cmd, Msg, Own, SafeCmd};
use crate::core::docs;
use crate::core::media::{self, attention};
use crate::core::screen::copies;
use crate::core::screen::look::{self, fonts};
use crate::core::shared::disk::Look;
use crate::core::shared::tree::{Scan, Want};
use crate::core::shared::{backup_io, writes_io};
use crate::core::shared::{library_io, tree_io};
use crate::runtime::platform::sources::Asked;
use crate::runtime::platform::terminal::Effect;
use std::ops::ControlFlow;
use std::path::Path;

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

// SUB-3, TICKET-1, PILLAR-18: the router gives a look at the disk and a scan of the tree that the
// core asked for to the sources, which tell each in the sequence of their facts; each other
// command goes on.
#[test]
fn the_router_gives_the_looks_and_the_scans_to_the_sources() {
    let look = Look::default();
    let scan = Scan {
        root: "/keys".into(),
        want: Want::Text { worktree: None },
        notes: None,
        named: Vec::new(),
    };
    let asked = to_sources(Cmd::docs(library_io::Cmd::LookAtDisk(look.clone())));
    assert!(matches!(asked, ControlFlow::Break(Asked::Look(l)) if l == look));
    let asked = to_sources(Cmd::docs(tree_io::Cmd::ScanTree(scan.clone())));
    assert!(matches!(asked, ControlFlow::Break(Asked::Scan(s)) if s == scan));
    let load = Cmd::LoadState {
        root: "/keys".into(),
    };
    assert!(matches!(
        to_sources(load),
        ControlFlow::Continue(Cmd::LoadState { .. })
    ));
}

// FONT-35, ATTN-12, ASYNC-2, PILLAR-18: the router names what the loop does itself with a command:
// the bytes of an escape sequence, the bell, the bytes of a copy before the copy goes on, nothing
// for another command of the look or the sound; the executor runs each other command.
#[test]
fn the_router_names_the_effects_of_the_loop() {
    let escape = Cmd::Safe(SafeCmd::Look(look::SafeCmd::Fonts(fonts::SafeCmd::Escape(
        "\x1b[1m".into(),
    ))));
    assert!(matches!(effect(escape), Effect::Bytes(bytes) if bytes == b"\x1b[1m"));
    let ring = Cmd::Safe(SafeCmd::Sound(media::SafeCmd::Attention(
        attention::SafeCmd::Ring,
    )));
    assert!(matches!(effect(ring), Effect::Ring));
    let copy = Cmd::Copies(copies::Cmd::Copy("hello world".into()));
    assert!(matches!(
        effect(copy),
        Effect::Copy(bytes, Cmd::Copies(copies::Cmd::Copy(text)))
            if bytes == b"\x1b]52;c;aGVsbG8gd29ybGQ=\x07" && text == "hello world"
    ));
    let load = Cmd::LoadState {
        root: "/keys".into(),
    };
    assert!(matches!(effect(load), Effect::Run(Cmd::LoadState { .. })));
}

/// A write of `body` to `path` that the core built on the file with the text `base`; `queued`:
/// built on the body of the write before it.
fn write(path: &Path, body: &str, base: &str, queued: bool) -> Cmd {
    Cmd::docs(writes_io::Cmd::Write {
        path: path.to_path_buf(),
        body: body.into(),
        base: Some(BaseHash::of(base)),
        queued,
        new: false,
    })
}

// WRITE-1, WRITE-29: the router gives the writer each write of a document and each command of a
// backup, in the queue of its path; any other command does not go to the writer.
#[test]
fn the_router_gives_the_writer_the_writes_and_the_commands_of_a_backup() {
    let path = Path::new("/keys/a.md");
    let note = write(path, "one", "", false);
    let backup = Cmd::docs(backup_io::Cmd::Look { path: path.into() });
    let load = Cmd::LoadState {
        root: "/keys".into(),
    };
    assert!((WRITES.goes)(&note) && (WRITES.goes)(&backup));
    assert!(!(WRITES.goes)(&load));
    assert_eq!((WRITES.queue)(&note), Some(&path.to_path_buf()));
    assert_eq!((WRITES.queue)(&backup), Some(&path.to_path_buf()));
    assert_eq!((WRITES.write)(&note), Some(&path.to_path_buf()));
    assert_eq!((WRITES.write)(&backup), None, "a backup is no request");
}

// WRITE-2, WRITE-10 (S71-13): a request built on the body of the one that waits takes the base of
// that one; a request built on a change from outside keeps its own base.
#[test]
fn a_replacing_write_takes_the_base_that_the_core_built_it_on() {
    let path = Path::new("/keys/b.md");
    let base_of = |command: Cmd| match command {
        Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { base, body, .. })) => {
            (base, body.to_string())
        }
        other => panic!("not a write: {other:?}"),
    };
    let queued = (WRITES.replace)(
        write(path, "two", "one", false),
        write(path, "three", "two", true),
    );
    assert_eq!(base_of(queued), (Some(BaseHash::of("one")), "three".into()));
    let merged = (WRITES.replace)(
        write(path, "two", "one", false),
        write(path, "three", "outside", false),
    );
    assert_eq!(
        base_of(merged),
        (Some(BaseHash::of("outside")), "three".into())
    );
}

// WRITE-26, COMMAND-7: a write that met a backup that waits, or that told no result, did not
// write the file: the question that waits for it gets the failure.
#[test]
fn the_router_tells_the_writer_why_a_write_did_not_write_the_file() {
    let path = Path::new("/keys/c.md");
    let told = |news: writes_io::News| vec![Msg::docs(news)];
    let written = told(writes_io::News::Written {
        path: path.into(),
        result: Ok("c".into()),
    });
    let refused = told(writes_io::News::Written {
        path: path.into(),
        result: Err("c.md: no room".into()),
    });
    let waits = told(writes_io::News::Waits { path: path.into() });
    assert_eq!((WRITES.failure)(path, &written), None);
    assert_eq!(
        (WRITES.failure)(path, &refused).as_deref(),
        Some("c.md: no room")
    );
    assert_eq!(
        (WRITES.failure)(path, &waits).as_deref(),
        Some("c.md: c.md~~ waits for a choice")
    );
    assert_eq!(
        (WRITES.failure)(path, &[]).as_deref(),
        Some("c.md: the file changed outside zendo")
    );
}
