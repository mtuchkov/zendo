//! The colors of the tabs without the runtime.
use super::{App, Cmd, Commands, PathBuf, follow_whose};
use crate::core::app::SafeCmd;
use crate::core::app::app_config::Config;
use crate::core::app::new::tests;
use crate::core::app::{Task, docs_calls, new, note_tabs, version};
use crate::core::docs::tabs;
use crate::core::docs::tabs::{SessionMsg, whose};
use crate::core::shared::settings::Settings;
use crate::core::times;
use crate::core::{app, docs};
use std::path::Path;
use zendo_test_support::testing;

// TABS-6, TABS-21, TABS-22: the key of a tab names its file with no `.` and no `name/..`: a path
// that goes out of the repository through `..` is outside, one that stays in it is a path of it.
#[test]
fn a_key_has_no_dot_dot() {
    let cfg = Config {
        root: PathBuf::from("/r"),
        notes_dir: PathBuf::from("/r/docs/notes"),
        ..Config::default()
    };
    let machine = app::Machine::default();
    let app = new::init(
        cfg,
        &Settings::default(),
        machine,
        times::now(),
        testing::identity(),
        false,
    )
    .0;
    assert_eq!(
        version::doc_key(&app, Path::new("/r/docs/zendo/../a.md")),
        "docs/a.md"
    );
    assert_eq!(
        version::doc_key(&app, Path::new("/r/docs/./a.md")),
        "docs/a.md"
    );
    assert_eq!(
        version::doc_key(&app, Path::new("/r/docs/../../o.md")),
        "/o.md"
    );
    assert!(
        note_tabs::tab_outside(&app, "docs/../../o.md"),
        "the path goes out of the repository"
    );
    assert!(!note_tabs::tab_outside(&app, "docs/../a.md"));
}

// TICKET-7, TABS-13: the tabs of the saved state replace the tabs of the model: the question of
// the tabs that go is cancelled, so that its late answer finds no field that waits.
#[test]
fn replaced_tabs_cancel_their_question() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    let mut cmds = Commands::default();
    let tabs = |msg| docs::Msg::Tabs(tabs::Msg::Of { session: 0, msg });
    drop(docs_calls::docs_update(
        &mut app,
        &mut cmds,
        tabs(SessionMsg::Open("a.md".into())),
    ));
    let files = whose::Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![("a.md".into(), PathBuf::from("/r/a.md"))],
        ..Default::default()
    };
    let outs = docs_calls::docs_update(
        &mut app,
        &mut cmds,
        tabs(SessionMsg::Whose(whose::Msg::Follow(files))),
    );
    let ticket = outs
        .into_iter()
        .find_map(|o| {
            if let docs::Out::Do(docs::Cmd::Tabs {
                ask: tabs::Cmd::Whose { ticket, .. },
                ..
            }) = o
            {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("a question");
    let mut cmds = Commands::default();
    new::state_loaded(
        &mut app,
        &mut cmds,
        app::Saved {
            state: Box::default(),
            logs: Box::default(),
        },
    );
    let cancelled = cmds
        .into_vec()
        .into_iter()
        .any(|c| matches!(c, Cmd::Safe(SafeCmd::Cancel(Task::TabsWhose(0), t)) if t == ticket));
    assert!(cancelled, "the question of the tabs that went is cancelled");
}

// TICKET-6, TABS-21, COMP-6: when the tabs show other files, the root sends the cancel of the old
// question and then the new question of the docs group with its own commands, not after them.
#[test]
fn a_new_question_of_the_colors_cancels_the_old_one_first() {
    let mut app = tests::app();
    app.cfg.root = PathBuf::from("/r");
    new::start_has_disk(&mut app, &mut Commands::default());
    let session = app.state.session;
    let open = |app: &mut App, path: &str| {
        let msg = docs::Msg::Tabs(tabs::Msg::Of {
            session,
            msg: SessionMsg::Open(path.into()),
        });
        drop(docs_calls::docs_update(app, &mut Commands::default(), msg));
    };
    let asked = |cmds: &[Cmd]| {
        cmds.iter().find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Tabs {
                ask: tabs::Cmd::Whose { ticket, .. },
                ..
            }) = c
            {
                Some(*ticket)
            } else {
                None
            }
        })
    };
    open(&mut app, "a.md");
    let mut cmds = Commands::default();
    follow_whose(&mut app, &mut cmds);
    let first = asked(&cmds.root).expect("the first question");
    open(&mut app, "b.md");
    let mut cmds = Commands::default();
    follow_whose(&mut app, &mut cmds);
    let second = asked(&cmds.root).expect("the second question, with the commands of the root");
    let at = |want: &dyn Fn(&Cmd) -> bool| cmds.root.iter().position(want);
    let cancel = at(
        &|c| matches!(c, Cmd::Safe(SafeCmd::Cancel(Task::TabsWhose(s), t)) if *s == session && *t == first),
    );
    let question =
        at(&|c| matches!(c, Cmd::Docs(docs::Cmd::Tabs { session: s, .. }) if *s == session));
    assert!(
        second != first && cancel.is_some() && cancel < question,
        "{:?}",
        cmds.root
    );
    assert!(
        !cmds.files.iter().any(|c| matches!(c, Cmd::Docs(_))),
        "no question waits for the commands of the root"
    );
}
