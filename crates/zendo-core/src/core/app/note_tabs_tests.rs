//! The tabs of the note pane with the answers of a fake runtime: an open while the screen follows
//! the agent session that the user chose (docs/zendo/panes/tab-lifecycle.md).
use crate::core::app::new::tests;
use crate::core::app::{App, Cmd, Msg, chat, files, note_tabs, step as app_step};
use crate::core::docs;
use crate::core::shared::disk::Seen;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::shared::read_place::Pass;
use crate::core::times;
use std::path::PathBuf;
use zendo_test_support::testing;

fn step(app: &mut App, msg: Msg) -> Vec<Cmd> {
    app_step::update(app, msg, times::now())
}

/// The user opens `path`, and the runtime answers with its text.
fn open(app: &mut App, path: &str) {
    let path = PathBuf::from(path);
    let (_, out) = app_step::run(app, |app, cmds| files::open_file(app, cmds, path.clone()));
    let Some(ticket) = out.iter().find_map(|cmd| {
        if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { ticket, .. })) = cmd {
            Some(*ticket)
        } else {
            None
        }
    }) else {
        return;
    };
    let text = format!("# {}\n\ntext\n", path.display());
    let read = Note::of(&path, text, testing::clock().1);
    let opened = library_io::News::Opened {
        ticket,
        path,
        read: Some(Box::new(read)),
        kept: None,
        refused: None,
    };
    step(app, Msg::docs(opened));
    step(app, Msg::Tick);
}

/// The look that the root asked for last comes back.
fn look(app: &mut App) {
    let number = app.docs.last_look();
    let seen = Seen {
        number,
        ..Default::default()
    };
    step(app, Msg::docs(library_io::News::Seen(Box::new(seen))));
    step(app, Msg::Tick);
}

fn switch(app: &mut App, n: usize) {
    app_step::run(app, |app, cmds| chat::switch_session(app, cmds, n));
}

fn active_tab(app: &App) -> Option<String> {
    let (paths, active) = note_tabs::tab_paths(app, Pass::Front);
    paths.get(active).cloned()
}

// TABS-27 (issue #85): the user chooses agent session 2 and opens `f.md` before the look that the
// screen follows answers: the document opens in the tabs of session 2 and stays after the look.
#[test]
fn an_open_during_a_workspace_switch_stays() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    open(&mut app, "/r/small.md");
    switch(&mut app, 1);
    look(&mut app);
    open(&mut app, "/r/y.md");
    assert_eq!(active_tab(&app).as_deref(), Some("y.md"), "session 2");
    switch(&mut app, 0);
    look(&mut app);
    switch(&mut app, 1);
    open(&mut app, "/r/f.md");
    look(&mut app);
    let f = PathBuf::from("/r/f.md");
    let lib = app.docs.library_view();
    assert_eq!(
        (lib.current, lib.opening, active_tab(&app)),
        (Some(&f), None, Some("f.md".to_string())),
        "after the look: {:?}",
        app.docs.tabs_view(1)
    );
}
