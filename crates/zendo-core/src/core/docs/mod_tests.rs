//! The docs group without the root (COMP-4, COMP-7).
use super::{Docs, Msg, News, Out};
use crate::core::docs::editing;
use crate::core::docs::editing::editor::{Annotated, DocumentChange, read};
use crate::core::docs::editing::large::Cmd as LargeCmd;
use crate::core::docs::editing::{editor, work};
use crate::core::docs::navigation;
use crate::core::docs::navigation::find::FindItem;
use crate::core::docs::navigation::library::{Msg as FilesMsg, Out as Effect};
use crate::core::docs::navigation::{find, library, tree as core_tree};
use crate::core::docs::storage::{self, conflicts, logs, writes};
use crate::core::docs::{EditorPlain, FindPlain, LibraryPlain, TreePlain, WorkPlain};
use crate::core::shared::disk::{Seen, Stamp, StructureNow};
use crate::core::shared::edit_mode::Mode;
use crate::core::shared::field_msg::{FieldAt, FieldMsg};
use crate::core::shared::file_op::Follow;
use crate::core::shared::find_grep;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::shared::tree as docs_tree;
use crate::core::shared::writes_io;
use crate::core::shared::{BaseHash, Ticket, Visible};
use crate::core::times;
use crate::core::{docs, shared as core_shared};
use crate::text::editor::SPARE_FROM;
use crate::text::field::Typed;
use crate::text::ink::Ink;
use crate::text::loglet::Loglet;
use crate::text::markdown::Annotation;
use crate::text::windows::LineIndex;
use crate::text::{ink, markdown, ot, shared as text_shared, windows};
use std::path::{Path, PathBuf};
use std::slice;
use std::time::{Duration, SystemTime};
use zendo_test_support::testing;
use zendo_test_support::testing::files;

/// The message of the library, through the navigation group.
fn to_library(msg: FilesMsg) -> Msg {
    Msg::Navigation(navigation::Msg::Library(msg))
}

/// The message of the file tree, through the navigation group.
fn to_tree(msg: core_tree::Msg) -> Msg {
    Msg::Navigation(navigation::Msg::Tree(msg))
}

/// The message of the find panel, through the navigation group.
fn to_find(msg: find::Msg) -> Msg {
    Msg::Navigation(navigation::Msg::Find(msg))
}

fn note(path: &str, body: &str) -> Note {
    Note::of(Path::new(path), body.to_string(), testing::clock().1)
}

/// The ticket of the load that the library asked for.
fn load(d: &mut Docs) -> Ticket {
    let outs = d.update(to_library(FilesMsg::Reload), times::now());
    outs.into_iter()
        .find_map(|o| {
            if let Out::Do(docs::Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) = o {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("a load")
}

// COMP-7, TICKET-1: the group tells the library which documents wait for a write, so a
// load keeps the text of the model for them; an older load changes nothing.
#[test]
fn a_load_keeps_the_text_that_waits_for_its_write() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let first = load(&mut d);
    let out = d.update(
        to_library(FilesMsg::Loaded {
            ticket: first,
            notes: vec![note("/r/docs/notes/a.md", "mine")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert!(matches!(&out[..], [Out::Library(Effect::Loaded)]));
    // The storage group tells the library that the write of the path waits.
    d.storage_update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: path.clone(),
            text: "mine".into(),
            known: None,
        }),
        times::now(),
    );
    let second = load(&mut d);
    let old = d.update(
        to_library(FilesMsg::Loaded {
            ticket: first,
            notes: vec![],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert!(old.is_empty(), "an older load");
    d.update(
        to_library(FilesMsg::Loaded {
            ticket: second,
            notes: vec![note("/r/docs/notes/a.md", "disk")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert_eq!(
        d.navigation.notes()[0].body(),
        "mine",
        "the write of the model waits"
    );
}

// COMP-7, FILES-13: a file that moved takes its writes that wait with it.
#[test]
fn a_moved_file_takes_its_waiting_writes() {
    let mut d = Docs::default();
    let (old, new) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    d.update(
        Msg::Write {
            path: old.clone(),
            body: "mine".into(),
            new: false,
        },
        times::now(),
    );
    d.update(
        Msg::Moved {
            old: old.clone(),
            new: new.clone(),
            follow: Follow::Now,
        },
        times::now(),
    );
    assert!(d.storage.write_waits(&new) && !d.storage.write_waits(&old));
}

// COMP-7, UNDO-13, WRITE-12: a change outside while a write waits merges, and the editor that
// writes the document takes the merged text.
#[test]
fn a_change_outside_reaches_the_editor() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::StartOn {
            text: "one\nmine".into(),
            path: path.clone(),
        })),
        times::now(),
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::Mode(Mode::Write))),
        times::now(),
    );
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "one\n")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    d.update(
        Msg::Write {
            path: path.clone(),
            body: "one\nmine\n".into(),
            new: false,
        },
        times::now(),
    );
    let out = d.update(
        Msg::News(News::Writes(writes::News::Outside {
            path: path.clone(),
            disk: "theirs\n\none\n".into(),
        })),
        times::now(),
    );
    assert!(matches!(&out[..], [Out::Write(_)]), "{out:?}");
    assert!(d.edit_text().contains("theirs"), "{}", d.edit_text());
}

// COMP-5: the date of today reaches the library, for the notes of today.
#[test]
fn the_date_of_today_reaches_the_library() {
    let mut d = Docs::default();
    let day = chrono::NaiveDate::from_ymd_opt(2030, 1, 2).expect("a date");
    d.update(to_library(FilesMsg::Today), times::noon(day));
    assert_eq!(d.navigation.today(), day);
}

// WRITE-13, WRITE-2 (S71-8, S71-13): the base of a write is the text of the file with its new
// lines at the end; the next write is built on the one that waits, and says so.
#[test]
fn a_write_holds_the_whole_text_of_its_file() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "a\n\n")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    let first = d.update(
        Msg::Write {
            path: path.clone(),
            body: "a b\n".into(),
            new: false,
        },
        times::now(),
    );
    assert!(
        matches!(&first[..], [Out::Write(super::Cmd::Writes(writes_io::Cmd::Write { base: Some(base), queued: false, .. }))] if *base == BaseHash::of("a\n\n")),
        "{first:?}"
    );
    let second = d.update(
        Msg::Write {
            path: path.clone(),
            body: "a b c\n".into(),
            new: false,
        },
        times::now(),
    );
    assert!(
        matches!(&second[..], [Out::Write(super::Cmd::Writes(writes_io::Cmd::Write { base: Some(base), queued: true, .. }))] if *base == BaseHash::of("a b\n")),
        "{second:?}"
    );
}

// WRITE-13, S76-27, NOTE-35: a save takes its base from the first of its names that the library
// knows: while the move of a.md to b.md waits for its answer, the library has the note under
// b.md, and a new note that took a.md is another note, so the save of a.md goes on b.md.
#[test]
fn a_save_under_a_held_move_takes_the_text_of_the_new_name() {
    let mut d = Docs::default();
    let (a, b) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    let moved = Msg::Moved {
        old: a.clone(),
        new: b.clone(),
        follow: Follow::Asked,
    };
    d.update(moved, times::now());
    let ticket = load(&mut d);
    let notes = vec![
        note("/r/docs/notes/b.md", "moved\n"),
        note("/r/docs/notes/a.md", "other\n"),
    ];
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes,
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    let outs = d.update(
        Msg::Write {
            path: a.clone(),
            body: "mine\n".into(),
            new: false,
        },
        times::now(),
    );
    let base = outs.iter().find_map(|o| match o {
        Out::Write(super::Cmd::Writes(writes_io::Cmd::Write { base, .. })) => Some(base.clone()),
        _ => None,
    });
    assert_eq!(base, Some(Some(BaseHash::of("moved\n"))), "{outs:?}");
}

// WRITE-2, WRITE-10 (S71-13, S71-22, c10): the merge of a change from outside is built on the
// file from outside, not on the write that waits: its write says so, also while a write waits.
#[test]
fn the_merge_of_a_change_from_outside_keeps_its_base() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::StartOn {
            text: "one\nmine".into(),
            path: path.clone(),
        })),
        times::now(),
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::Mode(Mode::Write))),
        times::now(),
    );
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "one\n")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    d.update(
        Msg::Write {
            path: path.clone(),
            body: "one\nmine\n".into(),
            new: false,
        },
        times::now(),
    );
    let waits = d.update(
        Msg::Write {
            path: path.clone(),
            body: "one\nmine two\n".into(),
            new: false,
        },
        times::now(),
    );
    assert!(
        matches!(
            &waits[..],
            [Out::Write(super::Cmd::Writes(writes_io::Cmd::Write {
                queued: true,
                ..
            }))]
        ),
        "{waits:?}"
    );
    let out = d.update(
        Msg::News(News::Writes(writes::News::Outside {
            path: path.clone(),
            disk: "theirs\n\none\n".into(),
        })),
        times::now(),
    );
    assert!(
        matches!(&out[..], [Out::Write(super::Cmd::Writes(writes_io::Cmd::Write { base: Some(base), queued: false, .. }))] if *base == BaseHash::of("theirs\n\none\n")),
        "{out:?}"
    );
}

// WRITE-12, COMP-7: a change from outside that merges into the text that waits gives the library
// the merged text, the text that the write sends: the library knows the file as it will be.
#[test]
fn the_merge_of_a_change_from_outside_reaches_the_library() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::StartOn {
            text: "one\nmine".into(),
            path: path.clone(),
        })),
        times::now(),
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::Mode(Mode::Write))),
        times::now(),
    );
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "one\n")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    for body in ["one\nmine\n", "one\nmine two\n"] {
        let write = Msg::Write {
            path: path.clone(),
            body: body.into(),
            new: false,
        };
        d.update(write, times::now());
    }
    let out = d.update(
        Msg::News(News::Writes(writes::News::Outside {
            path: path.clone(),
            disk: "theirs\n\none\n".into(),
        })),
        times::now(),
    );
    let Some(merged) = out.iter().find_map(|o| match o {
        Out::Write(super::Cmd::Writes(writes_io::Cmd::Write { body, .. })) => {
            Some(body.to_string())
        }
        _ => None,
    }) else {
        panic!("the merge writes: {out:?}")
    };
    assert_ne!(
        merged, "one\nmine two\n",
        "the change from outside is in the text"
    );
    assert_eq!(d.body_of(&path), Some(merged.as_str()));
}

