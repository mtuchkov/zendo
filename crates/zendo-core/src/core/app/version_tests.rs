//! The document of the session without the runtime.
use super::{Cmd, Commands, LastDoc, Path, PathBuf, follow_session, holds, rename_session_docs};
use crate::core::app::files;
use crate::core::app::new::tests;
use crate::core::docs;
use crate::core::shared::disk::Seen;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use zendo_test_support::testing;

/// The ticket of the open that `cmds` ask for.
fn open_in(cmds: &Commands) -> u64 {
    cmds.files
        .iter()
        .find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { ticket, .. })) = c {
                Some(*ticket)
            } else {
                None
            }
        })
        .expect("an open")
}

// FILES-39, FILES-42, DOC-12: a change of the agent session while a file opens shows the chosen
// file, in the checkout of the new session, not the document that still shows.
#[test]
fn a_switch_while_a_file_opens_follows_the_chosen_file() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    let now = app.now;
    let _ = tests::docs_in(&mut app).update(docs::Msg::library_session(1), now);
    let _ = tests::docs_in(&mut app).update(
        docs::Msg::library_seen(Box::new(Seen {
            worktrees: [1, 2].into(),
            ..Default::default()
        })),
        now,
    );
    app.state.session = 1;
    let (a, b) = (
        PathBuf::from("/r/.worktrees/1/a.md"),
        PathBuf::from("/r/.worktrees/1/b.md"),
    );
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, a.clone());
    let ticket = open_in(&cmds);
    files::library_news(
        &mut app,
        &mut cmds,
        library_io::News::Opened {
            ticket,
            path: a.clone(),
            read: Some(Box::new(Note::of(
                &a,
                "# a\n".to_string(),
                testing::clock().1,
            ))),
            kept: None,
            refused: None,
        },
    );
    assert_eq!(app.docs.library_view().current, Some(&a));
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, b);
    app.state.session = 2;
    follow_session(&mut app, &mut cmds);
    assert_eq!(
        app.docs.library_view().opening,
        Some(&PathBuf::from("/r/.worktrees/2/b.md")),
        "the chosen file in the new session"
    );
}

// FILES-50, DOC-12: a change to a session whose last document is the one that shows drops the
// open that waits: the session shows its own document.
#[test]
fn a_switch_to_the_document_of_the_session_drops_the_open() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    app.state.session = 1;
    let (a, b) = (PathBuf::from("/r/a.md"), PathBuf::from("/r/b.md"));
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, a.clone());
    let ticket = open_in(&cmds);
    files::library_news(
        &mut app,
        &mut cmds,
        library_io::News::Opened {
            ticket,
            path: a.clone(),
            read: Some(Box::new(Note::of(
                &a,
                "# a\n".to_string(),
                testing::clock().1,
            ))),
            kept: None,
            refused: None,
        },
    );
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, b);
    app.state.session_docs.insert(
        2,
        LastDoc {
            path: "a.md".into(),
            ..LastDoc::default()
        },
    );
    app.state.session = 2;
    follow_session(&mut app, &mut cmds);
    assert_eq!(
        (
            app.docs.library_view().current,
            app.docs.library_view().opening
        ),
        (Some(&a), None),
        "the document of the session stays"
    );
}

// FILES-53 (B4B-223): a rename of a folder in zendo changes the last document of each session
// under it; the document of another folder stays.
#[test]
fn a_rename_of_a_folder_changes_the_last_documents_under_it() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    app.state.session_docs.insert(
        0,
        LastDoc {
            path: "docs/f/a.md".into(),
            ..LastDoc::default()
        },
    );
    app.state.session_docs.insert(
        1,
        LastDoc {
            path: "docs/fx/a.md".into(),
            ..LastDoc::default()
        },
    );
    rename_session_docs(&mut app, Path::new("/r/docs/f"), Path::new("/r/docs/g"));
    let last = |n: usize| app.state.session_docs.get(&n).map(|d| d.path.clone());
    assert_eq!(
        (last(0).as_deref(), last(1).as_deref()),
        (Some("docs/g/a.md"), Some("docs/fx/a.md"))
    );
}

// TABS-14, B4A-1: the checkout of a session holds a file also when its path goes through `.` or
// `..`: the path names the file.
#[test]
fn a_checkout_holds_a_path_through_dot_dot() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    assert!(holds(&app, 0, Path::new("/r/docs/../docs/a.md")));
    assert!(holds(&app, 0, Path::new("/r/docs/./a.md")));
}
