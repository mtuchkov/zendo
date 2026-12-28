//! The keys of the router for the platform, alone.
use super::{WRITES, change_of, effect, to_sources};
use crate::core::agent;
use crate::core::app::{BaseHash, Cmd, FileOp, Msg, Own, PasteInto, SafeCmd, Setting};
use crate::core::docs;
use crate::core::media::{self, attention};
use crate::core::screen::copies;
use crate::core::screen::look::{self, fonts};
use crate::core::screen::rekey::{self, KeyTarget};
use crate::core::shared::agent::ChatAsk as ChatCmd;
use crate::core::shared::disk::Look;
use crate::core::shared::tree::{Scan, Want};
use crate::core::shared::{Latest, library_io, tree_io};
use crate::core::shared::{backup_io, writes_io};
use crate::keys::{KeySeq, Pane};
use crate::runtime::Router;
use crate::runtime::platform::event_loop::Effect;
use crate::runtime::platform::route::Route;
use crate::runtime::platform::sources::Asked;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

/// A command of each arm of the key of the lane that only gives an answer: the exit drops it with
/// no name.
fn answers_only() -> Vec<Cmd> {
    let (ticket, _) = Latest::new(()).start();
    vec![
        Cmd::docs(library_io::Cmd::LoadNotes {
            ticket,
            dir: "/keys".into(),
            extra: Vec::new(),
            open: None,
        }),
        Cmd::LoadState {
            root: "/keys".into(),
        },
        Cmd::docs(tree_io::Cmd::LoadStructure {
            root: "/keys".into(),
        }),
        Cmd::ReadClipboard {
            into: PasteInto::Chat,
        },
        Cmd::agent(ChatCmd::DroppedFiles {
            text: String::new(),
        }),
    ]
}

/// A command of each arm of the key of the lane that writes a file, with its name.
fn writes() -> Vec<(Cmd, &'static str)> {
    let own = |file| Cmd::Write {
        file,
        text: String::new().into(),
    };
    let path = || PathBuf::from("/keys/a.md");
    vec![
        (own(Own::State), "the write of the state of zendo"),
        (own(Own::Logs), "the write of the undo history"),
        (write(&path(), "one", "", false), "the write of a document"),
        (
            Cmd::Safe(SafeCmd::NoteFollowed { asked: path() }),
            "the write of a document",
        ),
        (
            Cmd::docs(backup_io::Cmd::Look { path: path() }),
            "the choice of a version of a document",
        ),
        (
            Cmd::File(FileOp::Delete { path: path() }),
            "a file operation",
        ),
    ]
}

/// A command of each other arm of the key of the lane, with its name: the config, the signals of
/// the quit, and the fallback.
fn others() -> Vec<(Cmd, &'static str)> {
    let key = KeySeq::parse("alt-x").expect("a key");
    let target = KeyTarget {
        pane: Pane::Read,
        action: "ask",
        key,
    };
    let keys = rekey::Cmd::Write {
        config: "/keys/config.toml".into(),
        target,
        keys: vec![key],
        word: "ask".into(),
    };
    let setting = Cmd::SetConfig {
        config: "/keys/config.toml".into(),
        layers: Default::default(),
        setting: Setting::TipsOff,
    };
    let stop = agent::Cmd::Stop {
        pgid: 7,
        force: false,
        label: "sleep".into(),
    };
    vec![
        (setting, "the write of the config"),
        (
            Cmd::Rekey {
                ask: keys,
                layers: None,
            },
            "the write of the config",
        ),
        (Cmd::agent(stop), "the signals of the quit"),
        (
            Cmd::agent(agent::Cmd::Log(vec!["start".into()])),
            "the signals of the quit",
        ),
        (Cmd::Copies(copies::Cmd::Copy("text".into())), "a command"),
    ]
}

// WRITE-7, FAIL-7 (S76-2): each arm of the key of the lane: a command that only gives an answer
// has no name, and each other command names what the user loses when it is not done at the exit.
#[test]
fn the_router_names_what_a_command_of_the_lane_changes() {
    for command in answers_only() {
        assert_eq!(change_of(&command), None, "{command:?}");
    }
    for (command, name) in writes().into_iter().chain(others()) {
        assert_eq!(change_of(&command), Some(name), "{command:?}");
    }
}

// WRITE-7: the quit waits for the writes in order of user data and of zendo, not for the signals and
// the log of the agent or another command, which keep the time limit of the end of the exit.
#[test]
fn the_quit_waits_for_the_writes_in_order_and_not_for_the_agent() {
    for (command, _) in writes().into_iter().chain(others().into_iter().take(2)) {
        assert!(Router::awaited(&command), "{command:?}");
    }
    for (command, _) in others().into_iter().skip(2) {
        assert!(!Router::awaited(&command), "{command:?}");
    }
    for command in answers_only() {
        assert!(!Router::awaited(&command), "{command:?}");
    }
}

// FAIL-6, B4B-173, DOC-36: a write that the lane held behind a command that did not end never ran:
// the router names its file for the words of the exit, for a write of a document and for the
// save of a large document, so that the words do not claim a backup for it.
#[test]
fn the_router_names_the_file_of_a_write_held_in_the_lane() {
    use crate::core::shared::large_draft::Draft;
    use crate::core::shared::large_read::{self, Scan};
    let path = PathBuf::from("/keys/big.log");
    let (ticket, _) = Latest::new(()).start();
    let save = Cmd::docs(large_read::Cmd::Save {
        doc: 1,
        ticket,
        path: path.clone(),
        draft: Box::new(Draft::new(&Scan::default())),
    });
    assert_eq!(Router::unsent_of(&save), Some(&path));
    let note = write(&PathBuf::from("/keys/a.md"), "one", "", false);
    assert_eq!(Router::unsent_of(&note), Some(&PathBuf::from("/keys/a.md")));
    for (command, _) in others() {
        assert_eq!(Router::unsent_of(&command), None, "{command:?}");
    }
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