// TICKET-1, COMP-3, WRITE-23: the backups of a look reach the conflicts only from a look that the
// library takes: an older look after a newer one tells them nothing, and a newer one does.
#[test]
fn an_older_look_gives_the_conflicts_no_backups() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let stamp = |bytes: u64| Stamp {
        file: None,
        backup: Some((SystemTime::UNIX_EPOCH, bytes)),
    };
    let look = |d: &mut Docs, number: u64, bytes: u64| {
        let seen = Seen {
            number,
            backups: [(path.clone(), stamp(bytes))].into(),
            ..Default::default()
        };
        let outs = d.update(to_library(FilesMsg::Seen(Box::new(seen))), times::now());
        outs.iter().any(|o| matches!(o, Out::Do(super::Cmd::Conflicts(conflicts::Cmd::Look { path: p })) if *p == path))
    };
    assert!(
        look(&mut d, 2, 1),
        "a look that the library takes asks about its backup"
    );
    assert!(!look(&mut d, 1, 2), "an older look asks about nothing");
    assert!(
        look(&mut d, 3, 2),
        "the newer look still sees the change of the backup"
    );
}

// WRITE-24 (S73-6, S73-11 L12): a load that meets an own write that waits gives no busy read: the
// end of that write, when its backup goes, is no change of the notes.
#[test]
fn an_own_write_is_no_busy_read() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let at = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(10));
    let changed = |d: &mut Docs, backups: &[&PathBuf]| {
        let seen = Seen {
            notes: (1, at),
            backups: backups
                .iter()
                .map(|p| ((*p).clone(), Default::default()))
                .collect(),
            ..Default::default()
        };
        let outs = d.update(to_library(FilesMsg::Seen(Box::new(seen))), times::now());
        outs.iter()
            .any(|o| matches!(o, Out::Library(Effect::Seen(c)) if c.notes))
    };
    assert!(!changed(&mut d, &[]), "the first look");
    d.update(
        Msg::Write {
            path: path.clone(),
            body: "mine".into(),
            new: false,
        },
        times::now(),
    );
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "disk")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert!(!changed(&mut d, &[&path]), "the own write runs");
    assert!(!changed(&mut d, &[]), "its backup went: no change");
}

// WRITE-31 (S75-12, X17): the loads of the writes of a path go when no write of the path waits
// any more: after the last write ends, and after a failure.
#[test]
fn the_loads_of_the_writes_go_with_the_writes() {
    let mut d = Docs::default();
    let (a, b) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    let _ = load(&mut d);
    for text in ["one\n", "two\n"] {
        d.update(
            Msg::Write {
                path: a.clone(),
                body: text.into(),
                new: false,
            },
            times::now(),
        );
    }
    d.update(
        Msg::Write {
            path: b.clone(),
            body: "b\n".into(),
            new: false,
        },
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: a.clone(),
                result: Ok("one\n".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    assert!(!d.storage.loads_empty(), "a write of a.md still waits");
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: a,
                result: Ok("two\n".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: b.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended { path: b, done: 1 },
        ))),
        times::now(),
    );
    assert!(d.storage.loads_empty());
}

/// A load of no note, with the files `gone` and `busy`, as the newest load.
fn load_with(d: &mut Docs, gone: Vec<PathBuf>, busy: Vec<PathBuf>) -> Vec<Out> {
    let ticket = load(d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![],
            gone,
            waiting: vec![],
            busy,
            held: None,
        }),
        times::now(),
    )
}

/// Whether each text of a failed write is marked as of a file that is gone.
fn gone_marks(d: &Docs) -> Vec<bool> {
    d.storage.unsaved_marks()
}

// WRITE-7 (S76-22): only a load that names the file of a failed write as gone finds it gone: a
// busy or unreadable file is there.
#[test]
fn a_busy_file_of_a_failed_write_is_not_gone() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.storage.update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: path.clone(),
            text: "mine\n".into(),
            known: Some("old\n".into()),
        }),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: path.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended {
                path: path.clone(),
                done: 1,
            },
        ))),
        times::now(),
    );
    load_with(&mut d, vec![], vec![path.clone()]);
    assert_eq!(gone_marks(&d), [false]);
    load_with(&mut d, vec![], vec![]);
    assert_eq!(
        gone_marks(&d),
        [false],
        "S76-22: a file that the load could not read is there"
    );
    load_with(&mut d, vec![path.clone()], vec![]);
    assert_eq!(
        gone_marks(&d),
        [true],
        "a file that the load names as gone is gone"
    );
}

// WRITE-7 (S76-22): a new note whose first write failed never had a file: a load that does not list
// it finds nothing deleted.
#[test]
fn a_new_note_of_a_failed_write_is_not_gone() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/fresh.md");
    d.storage.update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: path.clone(),
            text: "# Fresh\n".into(),
            known: None,
        }),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: path.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended { path, done: 1 },
        ))),
        times::now(),
    );
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert_eq!(d.storage.unsaved_marks(), [false]);
}

/// The writes that the outs ask the runtime for.
fn writes_in(outs: &[Out]) -> usize {
    outs.iter()
        .filter(|out| matches!(out, Out::Write(_)))
        .count()
}

// WRITE-2, WRITE-7 (S76-25): each write that the docs group asks for is a request that the writes
// count, at each place that starts one: a save, a merge of a change from outside, the text of a
// choice and the write of a backup that went with no choice.
#[test]
fn each_write_that_starts_is_counted() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let mut asked = 0;
    asked += writes_in(&d.update(
        Msg::Write {
            path: path.clone(),
            body: "a\nb\nc\n".into(),
            new: false,
        },
        times::now(),
    ));
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: path.clone(),
                result: Ok("a\nb\nc\n".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended {
                path: path.clone(),
                done: 1,
            },
        ))),
        times::now(),
    );
    asked += writes_in(&d.update(
        Msg::Write {
            path: path.clone(),
            body: "a mine\nb\nc\n".into(),
            new: false,
        },
        times::now(),
    ));
    asked += writes_in(&d.update(
        Msg::News(News::Writes(writes::News::Outside {
            path: path.clone(),
            disk: "a\nb\nc theirs\n".into(),
        })),
        times::now(),
    ));
    assert_eq!(asked, 3, "a save, a save, and the merge");
    assert_eq!(d.storage.sent_of(&path), 3, "each write is counted once");
}

/// The places in the code of the core, but its unit tests, that build the variant `kind` of the
/// type `ty`, each file with its count: a tuple variant (`Out::Write(..)`) with `call`, else a
/// variant with fields (`Cmd::LoadNotes { .. }`). A match on the variant builds nothing; the places
/// in `vec!` count too.
fn built(ty: &str, kind: &str, call: bool) -> Vec<(String, usize)> {
    use syn::punctuated::Punctuated;
    use syn::visit::{self, Visit};
    struct Builds<'a>(&'a str, &'a str, bool, usize);
    impl Builds<'_> {
        fn names(&self, path: &syn::Path) -> bool {
            let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
            match names.as_slice() {
                [.., ty, kind] => ty.ends_with(self.0) && kind == self.1,
                _ => false,
            }
        }
    }
    impl<'ast> Visit<'ast> for Builds<'_> {
        fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
            if let syn::Expr::Path(p) = &*call.func {
                self.3 += usize::from(self.2 && self.names(&p.path));
            }
            visit::visit_expr_call(self, call);
        }
        fn visit_expr_struct(&mut self, made: &'ast syn::ExprStruct) {
            // `S { .. }` with no base is a pattern, as in `matches!`.
            let pattern = made.dot2_token.is_some() && made.rest.is_none();
            self.3 += usize::from(!self.2 && !pattern && self.names(&made.path));
            visit::visit_expr_struct(self, made);
        }
        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            let parse = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
            let vec = mac.path.is_ident("vec");
            if let Some(exprs) = vec.then(|| mac.parse_body_with(parse).ok()).flatten() {
                exprs.iter().for_each(|expr| self.visit_expr(expr));
            }
        }
    }
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core");
    let mut found = Vec::new();
    let mut dirs = vec![core.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in files::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let name = path.to_string_lossy().into_owned();
            if files::is_dir(&path) {
                dirs.push(path);
            } else if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
                let file = syn::parse_file(&files::read_to_string(&path).unwrap()).unwrap();
                let mut builds = Builds(ty, kind, call, 0);
                builds.visit_file(&file);
                let rel = path.strip_prefix(&core).unwrap().display().to_string();
                found.extend((builds.3 > 0).then_some((rel, builds.3)));
            }
        }
    }
    found.sort();
    found
}

// WRITE-2 (S76-25): the storage group of the docs group builds each write for the runtime in one
// place, which counts it, and the docs group gives it to the root as its out; no other code of
// the core builds one. Each file of the core is read, so that a new place cannot hide.
#[test]
fn each_write_is_built_in_one_place() {
    let place = |file: &str, n| (file.to_string(), n);
    assert_eq!(
        built("Out", "Write", true),
        [
            place("docs/storage/saves.rs", 1),
            place("docs/storage_feed.rs", 1)
        ]
    );
    // S76-22: each load too, by the writes of the storage group, so that each looks at the files
    // of failed writes.
    assert_eq!(
        built("Cmd", "LoadNotes", false),
        [place("docs/storage/writes/ends.rs", 1)]
    );
}

// WRITE-31, S75-4: a write that ends while the load from before it waits makes the documents load
// again once, and then the writes take the news at once: the write runs no more. Without the load,
// the test fails here and does not loop.
#[test]
fn a_write_done_before_a_waiting_load_loads_again_once_and_ends() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    load(&mut d);
    let write = Msg::Write {
        path: path.clone(),
        body: "mine\n".into(),
        new: false,
    };
    d.update(write, times::now());
    let done = News::Writes(writes::News::Written {
        path: path.clone(),
        result: Ok("mine\n".into()),
        request: 0,
    });
    let outs = d.update(Msg::News(done), times::now());
    let loads = outs.iter().filter(|o| {
        matches!(
            o,
            Out::Do(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )
    });
    assert_eq!(loads.count(), 1, "the documents load again: {outs:?}");
    assert!(
        d.storage.writes_running().is_empty(),
        "the writes took the news: {:?}",
        d.storage.writes_running()
    );
}

/// The write of `body` to `path`, through the editors and the storage group.
fn write_text(d: &mut Docs, path: &Path, body: &str) {
    let write = Msg::Write {
        path: path.to_path_buf(),
        body: body.into(),
        new: false,
    };
    d.update(write, times::now());
}

/// The news that the runtime wrote `text` to `path`.
fn written_news(path: &Path, text: &str) -> Msg {
    Msg::News(News::Writes(writes::News::Written {
        path: path.to_path_buf(),
        result: Ok(text.into()),
        request: 0,
    }))
}

