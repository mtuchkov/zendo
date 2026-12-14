//! The colors of the tabs without the runtime.
use super::*;

// TABS-6, TABS-21, TABS-22: the key of a tab names its file with no `.` and no `name/..`: a path
// that goes out of the repository through `..` is outside, one that stays in it is a path of it.
#[test]
fn a_key_has_no_dot_dot() {
    let cfg = Config { root: PathBuf::from("/r"), notes_dir: PathBuf::from("/r/docs/notes"), ..Config::default() };
    let machine = crate::core::app::Machine::default();
    let app = crate::core::app::new::init(cfg, &crate::setup::config::UserConfig::default(), machine, crate::testing::now(), crate::testing::identity(), false).0;
    assert_eq!(crate::core::app::version::doc_key(&app, Path::new("/r/docs/zendo/../a.md")), "docs/a.md");
    assert_eq!(crate::core::app::version::doc_key(&app, Path::new("/r/docs/./a.md")), "docs/a.md");
    assert_eq!(crate::core::app::version::doc_key(&app, Path::new("/r/docs/../../o.md")), "/o.md");
    assert!(crate::core::app::note_tabs::tab_outside(&app, "docs/../../o.md"), "the path goes out of the repository");
    assert!(!crate::core::app::note_tabs::tab_outside(&app, "docs/../a.md"));
    assert_eq!(crate::core::app::version::lexical(Path::new("/../a/./b/../c")), PathBuf::from("/a/c"));
    assert_eq!(crate::core::app::version::lexical(Path::new("../a/../../b")), PathBuf::from("../../b"));
}

// TICKET-7, TABS-13: the tabs of the saved state replace the tabs of the model: the question of
// the tabs that go is cancelled, so that its late answer finds no field that waits.
#[test]
fn replaced_tabs_cancel_their_question() {
    let mut app = crate::core::app::new::tests::app();
    app.cfg.root = PathBuf::from("/r");
    let mut cmds = Commands::default();
    let tabs = |msg| crate::core::docs::Msg::Tabs(crate::core::tabs::Msg::Of { session: 0, msg });
    drop(crate::core::app::docs_calls::docs_update(&mut app, &mut cmds, tabs(crate::core::tabs::SessionMsg::Open("a.md".into()))));
    let files = crate::core::tabs::whose::Files { checkout: PathBuf::from("/r"), tabs: vec![("a.md".into(), PathBuf::from("/r/a.md"))], ..Default::default() };
    let outs = crate::core::app::docs_calls::docs_update(&mut app, &mut cmds, tabs(crate::core::tabs::SessionMsg::Whose(crate::core::tabs::whose::Msg::Follow(files))));
    let ticket = outs.into_iter().find_map(|o| if let crate::core::docs::Out::Tabs(crate::core::tabs::Out::Ask { ask: crate::core::tabs::Cmd::Whose { ticket, .. }, .. }) = o { Some(ticket) } else { None }).expect("a question");
    let mut cmds = Commands::default();
    crate::core::app::new::state_loaded(&mut app, &mut cmds, crate::core::app::Saved { state: Box::default(), logs: Box::default() });
    let cancelled = cmds.into_vec().into_iter().any(|c| matches!(c, Cmd::Cancel(crate::core::app::Task::TabsWhose(0), t) if t == ticket));
    assert!(cancelled, "the question of the tabs that went is cancelled");
}
