//! The tabs of the note pane with the answers of a fake runtime: an open while the screen follows
//! the agent session that the user chose (docs/zendo/panes/tab-lifecycle.md).
use crate::core::app::new::tests;
use crate::core::app::{App, Cmd, Focus, Msg, chat, events, files, note_tabs, step as app_step};
use crate::core::shared::disk::Seen;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::shared::read_place::Pass;
use crate::core::times;
use crate::core::{agent, docs};
use std::path::PathBuf;
use zendo_test_support::testing;

fn step(app: &mut App, msg: Msg) -> Vec<Cmd> {
    app_step::update(app, msg, times::now())
}

/// The user opens `path`, and the runtime answers with its text.
fn open(app: &mut App, path: &str) {
    let path = PathBuf::from(path);
    let (_, out) = app_step::run(app, |app, cmds| files::open_file(app, cmds, path.clone()));
    opened(app, &out);
}

/// The runtime answers the open among `cmds`, if there is one, with the text of the document.
fn opened(app: &mut App, cmds: &[Cmd]) {
    let Some((ticket, path)) = cmds.iter().find_map(|cmd| {
        if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument {
            ticket, path, ..
        })) = cmd
        {
            Some((*ticket, path.clone()))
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

/// The look that the root asked for last comes back: the commands of its answer.
fn look(app: &mut App) -> Vec<Cmd> {
    let number = app.docs.last_look();
    let seen = Seen {
        number,
        ..Default::default()
    };
    let out = step(app, Msg::docs(library_io::News::Seen(Box::new(seen))));
    step(app, Msg::Tick);
    out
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

// TABS-3, TABS-25: a session whose tab was left in write mode comes back while the user writes to
// the agent: the document shows in write mode, and the chat keeps the keys, so that no word of the
// message goes into the file.
#[test]
fn a_session_that_comes_back_in_write_mode_leaves_the_keys_in_the_chat() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    open(&mut app, "/r/a.md");
    app_step::run(&mut app, |app, cmds| files::start_write(app, cmds, false));
    step(&mut app, Msg::Tick);
    assert!(app.docs.writing());
    switch(&mut app, 1);
    look(&mut app);
    open(&mut app, "/r/y.md");
    assert!(!app.docs.writing());
    switch(&mut app, 0);
    app_step::run(&mut app, |app, cmds| {
        events::agent_msg(app, cmds, agent::Msg::view_show())
    });
    app.focus = Focus::Claude;
    let out = look(&mut app);
    opened(&mut app, &out);
    let current = app.docs.library_view().current;
    assert_eq!(current, Some(&PathBuf::from("/r/a.md")));
    assert!(app.docs.writing(), "the tab comes back in write mode");
    assert_eq!(app.focus, Focus::Claude);
}