/// The loads of the documents that `outs` ask for.
fn loads_in(outs: &[Out]) -> usize {
    let load = |o: &&Out| {
        matches!(
            o,
            Out::Do(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )
    };
    outs.iter().filter(load).count()
}

// WRITE-13, WRITE-31 (S75-4, S75-12), COMP-3: a cascade whose outs start nested updates of the
// library and of the storage group ends with each kept copy equal to its owner: the storage group
// keeps whether the load of the library waits, and the library keeps the paths whose write waits.
#[test]
fn the_kept_facts_equal_their_owners_after_a_nested_cascade() {
    let mut d = Docs::default();
    let notes = PathBuf::from("/r/docs/notes");
    let (a, b, c) = (notes.join("a.md"), notes.join("b.md"), notes.join("c.md"));
    load(&mut d);
    write_text(&mut d, &a, "a-mine\n");
    // The write is done while the load that waited at its ask waits: the documents load again,
    // a nested change of the load of the library, and the writes take the news, a nested change
    // of the paths whose write waits.
    let outs = d.update(written_news(&a, "a-mine\n"), times::now());
    assert_eq!(loads_in(&outs), 1, "{outs:?}");
    assert!(
        d.storage.writes_running().is_empty(),
        "the write of a.md ended"
    );
    // The storage group keeps that a load waits: a write asked now is from before it.
    write_text(&mut d, &b, "b-mine\n");
    let outs = d.update(written_news(&b, "b-mine\n"), times::now());
    assert_eq!(
        loads_in(&outs),
        1,
        "the load is from before the write: {outs:?}"
    );
    // The library keeps the paths whose write waits: the load leaves out only c.md.
    write_text(&mut d, &c, "c-mine\n");
    assert_eq!(d.storage.writes_running(), slice::from_ref(&c));
    let ticket = d.waiting_load().expect("a load waits");
    let disk = |path: &Path| Note::of(path, "disk".to_string(), testing::clock().1);
    let loaded = library_io::News::Loaded {
        ticket,
        notes: vec![disk(&a), disk(&b), disk(&c)],
        gone: vec![],
        busy: vec![],
    };
    d.update(Msg::News(News::Library(loaded)), times::now());
    let bodies: Vec<Option<&str>> = [&a, &b, &c].map(|p| d.navigation.body_of(p)).into();
    assert_eq!(bodies, [Some("disk"), Some("disk"), Some("c-mine\n")]);
    // No load waits now, as the storage group keeps it: a write asked now loads nothing again.
    assert_eq!(d.waiting_load(), None);
    write_text(&mut d, &c, "c-more\n");
    let outs = d.update(written_news(&c, "c-more\n"), times::now());
    assert_eq!(loads_in(&outs), 0, "no load waited at the write: {outs:?}");
}

// WRITE-7 (S76-22): a load looks whether the files of failed writes are there, so that its answer
// can name them as gone.
#[test]
fn a_load_looks_at_the_files_of_failed_writes() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.storage.update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: path.clone(),
            text: "mine\n".into(),
            known: Some("old\n".into()),
        }),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: path.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended {
                path: path.clone(),
                done: 0,
            },
        ))),
        times::now(),
    );
    let outs = d.update(to_library(FilesMsg::Reload), times::now());
    let extra = outs
        .into_iter()
        .find_map(|o| {
            if let Out::Do(super::Cmd::Library(library::Cmd::LoadNotes { extra, .. })) = o {
                Some(extra)
            } else {
                None
            }
        })
        .expect("a load");
    assert_eq!(extra, [path]);
}

// WRITE-7, FAIL-6 (S76-28): a load that could not look at the file of a failed write neither
// sets nor clears its mark: a file that a load found gone stays gone until a load finds it.
#[test]
fn a_load_that_cannot_look_keeps_the_mark_of_a_failed_write() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/other/c.md");
    d.storage.update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: path.clone(),
            text: "mine\n".into(),
            known: Some("old\n".into()),
        }),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: path.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended {
                path: path.clone(),
                done: 1,
            },
        ))),
        times::now(),
    );
    load_with(&mut d, vec![path.clone()], vec![]);
    assert_eq!(gone_marks(&d), [true]);
    load_with(&mut d, vec![], vec![]);
    assert_eq!(
        gone_marks(&d),
        [true],
        "a load that could not look keeps the mark"
    );
    load_with(&mut d, vec![], vec![path.clone()]);
    assert_eq!(
        gone_marks(&d),
        [false],
        "a file that another zendo writes is there"
    );
    load_with(&mut d, vec![path.clone()], vec![]);
    let ticket = load(&mut d);
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes: vec![note("/r/docs/other/c.md", "theirs\n")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert_eq!(
        gone_marks(&d),
        [false],
        "a load that found the file clears it"
    );
}

// WRITE-31 (S75-14): while writes of a path overlap, each written text ends the writes asked before
// it: 500 saves of a path keep only the writes from the last written text on.
#[test]
fn a_written_text_ends_the_writes_asked_before_it() {
    let mut d = Docs::default();
    let a = PathBuf::from("/r/docs/notes/a.md");
    let _ = load(&mut d);
    let text = |n: usize| format!("save {n}\n");
    for n in 0..500 {
        d.update(
            Msg::Write {
                path: a.clone(),
                body: text(n).into(),
                new: false,
            },
            times::now(),
        );
    }
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: a.clone(),
                result: Ok(text(498).into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    assert_eq!(
        d.storage.loads_of(&a),
        2,
        "the written text and the one after it stay"
    );
}

/// The documents of the load `ticket` with no write that waits and no busy read.
fn loaded_msg(ticket: Ticket, notes: Vec<Note>, gone: Vec<PathBuf>) -> Msg {
    to_library(FilesMsg::Loaded {
        ticket,
        notes,
        gone,
        waiting: vec![],
        busy: vec![],
        held: None,
    })
}

// WRITE-7, TICKET-1 (S76-17, B4A-5): only the newest load marks the file of a failed write: an
// older load that found the file changes no mark, and a newer one that could not look at it keeps
// the mark that it had.
#[test]
fn only_the_newest_load_marks_the_file_of_a_failed_write() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.storage.update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: path.clone(),
            text: "mine\n".into(),
            known: Some("old\n".into()),
        }),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: path.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended {
                path: path.clone(),
                done: 1,
            },
        ))),
        times::now(),
    );
    let ticket = load(&mut d);
    d.update(loaded_msg(ticket, vec![], vec![path.clone()]), times::now());
    assert_eq!(d.storage.unsaved_marks(), [true], "the file is gone");
    let (older, newer) = (load(&mut d), load(&mut d));
    d.update(
        loaded_msg(older, vec![note("/r/docs/notes/a.md", "disk\n")], vec![]),
        times::now(),
    );
    d.update(loaded_msg(newer, vec![], vec![]), times::now());
    assert_eq!(
        d.storage.unsaved_marks(),
        [true],
        "the mark of the newest load stays"
    );
}

// TICKET-6 (B4A-2), COMP-5: a load that replaces one that waits gives the cancel of the older one,
// as an out that the root wraps in its own command.
#[test]
fn a_new_load_cancels_the_load_that_waits() {
    let mut d = Docs::default();
    let first = load(&mut d);
    let outs = d.update(to_library(FilesMsg::Reload), times::now());
    let cancelled: Vec<_> = outs
        .iter()
        .filter_map(|o| {
            if let Out::Cancel {
                task: core_shared::Task::Notes,
                ticket,
            } = o
            {
                Some(*ticket)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(cancelled, [first], "{outs:?}");
    assert!(
        outs.iter().any(|o| matches!(
            o,
            Out::Do(super::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )),
        "the new load goes"
    );
}

// COMP-3, COMP-5, COMP-7: the group gives each message of the large documents to them, and each
// news of the runtime for them, and passes up what they tell in its own out-message: the root
// turns it into its commands.
#[test]
fn the_group_passes_up_what_the_large_documents_tell() {
    use crate::core::docs::editing::large;
    let shape = windows::Shape {
        budget: 1024,
        margin: 4,
    };
    let mut d = Docs::default();
    let open = d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::Open {
            path: "/r/big.md".into(),
            shape,
        })),
        times::now(),
    );
    let [Out::Do(super::Cmd::Large(large::Cmd::Index { doc, ticket, .. }))] = &open[..] else {
        panic!("one scan: {open:?}")
    };
    let mut index = LineIndex::new(64);
    index.push("line\n".repeat(7).as_bytes());
    let answer = large::News::Indexed {
        doc: *doc,
        ticket: *ticket,
        answer: Ok(Box::new(large::Scan {
            index,
            ..large::Scan::default()
        })),
        grown: false,
        more: false,
    };
    let reads = d.update(Msg::News(News::Large(answer)), times::now());
    assert!(
        reads
            .iter()
            .any(|out| matches!(out, Out::Do(super::Cmd::Large(large::Cmd::Read { .. })))),
        "the news reaches the owner of the document: {reads:?}"
    );
    let closed = d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::Close(*doc))),
        times::now(),
    );
    assert!(
        closed.iter().all(
            |out| matches!(out, Out::Cancel { task: core_shared::Task::Large(at, _), .. } if at == doc)
        ) && !closed.is_empty(),
        "{closed:?}"
    );
}

/// A group with a large document that a save runs for: the document, its save and its path.
fn saving_large(at: core_shared::At) -> (Docs, u64, core_shared::Ticket, PathBuf) {
    use crate::core::docs::editing::large;
    let (mut d, path) = (Docs::with_large_margin(4), PathBuf::from("/r/big.md"));
    let view = d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::View {
            path: path.clone(),
            budget: 1024,
            height: 10,
        })),
        at,
    );
    let [Out::Do(super::Cmd::Large(large::Cmd::Index { doc, ticket, .. }))] = &view[..] else {
        panic!("one scan: {view:?}")
    };
    let mut index = LineIndex::new(64);
    index.push("line\n".repeat(7).as_bytes());
    let scanned = large::News::Indexed {
        doc: *doc,
        ticket: *ticket,
        answer: Ok(Box::new(large::Scan {
            index,
            ..large::Scan::default()
        })),
        grown: false,
        more: false,
    };
    let reads = d.update(Msg::News(News::Large(scanned)), at);
    // The runtime reads each window from the file that the scan saw.
    let file = "line\n".repeat(7);
    for out in reads {
        if let Out::Do(super::Cmd::Large(large::Cmd::Read {
            doc,
            part,
            ticket,
            read,
            ..
        })) = out
        {
            let bytes = file.as_bytes()
                [read.bytes.start as usize..(read.bytes.end as usize).min(file.len())]
                .to_vec();
            d.update(
                Msg::News(News::Large(large::News::Read {
                    doc,
                    part,
                    ticket,
                    read,
                    answer: Ok(bytes),
                    grown: false,
                })),
                at,
            );
        }
    }
    let write = |d: &mut Docs, step| {
        d.update(
            Msg::Editing(editing::Msg::Large(large::Msg::Write { step, height: 10 })),
            at,
        )
    };
    write(&mut d, large::Step::Start);
    write(&mut d, large::Step::Edit(large::Edit::Type('x')));
    let saving = write(&mut d, large::Step::Save);
    let [Out::Do(super::Cmd::Large(large::Cmd::Save { doc, ticket, .. }))] = &saving[..] else {
        panic!("one save: {saving:?}")
    };
    (d, *doc, *ticket, path)
}

