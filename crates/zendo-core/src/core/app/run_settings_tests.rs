//! The settings of the run through the root: the answer of the question at the quit, and its
//! failures, which the words after the exit name.
use crate::core::app::new::tests;
use crate::core::app::{App, Cmd, Msg, query, step};
use crate::core::machine::run_settings::{Answer, Msg as RunMsg};
use crate::core::times;

fn send(app: &mut App, msg: RunMsg) -> Vec<Cmd> {
    step::update(app, Msg::RunSettings(msg), times::now())
}

// KEEP-9: after an answer whose write fails, the quit still goes on, and the words after the exit
// name the setting, the file and the error, as the screen is gone then.
#[test]
fn a_keep_that_fails_is_named_after_the_exit() {
    let mut app = tests::app();
    send(&mut app, RunMsg::Wider { code: false, by: 4 });
    send(&mut app, RunMsg::Quit { project: false });
    assert!(!query::quit(&app), "the question first");
    let cmds = send(&mut app, RunMsg::Answer(Answer::Profile));
    assert!(
        cmds.iter().any(|c| matches!(c, Cmd::KeepSettings { .. })),
        "{cmds:?}"
    );
    assert!(query::quit(&app), "the quit goes on");
    assert_eq!(query::exit_words(&app), None, "no answer yet");
    let failed = "the text width 80 is not kept: cannot write /c/config.toml: denied".to_string();
    drop(step::update(
        &mut app,
        Msg::kept(vec![failed.clone()]),
        times::now(),
    ));
    let words = query::exit_words(&app).unwrap_or_default();
    assert!(words.contains(&failed), "{words}");
}
