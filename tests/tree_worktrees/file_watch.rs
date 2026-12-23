//! Other writers of a document (docs/zendo/internals/file-writes/other-writers.md) and the merge
//! of a change from outside (write-conflicts.md): the runtime of the test on real files, each test
//! in a repository of its own. The look of the test is the event of the fake disk.

use crate::common;

use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::KeyCode;
use std::fs;
use std::path::Path;
use zendo::core::app::query;
use zendo::core::app::{Cmd, Focus, Msg};
use zendo::core::docs;
use zendo::core::docs::{editor, library};
use zendo::runtime::platform::{Driver as App, clock, perform};

const A: &str = "docs/notes/2026-11-20-a.md";

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

fn open(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join(A));
    a.tick();
    a
}

// WRITE-11, WRITE-13: a change of the file of an open note with no unsaved changes: the note shows
// the new content, and the next write is built on it.
#[tokio::test]
async fn a_change_from_outside_reloads_a_saved_document() {
    let root = repo("watch-reload", &[(A, "# A\n\nfirst\n")]);
    let mut a = open(&root);
    fs::write(root.join(A), "# A\n\nfirst\n\nfrom outside\n").unwrap();
    a.look();
    let shown = draw(&mut a, 120, 30).join("\n");
    assert!(shown.contains("from outside"), "{shown}");
    assert_eq!(
        query::docs(&a).body_of(&root.join(A)),
        Some("# A\n\nfirst\n\nfrom outside\n"),
        "the base of the next write"
    );
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(editor::Msg::Cursor { row: 0, col: 3 });
    typ(&mut a, " mine");
    a.save();
    assert_eq!(
        read(&root.join(A)),
        "# A mine\n\nfirst\n\nfrom outside\n",
        "written on the new content, with no merge"
    );
    let _ = fs::remove_dir_all(&root);
}

// WRITE-12: an unsaved word in the last paragraph and a change of the first paragraph from outside
// merge, with no question.
#[tokio::test]
async fn a_change_from_outside_merges_with_no_question() {
    let root = repo("watch-merge", &[(A, "# A\n\nfirst\n\nlast\n")]);
    let mut a = open(&root);
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(editor::Msg::Cursor { row: 4, col: 4 });
    typ(&mut a, " word");
    fs::write(root.join(A), "# A\n\nfirst changed\n\nlast\n").unwrap();
    a.look();
    assert_eq!(
        query::docs(&a).writer().editor().text(),
        "# A\n\nfirst changed\n\nlast word"
    );
    let shown = draw(&mut a, 120, 30).join("\n");
    assert!(!shown.contains("two versions"), "{shown}");
    assert!(!Path::new(&format!("{}~~", root.join(A).display())).exists());
    let _ = fs::remove_dir_all(&root);
}

// WRITE-31: a load that read the note before a write of zendo ended is old: its answer does not
// take the place of the text that zendo wrote.
#[tokio::test]
async fn a_load_from_before_a_write_is_old() {
    let root = repo("watch-old-load", &[(A, "# A\n\nfirst\n")]);
    let mut a = open(&root);
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    let asked = a.commands_of(Msg::Focus(true), clock::now());
    let Some(Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes {
        ticket,
        dir,
        extra,
        open,
    }))) = asked.into_iter().find(|c| {
        matches!(
            c,
            Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )
    })
    else {
        panic!("the focus reads the notes")
    };
    let old = perform::perform(
        Cmd::docs(library::Cmd::LoadNotes {
            ticket,
            dir,
            extra,
            open,
        }),
        &perform::Context::new(root.clone()),
    );
    a.editor(editor::Msg::Cursor { row: 2, col: 5 });
    typ(&mut a, " mine");
    a.save();
    assert_eq!(read(&root.join(A)), "# A\n\nfirst mine\n");
    old.into_iter().for_each(|msg| a.send(msg));
    assert_eq!(
        query::docs(&a).body_of(&root.join(A)),
        Some("# A\n\nfirst mine\n"),
        "the old load is old"
    );
    assert_eq!(
        query::docs(&a).writer().editor().text(),
        "# A\n\nfirst mine"
    );
    let _ = fs::remove_dir_all(&root);
}