/// The answer of the save `ticket` of `doc` that met a backup that waits.
fn backup_waits_answer(doc: u64, ticket: core_shared::Ticket, path: &Path) -> Msg {
    use crate::core::docs::editing::large::{self, Saved};
    use crate::core::shared::large_doc::Sized;
    use crate::core::shared::large_doc::Waiting;
    let sized = |len| {
        Some(Sized {
            len,
            hash: BaseHash::of("x"),
        })
    };
    let waiting = Waiting {
        path: path.into(),
        backup: "/r/big.md~~".into(),
        file: sized(35),
        kept: sized(40),
    };
    Msg::News(News::Large(large::News::Saved {
        doc,
        ticket,
        path: path.into(),
        answer: Ok(Saved::Waits(waiting)),
    }))
}

// COMP-3, COMP-9, WRITE-26: a save of a large document that meets a backup that waits is told by
// the large documents as their out-message; the group, the nearest common parent of the large
// documents and of the backups, gives it to the backups, which show its question. The group has
// no out-message that carries the backup to the root, and no step of the root is needed.
#[test]
fn a_backup_that_a_large_document_found_goes_to_the_backups_through_the_group() {
    let at = times::now();
    let (mut d, doc, ticket, path) = saving_large(at);
    let outs = d.update(backup_waits_answer(doc, ticket, &path), at);
    assert!(
        d.backup_holds(&path),
        "the backups wait for the choice of the user: {outs:?}"
    );
}

// COMP-3, COMP-9, WRITE-26: the answer of a save that came after its document closed still gives
// the backup to the backups: the root shows "waits for the choice" for it, and the question must
// show too (the same as when the root gave the backup).
#[test]
fn a_backup_of_a_save_that_answers_after_its_document_closed_still_goes_to_the_backups() {
    use crate::core::docs::editing::large;
    let at = times::now();
    let (mut d, doc, ticket, path) = saving_large(at);
    d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::Close(doc))),
        at,
    );
    d.update(backup_waits_answer(doc, ticket, &path), at);
    assert!(
        d.backup_holds(&path),
        "the backups wait for the choice of the user"
    );
}

// COMP-3, COMP-4, COMP-5, UNDO-4: the group gives each message of the undo history to it, and says
// in its own out-message when the history file is to be written again; the out carries the text of
// the history file, which the root writes: the loglets of the documents that the history keeps.
#[test]
fn the_group_says_when_the_undo_history_changes() {
    let mut d = Docs::default();
    let gone = |rel: &str| Msg::Logs(logs::Msg::Remove(rel.into()));
    assert!(
        d.update(gone("docs/a.md"), times::now()).is_empty(),
        "no history to go"
    );
    let mut log = Loglet::default();
    log.record(ot::Op::diff("a", "ab"));
    let put = d.update(
        Msg::Logs(logs::Msg::Put {
            rel: "docs/a.md".into(),
            kept: logs::Kept {
                log,
                text: "ab".into(),
            },
        }),
        times::now(),
    );
    let [Out::Logs(text)] = <[Out; 1]>::try_from(put).expect("one out-message") else {
        panic!("the history file")
    };
    let file = text.made();
    assert!(
        file.contains("docs/a.md") && file.contains("\"ab\""),
        "the loglet of the document: {file}"
    );
    assert!(d.has_log("docs/a.md"), "the history of the document");
    let [Out::Logs(text)] =
        <[Out; 1]>::try_from(d.update(gone("docs/a.md"), times::now())).expect("one out-message")
    else {
        panic!("the history file")
    };
    assert!(
        !text.made().contains("docs/a.md"),
        "the history of the document went"
    );
}

// NOTE-35, UNDO-4, COMP-4: the group tells whether its undo history keeps a document, so a new
// note takes no name that has a history; a history that goes takes the name with it.
#[test]
fn the_group_tells_whether_a_document_has_a_history() {
    let mut d = Docs::default();
    assert!(!d.has_log("docs/a.md"), "no history yet");
    let mut log = Loglet::default();
    log.record(ot::Op::diff("a", "ab"));
    d.update(
        Msg::Logs(logs::Msg::Put {
            rel: "docs/a.md".into(),
            kept: logs::Kept {
                log,
                text: "ab".into(),
            },
        }),
        times::now(),
    );
    assert!(d.has_log("docs/a.md"), "the history of the document");
    assert!(!d.has_log("docs/b.md"), "another document");
    d.update(
        Msg::Logs(logs::Msg::Remove("docs/a.md".into())),
        times::now(),
    );
    assert!(!d.has_log("docs/a.md"), "the history went");
}

// COMP-3, COMP-7, UNDO-4, UNDO-6: the group gives the stored history to its editor, which holds a
// file that changed since the save; a document with no history changes nothing.
#[test]
fn the_group_resumes_the_stored_history_in_its_editor() {
    let mut d = Docs::default();
    let (path, at) = (PathBuf::from("/r/docs/a.md"), times::now());
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::StartOn {
            text: "theirs note mine".into(),
            path,
        })),
        at,
    );
    let mut log = Loglet::default();
    log.record(ot::Op::diff("note", "note mine"));
    d.update(
        Msg::Logs(logs::Msg::Put {
            rel: "docs/a.md".into(),
            kept: logs::Kept {
                log,
                text: "note mine".into(),
            },
        }),
        at,
    );
    assert!(
        d.update(
            Msg::Editing(editing::Msg::Editor(editor::Msg::ResumeLog {
                rel: "docs/b.md".into()
            })),
            at
        )
        .is_empty()
    );
    assert!(
        !d.edit_external_next(),
        "no history for this name: the editor stays"
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::ResumeLog {
            rel: "docs/a.md".into(),
        })),
        at,
    );
    assert!(
        d.edit_external_next(),
        "the history is the editor's: the file changed after it"
    );
}

// COMP-6, COMP-7, WRITE-26: a write that met a backup that waits is news of the writes; the group,
// the nearest common parent, gives it to the backups, which look at the two files.
#[test]
fn a_write_over_a_backup_that_waits_goes_to_the_backups_through_the_group() {
    let (mut d, path, at) = (
        Docs::default(),
        PathBuf::from("/r/docs/a.md"),
        testing::clock().1,
    );
    let outs = d.update(
        Msg::News(writes::News::Waits { path: path.clone() }.into()),
        news_at(at),
    );
    assert!(
        matches!(&outs[..], [Out::Do(super::Cmd::Conflicts(conflicts::Cmd::Look { path: p }))] if *p == path),
        "{outs:?}"
    );
    assert!(
        d.backup_holds(&path),
        "the writes of the file wait for the look"
    );
}

// COMP-6, COMP-3, NOTE-35: a new note that took the next free name is news of the writes, which the
// group tells the root: the root keeps the names of the new notes.
#[test]
fn a_placed_note_goes_up_through_the_group() {
    let (mut d, at) = (Docs::default(), testing::clock().1);
    let (asked, placed) = (
        PathBuf::from("/r/docs/a.md"),
        PathBuf::from("/r/docs/a-2.md"),
    );
    let outs = d.update(
        Msg::News(
            writes::News::Placed {
                asked: asked.clone(),
                at: placed.clone(),
            }
            .into(),
        ),
        news_at(at),
    );
    assert!(
        matches!(&outs[..], [Out::NotePlaced { asked: a, at: p }] if *a == asked && *p == placed),
        "{outs:?}"
    );
}

// COMP-5, COMP-6, WRITE-23, WRITE-20: the backups ask the runtime with a command of the group, the
// answer of the runtime comes down to them in the news of the group; so do their question to the
// light model that the root gives them, and its answer.
#[test]
fn the_backups_ask_and_hear_through_the_group() {
    use crate::core::docs::storage::conflicts::{
        Found, Msg as BackupMsg, News as BackupNews, Version, Versions,
    };
    let (mut d, path, at) = (
        Docs::default(),
        PathBuf::from("/r/docs/a.md"),
        testing::clock().1,
    );
    let stamp = Stamp {
        file: None,
        backup: Some((SystemTime::UNIX_EPOCH, 4)),
    };
    let asked = d.update(
        Msg::Storage(storage::Msg::Conflicts(BackupMsg::Seen(
            [(path.clone(), stamp)].into(),
        ))),
        news_at(at),
    );
    assert!(
        matches!(&asked[..], [Out::Do(super::Cmd::Conflicts(conflicts::Cmd::Look { path: p }))] if *p == path),
        "{asked:?}"
    );
    let versions = Versions {
        file: Version::Text("outside\n".into()),
        backup: Version::Text("zendo\n".into()),
    };
    d.update(
        Msg::News(
            BackupNews::Found {
                path: path.clone(),
                found: Found::Both(versions),
            }
            .into(),
        ),
        news_at(at),
    );
    assert!(
        d.backup_holds(&path) && d.conflicts_view().shows,
        "the question of the backup shows"
    );
    explained_through_the_group(&mut d, at);
}

/// The light model explains the backup that shows, through the group.
fn explained_through_the_group(d: &mut Docs, at: chrono::DateTime<chrono::Local>) {
    use crate::core::docs::storage::conflicts::{Light, Msg as BackupMsg, News as BackupNews};
    use crate::core::shared::agent::api::Api;
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    d.update(
        Msg::Storage(storage::Msg::Conflicts(BackupMsg::Light(Light::Ready(api)))),
        news_at(at),
    );
    let explain = d.update(
        Msg::Storage(storage::Msg::Conflicts(BackupMsg::Explain {
            agent: "claude".into(),
        })),
        news_at(at),
    );
    assert!(
        matches!(&explain[..], [Out::Do(super::Cmd::Conflicts(conflicts::Cmd::Explain { ticket: 1, prompt, .. }))] if prompt.contains("zendo")),
        "{explain:?}"
    );
    d.update(
        Msg::News(
            BackupNews::Explained {
                ticket: 1,
                answer: Ok("The heading loses a word.".into()),
            }
            .into(),
        ),
        news_at(at),
    );
    assert_eq!(
        d.conflicts_view().explanation.as_deref(),
        Some("claude: The heading loses a word.")
    );
}

// TABS-21, TABS-22, TICKET-6, COMP-6: a question of the tabs of a session goes up as a command of
// the group, after the cancel of the question that it makes old. Only a session with tabs asks.
#[test]
fn the_tabs_ask_through_the_group() {
    use crate::core::docs::editing::tabs::{Cmd as TabsCmd, Msg as TabsMsg, SessionMsg, whose};
    let mut d = Docs::default();
    d.update(Msg::tab_open(2, "a.md".into()), times::now());
    let files = |name: &str| whose::Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![(name.into(), Path::new("/r").join(name))],
        ..Default::default()
    };
    let follow = |name| {
        Msg::Editing(editing::Msg::Tabs(TabsMsg::Of {
            session: 2,
            msg: SessionMsg::Whose(whose::Msg::Follow(files(name))),
        }))
    };
    let first = match &d.update(follow("a.md"), times::now())[..] {
        [
            Out::Do(super::Cmd::Tabs {
                session: 2,
                ask: TabsCmd::Whose { ticket, .. },
            }),
        ] => *ticket,
        outs => panic!("{outs:?}"),
    };
    let outs = d.update(follow("b.md"), times::now());
    let asked = |named: &whose::Files| *named == files("b.md");
    assert!(
        matches!(&outs[..], [Out::TabsCancel { session: 2, ticket }, Out::Do(super::Cmd::Tabs { session: 2, ask: TabsCmd::Whose { files, .. } })] if *ticket == first && asked(files)),
        "{outs:?}"
    );
}

// COMP-6, WRITE-13, WRITE-3, WRITE-12: the root gives each answer of the runtime about a write to
// the docs group as its news, and the group gives it to the writes: a write that the runtime did
// lets its path go, a failed one keeps its text for one more try once its requests end, and a
// change from outside merges into the text that waits and is written.
#[test]
fn the_news_of_the_writes_go_to_the_writes() {
    use crate::core::docs::storage::writes::News as Told;
    let (mut d, at) = (Docs::default(), testing::clock().1);
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::StartOn {
            text: "a".into(),
            path: path.clone(),
        })),
        times::now(),
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::Mode(Mode::Write))),
        times::now(),
    );
    d.update(
        Msg::Write {
            path: path.clone(),
            body: "a\n".into(),
            new: false,
        },
        news_at(at),
    );
    d.update(
        Msg::News(News::Writes(Told::Written {
            path: path.clone(),
            result: Ok("a\n".into()),
            request: 0,
        })),
        news_at(at),
    );
    d.update(
        Msg::News(News::Writes(Told::Ended {
            path: path.clone(),
            done: 1,
        })),
        news_at(at),
    );
    assert!(!d.storage.write_waits(&path), "the write ended");
    merge_and_failure_go_to_the_writes(&mut d, path, at);
}

/// A change from outside merges into a write that waits, and a write that fails stays as not saved.
fn merge_and_failure_go_to_the_writes(
    d: &mut Docs,
    path: PathBuf,
    at: chrono::DateTime<chrono::Local>,
) {
    use crate::core::docs::storage::writes::News as Told;
    d.update(
        Msg::Write {
            path: path.clone(),
            body: "a\nb\n".into(),
            new: false,
        },
        news_at(at),
    );
    let merged = d.update(
        Msg::News(News::Writes(Told::Outside {
            path: path.clone(),
            disk: "theirs\na\n".into(),
        })),
        news_at(at),
    );
    assert_eq!(writes_in(&merged), 1, "the merge is written: {merged:?}");
    assert!(!d.edit_dirty(), "the editor took the merge");
    d.update(
        Msg::News(News::Writes(Told::Written {
            path: path.clone(),
            result: Err("a.md: no room".into()),
            request: 0,
        })),
        news_at(at),
    );
    assert!(
        d.edit_dirty(),
        "the editor keeps the text that failed as not saved"
    );
    d.update(
        Msg::News(News::Writes(Told::Ended { path, done: 3 })),
        news_at(at),
    );
    assert_eq!(d.storage.unsaved_texts(), ["theirs\na\nb\n"]);
}

// COMP-6, WORK-8, ASYNC-4: what the runtime tells the work comes to the docs group as its news, and
// the group gives it to the work: the changes of the note go up to the root, and a diff that came
// is the one that the delta pane shows.
#[test]
fn the_news_of_the_work_go_to_the_work() {
    use crate::core::shared::work_io::News;
    use work::Diffed;
    let (mut d, at) = (Docs::default(), testing::clock().1);
    let told = d.update(
        Msg::News(super::News::Work(News::Told {
            label: "vs git HEAD".into(),
            diff: "+a\n".into(),
        })),
        news_at(at),
    );
    assert!(
        matches!(&told[..], [Out::DeltaChanges { label, .. }] if label == "vs git HEAD"),
        "{told:?}"
    );
    let diffed = Diffed {
        key: 3,
        path: "/r/a.md".into(),
        rows: None,
    };
    assert!(
        d.update(
            Msg::News(super::News::Work(News::Diffed(Box::new(diffed), vec![3]))),
            news_at(at)
        )
        .is_empty()
    );
    assert_eq!(
        d.delta_diff(Path::new("/r/a.md")),
        Some((3, None)),
        "the pane shows the diff that came"
    );
}

// COMP-6, BUDGET-1, DOC-23: what the editor asks the runtime for, the room of a first save, goes up
// as a command of the group, and what the runtime tells the editor comes to the group as its news,
// which the group gives to the editor; the message of a click on an annotation goes up to the root.
#[test]
fn the_commands_and_the_news_of_the_editor_go_through_the_group() {
    use crate::core::docs::editing::editor::{
        Cmd as EditorCmd, Msg as EditorMsg, News as EditorNews,
    };
    let (mut d, at) = (Docs::default(), testing::clock().1);
    let text = "a line of the note\n".repeat(SPARE_FROM / 19 + 1);
    let asked = d.update(
        Msg::Editing(editing::Msg::Editor(EditorMsg::StartOn {
            text,
            path: "/r/a.md".into(),
        })),
        times::now(),
    );
    let Some(bytes) = asked.iter().find_map(|o| {
        if let Out::Do(super::Cmd::Editor(EditorCmd::Spare { bytes })) = o {
            Some(*bytes)
        } else {
            None
        }
    }) else {
        panic!("the room goes up: {asked:?}")
    };
    assert_eq!(d.spare_wanted(), Some(bytes), "the editor wants the room");
    assert!(
        d.update(
            Msg::News(News::Editor(EditorNews::Spare(text_shared::spare(bytes)))),
            news_at(at)
        )
        .is_empty()
    );
    assert_eq!(d.spare_wanted(), None, "the editor took the room");
    annotations_go_through_the_group(&mut d, at);
}

/// The ask of the annotations of a code file goes up, their answer comes down, and a click on one goes up.
fn annotations_go_through_the_group(d: &mut Docs, at: chrono::DateTime<chrono::Local>) {
    use crate::core::docs::editing::editor::{Msg as EditorMsg, News as EditorNews};
    let src = ["fn one() {}", "fn two() {}"]
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.rs".into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    d.update(
        Msg::Editing(editing::Msg::Editor(EditorMsg::Document(Box::new(change)))),
        times::now(),
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(EditorMsg::AskAnnotations(Vec::new()))),
        times::now(),
    );
    let (ticket, version) = d.annotations_asked().expect("the ask");
    let row = vec![ink::Row::whole("Ann", Ink::default())];
    let answer = Annotated {
        path: "/r/a.rs".into(),
        ticket,
        version,
        annotations: vec![Annotation::new(1, row, 7)],
    };
    assert!(
        d.update(
            Msg::News(News::Editor(EditorNews::Annotated(Box::new(answer)))),
            news_at(at)
        )
        .is_empty()
    );
    let author = d.document_rows().expect("a document").rows[1] - 1;
    let clicked = d.update(
        Msg::Editing(editing::Msg::Reader(read::Msg::Click(author))),
        times::now(),
    );
    let on = editor::Out::OnAnnotation { click: Some(7) };
    assert!(
        matches!(&clicked[..], [Out::Editor(out)] if *out == on),
        "{clicked:?}"
    );
}

// COMP-6, FIND-36, FIND-3, TEXT-3: what the find panel asks the runtime for goes up as a command of
// the group, the worker, the titles and the preview alike; what the runtime tells the panel comes
// to the group as its news, which the group gives to the panel; a paste in the query goes to the
// panel, and what it did goes up as the words of a field.
#[test]
fn the_commands_and_the_news_of_the_find_panel_go_through_the_group() {
    use crate::core::docs::navigation::find::{
        Cmd as FindCmd, Msg as FindMsg, News as FindNews, WorkerCmd,
    };
    let (mut d, at) = (Docs::default(), testing::clock().1);
    let open = FindMsg::Open {
        seed: String::new(),
        patterns: Vec::new(),
        roots: (vec!["/r".into()], vec![]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    };
    let opened = d.update(to_find(open), times::now());
    assert!(
        matches!(
            &opened[..],
            [
                Out::Do(super::Cmd::Find(FindCmd::Worker(WorkerCmd::Walk { .. }))),
                Out::Do(super::Cmd::Find(FindCmd::Worker(WorkerCmd::Stop { .. }))),
                Out::FindList
            ]
        ),
        "{opened:?}"
    );
    let files = find_grep::Out::Files {
        open: 1,
        files: vec![PathBuf::from("/r/a.md")],
        lower: vec!["a.md".into()],
    };
    assert!(matches!(
        &d.update(Msg::News(News::Find(FindNews::Found(files))), news_at(at))[..],
        [Out::FindList]
    ));
    assert!(
        !d.find_view().walking,
        "the panel took the files of its walk"
    );
    let pasted = d.update(
        Msg::Field {
            at: FieldAt::Find,
            msg: FieldMsg::Paste("alpha".into()),
        },
        times::now(),
    );
    assert!(
        matches!(&pasted[..], [Out::Typed(Typed::Changed)]),
        "{pasted:?}"
    );
    assert_eq!(d.find_view().query.text(), "alpha");
    listed_files_go_through_the_group(&mut d);
}

/// The list of the find panel asks for the titles and the preview through the group.
fn listed_files_go_through_the_group(d: &mut Docs) {
    use crate::core::docs::navigation::find::{Cmd as FindCmd, Msg as FindMsg};
    let item = FindItem {
        path: "/r/a.md".into(),
        title: "A".into(),
        at: None,
        snippets: vec![],
        path_hits: vec![],
    };
    d.update(
        to_find(FindMsg::Fit {
            width: 80,
            height: 20,
        }),
        times::now(),
    );
    let listed = d.update(
        to_find(FindMsg::Listed {
            counts: [0, 1, 0, 1],
            cut: [false; 4],
            items: vec![item],
            wanted: vec!["/r/b.md".into()],
            last: None,
        }),
        times::now(),
    );
    assert!(
        matches!(
            &listed[..],
            [
                Out::Do(super::Cmd::Find(FindCmd::Titles { .. })),
                Out::Do(super::Cmd::Find(FindCmd::Preview { .. }))
            ]
        ),
        "{listed:?}"
    );
}

/// The group of a store at `/r` whose notes folder is `/r/docs/notes`.
fn group() -> Docs {
    Docs::of("/r".into(), "/r/docs/notes".into(), times::now())
}

// COMP-6, ADR 0009: a command of the tree goes up as a command of the group; the read of the
// structure keeps its order among the commands of the root, a scan does not.
#[test]
fn a_command_of_the_tree_goes_up_as_a_command_of_the_group() {
    let mut d = group();
    let scan = d.update(
        to_tree(core_tree::Msg::Scan {
            root: "/r".into(),
            notes: None,
            worktree: None,
            main: false,
        }),
        times::now(),
    );
    assert!(
        matches!(&scan[..], [Out::Do(cmd @ super::Cmd::Tree(core_tree::Cmd::ScanTree(_)))] if !cmd.structure_read()),
        "{scan:?}"
    );
    let read = d.update(
        to_tree(core_tree::Msg::LoadStructure("/r".into())),
        times::now(),
    );
    assert!(
        matches!(&read[..], [Out::Do(cmd @ super::Cmd::Tree(core_tree::Cmd::LoadStructure { .. }))] if cmd.structure_read()),
        "{read:?}"
    );
}

// FAIL-1, FILES-2, COMP-6: the group gives the news of the tree to the tree; the structure that the
// tree read goes to the library too, which keeps it with why it does not parse and tells it once,
// and the root gives the tree the view of the state.
#[test]
fn the_structure_of_the_tree_goes_to_the_library() {
    let mut d = group();
    let broken = StructureNow {
        structure: Some(Err("expected `]]`".into())),
        ..Default::default()
    };
    let news = core_tree::News::Structure(Box::new(broken));
    let said = d.update(Msg::News(News::Tree(news)), times::now());
    assert!(
        matches!(&said[..], [Out::Library(Effect::Flash(text)), Out::Tree(core_tree::Out::Structured)] if text.contains("does not parse")),
        "{said:?}"
    );
    assert_eq!(d.navigation.structure_error(), Some("expected `]]`"));
}

// FILES-58, FILES-69: the tree has the open document and the notes of the library: the Notes view
// lists the notes of the first load, and its row of the open document is the newest note.
#[test]
fn the_group_gives_the_tree_the_open_document_and_the_notes() {
    let mut d = group();
    let ticket = load(&mut d);
    let now = testing::clock().1;
    let at = |path: &str, days| {
        Note::of(
            Path::new(path),
            "# N\n".to_string(),
            now - chrono::Days::new(days),
        )
    };
    let notes = vec![at("/r/docs/notes/a.md", 3), at("/r/docs/notes/b.md", 0)];
    d.update(
        to_library(FilesMsg::Loaded {
            ticket,
            notes,
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    d.update(
        to_tree(core_tree::Msg::ShowView(docs_tree::View::Notes)),
        times::now(),
    );
    let view = d.tree_view();
    let rows: Vec<&Path> = view
        .rows
        .iter()
        .filter(|r| r.kind == docs_tree::Kind::File)
        .map(|r| r.rel.as_path())
        .collect();
    assert_eq!(
        rows,
        [Path::new("docs/notes/b.md"), Path::new("docs/notes/a.md")]
    );
    assert_eq!(
        view.current.as_deref(),
        Some(Path::new("docs/notes/b.md")),
        "the newest note is the open document"
    );
}

/// The time `at` of a message of the root.
fn news_at(local: chrono::DateTime<chrono::Local>) -> core_shared::At {
    core_shared::At {
        instant: testing::now(),
        local,
    }
}

// MSG-3, COMP-5: the group takes the time of the message of the root as a parameter of its update
// and gives each child the part of it that the child takes: the library the local time of a write,
// the tree the instant of the hint of its strip, the editor the instant of a touch, the undo
// history the local time of a save, the read view the instant of a soft stop (#302).
#[test]
fn each_child_takes_the_time_that_the_group_got() {
    let mut d = group();
    let at = core_shared::At {
        instant: testing::now() + Duration::from_secs(60),
        local: testing::clock().1 - chrono::Days::new(2),
    };
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.update(
        Msg::Write {
            path: path.clone(),
            body: "# A\n".into(),
            new: true,
        },
        at,
    );
    assert_eq!(
        d.navigation
            .notes()
            .iter()
            .find(|n| n.path == path)
            .map(|n| n.modified),
        Some(at.local),
        "the write is of the local time"
    );
    d.update(to_tree(core_tree::Msg::NextView), at);
    assert_eq!(
        d.tree_view().hint_until,
        Some(at.instant + Duration::from_millis(2500)),
        "the hint is of the instant"
    );
    d.update(Msg::Editing(editing::Msg::Editor(editor::Msg::Touch)), at);
    assert_eq!(
        d.last_edit(),
        Some(at.instant),
        "the touch is of the instant"
    );
    let mut log = Loglet::default();
    log.record(ot::Op::diff("a", "ab"));
    d.update(
        Msg::Logs(logs::Msg::Put {
            rel: "docs/a.md".into(),
            kept: logs::Kept {
                log,
                text: "ab".into(),
            },
        }),
        at,
    );
    assert_eq!(
        d.storage.log_at("docs/a.md"),
        Some(at.local),
        "the save is of the local time"
    );
    let quick = core_shared::At {
        instant: at.instant + Duration::from_millis(150),
        ..at
    };
    assert_eq!(
        table_presses(&mut d, at, quick),
        (4, 10),
        "the read view takes the instant: a quick second press goes on"
    );
}

/// Two presses of `select_right` at the right edge of a cell of a table in the read view, at
/// `first` and at `second`: where the cursor ends (PANES-42).
fn table_presses(d: &mut Docs, first: core_shared::At, second: core_shared::At) -> (usize, usize) {
    let lines = [
        "```",
        "┌──────┬──────────┐",
        "│ Name │ Value    │",
        "├──────┼──────────┤",
        "│ a    │ first    │",
        "└──────┴──────────┘",
        "```",
    ];
    let src = lines
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: "/r/t.md".into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::Document(Box::new(
            change,
        )))),
        first,
    );
    for msg in [
        read::Msg::Place { row: 4, col: 4 },
        read::Msg::Select,
        read::Msg::Place { row: 4, col: 8 },
    ] {
        d.update(Msg::Editing(editing::Msg::Reader(msg)), first);
    }
    for at in [first, second] {
        d.update(
            Msg::Editing(editing::Msg::Reader(read::Msg::MoveCol { right: true })),
            at,
        );
        d.update(
            Msg::Editing(editing::Msg::Reader(read::Msg::SoftStop {
                act: "select_right",
                before: (4, 8),
            })),
            at,
        );
    }
    d.read_cursor()
}

// COMP-6, DOC-9: the group gives the news of the library to it: the answer of the open of now goes
// to the library, and its blocks to the editor before the root takes the open; a command of the
// library goes up as a command of the group.
#[test]
fn the_news_of_the_library_goes_to_it_and_the_blocks_to_the_editor() {
    let mut d = group();
    let path = PathBuf::from("/r/code.rs");
    let asked = d.update(
        to_library(FilesMsg::Open { path: path.clone() }),
        times::now(),
    );
    let [Out::Library(Effect::Open { ticket, .. })] = &asked[..] else {
        panic!("an open: {asked:?}")
    };
    let ticket = *ticket;
    let (wrap, visible) = (core_shared::Wrap::Prose(80), Visible::default());
    let ask = d.update(
        to_library(FilesMsg::Ask {
            ticket,
            path: path.clone(),
            text: None,
            wrap,
            visible,
        }),
        times::now(),
    );
    assert!(
        matches!(&ask[..], [Out::Do(cmd @ super::Cmd::Library(library::Cmd::OpenDocument { .. }))] if !cmd.with_root()),
        "{ask:?}"
    );
    let kept = Box::new(markdown::Kept::new(true).named(&path));
    let opened = library::News::Opened {
        ticket,
        path: path.clone(),
        read: Some(Box::new(note("/r/code.rs", "fn main() {}\n"))),
        kept: Some(kept),
        refused: None,
    };
    let said = d.update(Msg::News(News::Library(opened)), times::now());
    assert!(
        said.iter()
            .any(|out| matches!(out, Out::Library(Effect::Shown { write: false }))),
        "{said:?}"
    );
    assert_eq!(d.library_view().current, Some(&path));
    assert!(
        d.document_path() == Some(path.as_path()),
        "the editor has the blocks of the open"
    );
}

// TICKET-6, TICKET-7: a command of the library names the task of its ticket, which a cancel names: a
// load of the documents and an ask of the marks; an open has none.
#[test]
fn a_command_of_the_library_names_the_task_of_its_ticket() {
    use crate::core::docs::navigation::library::Cmd as LibraryCmd;
    use crate::core::shared::Task;
    let ticket = core_shared::Latest::<()>::default().start().0;
    let load = super::Cmd::Library(LibraryCmd::LoadNotes {
        ticket,
        dir: "/r".into(),
        extra: Vec::new(),
        open: None,
    });
    assert_eq!(load.task(), Some((Task::Notes, ticket)));
    let marks = super::Cmd::Library(LibraryCmd::HashFiles {
        ticket,
        root: "/r".into(),
        known: Vec::new(),
    });
    assert_eq!(marks.task(), Some((Task::Marks, ticket)));
    let open = super::Cmd::Library(LibraryCmd::OpenDocument {
        ticket: 1,
        path: "/r/a.md".into(),
        text: None,
        wrap: core_shared::Wrap::Prose(80),
        visible: Default::default(),
    });
    assert_eq!(open.task(), None);
}

// CORE-3, COMP-5 (decision D3 of #188): the step of a test with no key crosses the threads of the
// runtime in plain data in `News::Plain`, since the root `Msg` is `Send`, and the group takes it as
// the message of the child that it names: a request of the runtime goes to the library, which passes it up, and a
// message of the read view goes to the editor in plain data.
#[test]
fn the_group_takes_a_plain_message_as_the_message_of_its_child() {
    fn sent<T: Send>(_: &T) {}
    let path = PathBuf::from("/repo/a.md");
    let request = core_shared::FileRequest::OpenFile(path);
    let plain = docs::PlainMsg::Library(LibraryPlain::Request(request.clone()));
    sent(&plain);
    let outs = Docs::default().update(Msg::News(News::from(plain)), times::now());
    assert!(
        matches!(&outs[..], [Out::Library(Effect::Request(r))] if *r == request),
        "{outs:?}"
    );
    let place = docs::PlainMsg::Editor(EditorPlain::Read(read::PlainMsg::Place { row: 3, col: 1 }));
    let Msg::Editing(editing::Msg::Editor(editor::Msg::Read(plain))) = Msg::from(place) else {
        panic!("a message of the read view")
    };
    assert_eq!(*plain, read::PlainMsg::Place { row: 3, col: 1 });
}

// CORE-3 (finding 1 of the critics of steps 5 and 6 of #188, findings 1 and 2 of the critic of its
// fix): a plain message is a request of a test, not a fact of the runtime. A message that only the
// core composes and that changes what the editor saves has no plain form: the text and the path
// that the editor holds or starts on, a text put into it, a title, the line of a task box, the text
// of a save, a rebase, the version that the user takes, write mode; nor has the open of the float,
// the question of an undo, the news of the runtime, the answers that the library takes from the
// group, or the file action of the tree with its file. So no test can make the editor hold a text
// that it did not type and save it, or name the file of a delete or a move. The render of rows of
// the read view, the ask of annotations and the keep of a document as it is keep a plain form:
// they write nothing. Only a unit test of the runtime moves a file with no message
// (`app::testing::move_as_title`, under `cfg(test)`).
#[test]
fn a_message_that_only_the_core_composes_has_no_plain_form() {
    let (path, text) = (
        PathBuf::from("/repo/docs/notes/forged.md"),
        "# Forged\n\nnot typed\n".to_string(),
    );
    let editor_facts = [
        editor::Msg::StartOn {
            text: text.clone(),
            path: path.clone(),
        },
        editor::Msg::Hold {
            path: path.clone(),
            text: text.clone(),
        },
        editor::Msg::External {
            path: path.clone(),
            text: text.clone(),
        },
        editor::Msg::Take {
            path: path.clone(),
            text: text.clone(),
        },
        editor::Msg::Rebase {
            path: path.clone(),
            text: text_shared::Shared::from(text.clone()),
        },
        editor::Msg::Flush {
            text: text_shared::Shared::from(text.clone()),
            whole: true,
        },
        editor::Msg::Saved { path: path.clone() },
        editor::Msg::Mode(Mode::Write),
        editor::Msg::SaveText,
        editor::Msg::Retitle(text.clone()),
        editor::Msg::Line {
            row: 2,
            text: text.clone(),
        },
        editor::Msg::OpenFloat { error: None },
        editor::Msg::AsksExternal(true),
        editor::Msg::TypeStr(text.clone()),
    ];
    for msg in editor_facts {
        assert!(
            EditorPlain::try_from(msg).is_err(),
            "the editor has a plain form of a fact"
        );
    }
    assert!(matches!(
        EditorPlain::try_from(editor::Msg::Save),
        Ok(EditorPlain::Save)
    ));
    assert!(matches!(
        EditorPlain::try_from(editor::Msg::Mode(Mode::Read)),
        Ok(EditorPlain::ReadMode)
    ));
    facts_of_the_library_and_the_others_have_no_plain_form(path, text);
}

/// A fact of the library, of the tree, of the work or of the find panel has no plain form.
fn facts_of_the_library_and_the_others_have_no_plain_form(path: PathBuf, text: String) {
    let ticket = load(&mut Docs::default());
    let library_facts = [
        FilesMsg::Loaded {
            ticket,
            notes: vec![],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        },
        FilesMsg::Saved {
            path: path.clone(),
            body: text_shared::Shared::from(text.clone()),
        },
        FilesMsg::Moved {
            old: path.clone(),
            new: path.clone(),
        },
        FilesMsg::Sync(None),
        FilesMsg::Done {
            op: core_shared::FileOp::Delete { path: path.clone() },
            result: Ok(None),
        },
        FilesMsg::Hashed {
            body: text_shared::Shared::from(text.clone()),
            hash: "h".into(),
        },
        FilesMsg::FileAct {
            rel: Some(path.clone()),
            what: 'd',
            works: false,
            at: String::new(),
        },
        FilesMsg::Reload,
    ];
    let plain: Vec<bool> = library_facts
        .into_iter()
        .map(|msg| LibraryPlain::try_from(msg).is_ok())
        .collect();
    assert_eq!(
        plain,
        [false, false, false, false, false, false, false, true],
        "only the reload is a request of a test"
    );
    assert!(
        TreePlain::try_from(core_tree::Msg::Open(None)).is_err(),
        "the open document comes from the group"
    );
    assert!(TreePlain::try_from(core_tree::Msg::ShowView(docs_tree::View::Notes)).is_ok());
    assert!(
        WorkPlain::try_from(work::Msg::Fit(3)).is_err(),
        "a fit comes from the core"
    );
    assert!(
        FindPlain::try_from(find::Msg::Symbols(Vec::new())).is_err(),
        "symbols come from a server"
    );
}

// COMP-3, WRITE-7, WRITE-34: a save of a large document that did not write is told by the group as
// its own out-messages: the words for the status line, and that zendo stays open once.
#[test]
fn a_save_that_did_not_write_is_told_as_words_and_a_stay_by_the_group() {
    use crate::core::docs::editing::large;
    let at = times::now();
    let (mut d, doc, ticket, path) = saving_large(at);
    let failed = large::News::Saved {
        doc,
        ticket,
        path,
        answer: Err("the disk is full".into()),
    };
    let outs = d.update(Msg::News(News::Large(failed)), at);
    assert!(
        outs.iter().any(
            |out| matches!(out, Out::Flash(words) if words == "big.md: not saved: the disk is full")
        ),
        "{outs:?}"
    );
    assert!(outs.iter().any(|out| matches!(out, Out::Stays)), "{outs:?}");
}

/// The group with the large document `/r/big.md` open in the note pane and in its read view, 10
/// lines high, and the scan of its view.
fn large_shown() -> (Docs, LargeCmd) {
    use crate::core::docs::editing::large;
    let (mut d, path, at) = (group(), PathBuf::from("/r/big.md"), times::now());
    let asked = d.update(to_library(FilesMsg::Open { path: path.clone() }), at);
    let [Out::Library(Effect::Open { ticket, .. })] = &asked[..] else {
        panic!("an open: {asked:?}")
    };
    let opened = d.update(
        Msg::News(News::Library(library::News::LargeOpened {
            ticket: *ticket,
            path,
            budget: 1024,
            height: 10,
        })),
        at,
    );
    let scans: Vec<&LargeCmd> = opened
        .iter()
        .filter_map(|out| match out {
            Out::Do(super::Cmd::Large(scan @ large::Cmd::Index { .. })) => Some(scan),
            _ => None,
        })
        .collect();
    let [scan] = scans[..] else {
        panic!("one scan: {opened:?}")
    };
    assert!(d.large_shows(), "the note pane shows the large document");
    (d, scan.clone())
}

// COMP-3, COMP-7, DOC-27, DOC-28: the answer of the open of a file longer than the budget opens
// the large document in the group, with the height of the screen that the answer brought: the scan
// of its view goes up as a command of the group, the library refuses the actions that need the
// whole text, and the root gets only that the document shows, not the large document to open.
#[test]
fn a_large_file_that_opens_shows_in_the_view_of_the_group() {
    use crate::core::docs::editing::large;
    let (mut d, path, at) = (group(), PathBuf::from("/r/big.md"), times::now());
    let asked = d.update(to_library(FilesMsg::Open { path: path.clone() }), at);
    let [Out::Library(Effect::Open { ticket, .. })] = &asked[..] else {
        panic!("an open: {asked:?}")
    };
    let outs = d.update(
        Msg::News(News::Library(library::News::LargeOpened {
            ticket: *ticket,
            path: path.clone(),
            budget: 1024,
            height: 10,
        })),
        at,
    );
    assert!(
        outs.iter()
            .any(|out| matches!(out, Out::Library(Effect::Shown { write: false }))),
        "the document shows: {outs:?}"
    );
    assert!(
        !outs
            .iter()
            .any(|out| matches!(out, Out::Library(Effect::Large { .. }))),
        "the group opens the large document itself: {outs:?}"
    );
    let scans = outs.iter().filter(|out| matches!(out, Out::Do(super::Cmd::Large(large::Cmd::Index { path: scanned, .. })) if *scanned == path)).count();
    assert_eq!(scans, 1, "one scan of the file: {outs:?}");
    assert!(d.large_shows(), "the note pane shows the large document");
    assert_eq!(
        d.large_window(),
        Some(0..10),
        "the view has the height of the answer"
    );
    assert_eq!(
        d.large_rows(10),
        Some((vec![large::Row::Loading; 10], None)),
        "the view shows loading rows until its scan and reads end"
    );
    assert_eq!(
        d.library_view().refused,
        Some("the file is larger than 1 KB: zendo shows it from the disk")
    );
}

/// The answer of the scan `ask` of a file of `lines` lines.
fn large_scanned(ask: &LargeCmd, lines: usize) -> Msg {
    use crate::core::docs::editing::large;
    let large::Cmd::Index { doc, ticket, .. } = ask.clone() else {
        panic!("not a scan: {ask:?}")
    };
    let mut index = LineIndex::new(64);
    index.push("line\n".repeat(lines).as_bytes());
    let scan = Box::new(large::Scan {
        index,
        ..large::Scan::default()
    });
    Msg::News(News::Large(large::News::Indexed {
        doc,
        ticket,
        answer: Ok(scan),
        grown: false,
        more: false,
    }))
}

// COMP-3, A6W-120: the view of a large document went to the line of a place of an open that a
// later scan counted: the group tells it as its own out-message, and the root takes away the words
// that the file has no such line.
#[test]
fn a_place_that_a_later_scan_counted_is_told_by_the_group() {
    use crate::core::docs::editing::large;
    use crate::core::shared::large_doc::Move;
    let (mut d, scan) = large_shown();
    let at = times::now();
    d.update(large_scanned(&scan, 7), at);
    d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::Move {
            by: Move::To { top: None, row: 50 },
            height: 10,
        })),
        at,
    );
    let touched = d.update(Msg::Editing(editing::Msg::Large(large::Msg::Touched)), at);
    let again = touched.iter().find_map(|out| match out {
        Out::Do(super::Cmd::Large(ask @ large::Cmd::Index { .. })) => Some(ask),
        _ => None,
    });
    d.update(large_scanned(again.expect("a scan"), 100), at);
    let fit = d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::Fit { height: 10 })),
        at,
    );
    assert!(
        fit.iter().any(|out| matches!(out, Out::Reached(50))),
        "{fit:?}"
    );
}

// COMP-3, COMP-7: a view of a large document that the note pane left (the library shows another
// document) closes with its owner at the next fit, by the group, not by the root.
#[test]
fn a_fit_closes_the_view_of_a_document_that_the_note_pane_left() {
    use crate::core::docs::editing::large;
    let mut d = Docs::default();
    d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::View {
            path: "/r/big.md".into(),
            budget: 1024,
            height: 10,
        })),
        times::now(),
    );
    assert!(
        d.large_open() && !d.large_shows(),
        "the library shows no such document"
    );
    d.update(
        Msg::Editing(editing::Msg::Large(large::Msg::Fit { height: 10 })),
        times::now(),
    );
    assert!(
        !d.large_open(),
        "the fit closed the view of the document that was left"
    );
}

// A6W-31, DOC-27: a change on the disk scans again only the large document that the note pane
// shows; the view of a document that the note pane left scans nothing, also when its scan ended.
#[test]
fn a_change_on_the_disk_scans_no_large_document_that_the_note_pane_left() {
    use crate::core::docs::editing::large;
    let (mut d, at) = (Docs::default(), times::now());
    let view = large::Msg::View {
        path: "/r/big.md".into(),
        budget: 1024,
        height: 10,
    };
    let opened = d.update(Msg::Editing(editing::Msg::Large(view)), at);
    let scan = opened.iter().find_map(|out| match out {
        Out::Do(super::Cmd::Large(scan @ large::Cmd::Index { .. })) => Some(scan.clone()),
        _ => None,
    });
    d.update(large_scanned(&scan.expect("the scan of the view"), 7), at);
    assert!(
        d.large_open() && !d.large_shows(),
        "the library shows no such document"
    );
    let touched = d.update(Msg::Editing(editing::Msg::Large(large::Msg::Touched)), at);
    assert!(touched.is_empty(), "no scan: {touched:?}");
}

// UNDO-15: back in the terminal, write mode looks at its file at once; read mode and a lost focus
// load nothing.
#[test]
fn the_focus_loads_the_documents_only_in_write_mode() {
    let loads = |outs: &[Out]| {
        outs.iter().any(|o| {
            matches!(
                o,
                Out::Do(super::Cmd::Library(library::Cmd::LoadNotes { .. }))
            )
        })
    };
    let mut d = Docs::default();
    assert!(
        !loads(&d.update(Msg::Focused(true), times::now())),
        "read mode"
    );
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::Mode(Mode::Write))),
        times::now(),
    );
    assert!(
        !loads(&d.update(Msg::Focused(false), times::now())),
        "no focus"
    );
    assert!(
        loads(&d.update(Msg::Focused(true), times::now())),
        "write mode"
    );
}

// SUB-3, S75-1: a look that saw the notes change tells the root what changed, and then the
// documents load again; the first look only takes their state.
#[test]
fn a_look_that_saw_the_notes_change_loads_them_again() {
    let mut d = Docs::default();
    let look = |d: &mut Docs, number: u64, notes: usize| {
        let seen = Seen {
            number,
            notes: (notes, Some(SystemTime::UNIX_EPOCH)),
            ..Default::default()
        };
        d.update(to_library(FilesMsg::Seen(Box::new(seen))), times::now())
    };
    let load_at = |outs: &[Out]| {
        outs.iter().position(|o| {
            matches!(
                o,
                Out::Do(super::Cmd::Library(library::Cmd::LoadNotes { .. }))
            )
        })
    };
    assert_eq!(load_at(&look(&mut d, 1, 1)), None, "the first look");
    let outs = look(&mut d, 2, 2);
    let seen_at = outs
        .iter()
        .position(|o| matches!(o, Out::Library(Effect::Seen(changed)) if changed.notes));
    assert!(
        seen_at.is_some() && load_at(&outs) > seen_at,
        "the root hears of the look first, then the load goes: {outs:?}"
    );
}

// WORK-13, seam 3: the review of a document starts only when the model has its text: the group
// tells the review with the text, and nothing for a document that the model does not have.
#[test]
fn a_review_starts_only_with_the_text_of_the_model() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let review = || Msg::Review {
        path: path.clone(),
        rel: "docs/notes/a.md".into(),
    };
    assert!(d.update(review(), times::now()).is_empty(), "no text");
    let write = Msg::Write {
        path: path.clone(),
        body: "# A\n".into(),
        new: false,
    };
    d.update(write, times::now());
    let outs = d.update(review(), times::now());
    assert!(
        matches!(&outs[..], [Out::Review { rel, text }] if rel == "docs/notes/a.md" && text == "# A\n"),
        "{outs:?}"
    );
}

/// The group with the code file `/r/code.rs` open in the note pane, in read mode (DOC-9).
fn with_code_open() -> (Docs, PathBuf) {
    let mut d = group();
    let path = PathBuf::from("/r/code.rs");
    let asked = d.update(
        to_library(FilesMsg::Open { path: path.clone() }),
        times::now(),
    );
    let [Out::Library(Effect::Open { ticket, .. })] = &asked[..] else {
        panic!("an open: {asked:?}")
    };
    let ticket = *ticket;
    let ask = FilesMsg::Ask {
        ticket,
        path: path.clone(),
        text: None,
        wrap: core_shared::Wrap::Prose(80),
        visible: Visible::default(),
    };
    d.update(to_library(ask), times::now());
    let opened = library::News::Opened {
        ticket,
        path: path.clone(),
        read: Some(Box::new(note("/r/code.rs", "fn main() {}\n"))),
        kept: Some(Box::new(markdown::Kept::new(true).named(&path))),
        refused: None,
    };
    d.update(Msg::News(News::Library(opened)), times::now());
    (d, path)
}

// NOTE-25, NOTE-33, NOTE-44, FLOAT-3, seam 1: say it here: the docs group decides the place of the
// mark, the chip and the question from its own data and the lines that the screen shows, and
// whether a float keeps the keys; with no note it says so.
#[test]
fn say_it_here_takes_the_place_and_the_chip_from_the_documents() {
    let say =
        |d: &mut Docs, lines: Vec<String>| d.update(Msg::Say { shown: None, lines }, times::now());
    let outs = say(&mut group(), vec![]);
    assert!(
        matches!(&outs[..], [Out::Flash(w)] if w == "open a note first"),
        "{outs:?}"
    );
    let (mut d, path) = with_code_open();
    let outs = say(&mut d, vec!["fn main() {}".into()]);
    let Some(start) = outs.iter().find_map(|o| match o {
        Out::Say(start) => Some(start),
        _ => None,
    }) else {
        panic!("{outs:?}")
    };
    assert_eq!(
        (&start.say.path, start.say.line, start.say.rewrite),
        (&path, 0, false)
    );
    assert_eq!(start.label, "write here :1");
    assert!(start.question.contains("code"), "{}", start.question);
    assert_eq!((start.about, start.keeps), ("the mark", false));
    assert!(
        start
            .context
            .starts_with("The cursor is at line 1, column 1 of code.rs."),
        "{}",
        start.context
    );
}

// NOTE-26, seam 1: say it here with a read selection asks to write the selection again, and ends
// the read selection.
#[test]
fn say_it_here_with_a_selection_rewrites_it_and_ends_it() {
    let (mut d, _) = with_code_open();
    for msg in [
        read::Msg::Place { row: 0, col: 0 },
        read::Msg::Select,
        read::Msg::Place { row: 0, col: 2 },
    ] {
        d.update(Msg::Editing(editing::Msg::Reader(msg)), times::now());
    }
    assert!(d.read_selection().is_some(), "a selection");
    let say = Msg::Say {
        shown: None,
        lines: vec!["fn main() {}".into()],
    };
    let outs = d.update(say, times::now());
    let Some(start) = outs.iter().find_map(|o| match o {
        Out::Say(start) => Some(start),
        _ => None,
    }) else {
        panic!("{outs:?}")
    };
    assert!(
        start.say.rewrite && start.label == "rewrite this :1",
        "{start:?}"
    );
    assert_eq!(start.about, "the selection");
    assert_eq!(d.read_selection(), None, "the read selection ended");
}

/// The facts that choose a receiver, which the outs of one update tell.
fn told(outs: &[Out]) -> Vec<core_shared::shown::DocsShown> {
    let shown = |o: &Out| match o {
        Out::Shown(shown) => Some(*shown),
        _ => None,
    };
    outs.iter().filter_map(shown).collect()
}

// D-R1-2: the group tells write mode and the float once after an update that changed them, and
// nothing after an update that did not; a new group starts as the copy of the root starts.
#[test]
fn the_group_tells_write_mode_and_the_float_once_per_change() {
    use core_shared::shown::DocsShown;
    let mut d = Docs::default();
    assert_eq!(d.shown(), DocsShown::default());
    let opened = told(&d.update(Msg::editor_open_float(None), times::now()));
    assert_eq!(opened.len(), 1, "{opened:?}");
    assert!(opened[0].float_open, "{opened:?}");
    assert_eq!(
        told(&d.update(Msg::Focused(false), times::now())),
        [],
        "no change"
    );
    let closed = told(&d.update(Msg::editor_close_float(), times::now()));
    assert_eq!(closed, [DocsShown::default()]);
}

// UNDO-12, UNDO-15, COMP-4: a step of undo with no write of its document waits for a look at the
// file: the group asks for a load and tells `WritesWait`, and the step goes on when the load
// comes.
#[test]
fn a_step_with_no_write_waits_for_a_look_at_the_file() {
    use crate::core::shared::AfterWrite;
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    d.update(Msg::editor_start_on("one".into(), path), times::now());
    d.update(Msg::editor_mode(Mode::Write), times::now());
    let undo = Msg::Wish(docs::Wish::WritesThen(AfterWrite::Undo));
    let outs = d.update(undo, times::now());
    assert!(
        outs.iter().any(|o| matches!(o, Out::WritesWait)),
        "{outs:?}"
    );
    let ticket = d.waiting_load().expect("a look at the file");
    let loaded = library_io::News::Loaded {
        ticket,
        notes: vec![],
        gone: vec![],
        busy: vec![],
    };
    let outs = d.update(Msg::News(News::Library(loaded)), times::now());
    assert!(
        outs.iter()
            .any(|o| matches!(o, Out::WritesGo(steps) if steps == &[AfterWrite::Undo])),
        "{outs:?}"
    );
}

// UNDO-12, COMP-6, COMP-4: a step of undo that waits for a look at its file goes only to the
// document that it was asked for, while write mode on it lasts: after the leave and another
// document, the load lets no step go.
#[test]
fn a_step_that_waits_for_a_look_goes_only_to_its_document() {
    use crate::core::shared::AfterWrite;
    let mut d = Docs::default();
    let (a, b) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    d.update(Msg::editor_start_on("one".into(), a), times::now());
    d.update(Msg::editor_mode(Mode::Write), times::now());
    let undo = Msg::Wish(docs::Wish::WritesThen(AfterWrite::Undo));
    d.update(undo, times::now());
    d.update(Msg::editor_mode(Mode::Read), times::now());
    d.update(Msg::editor_start_on("two".into(), b), times::now());
    let ticket = d.waiting_load().expect("a look at the file");
    let loaded = library_io::News::Loaded {
        ticket,
        notes: vec![],
        gone: vec![],
        busy: vec![],
    };
    let outs = d.update(Msg::News(News::Library(loaded)), times::now());
    assert!(
        !outs
            .iter()
            .any(|o| matches!(o, Out::WritesGo(steps) if !steps.is_empty())),
        "{outs:?}"
    );
}
