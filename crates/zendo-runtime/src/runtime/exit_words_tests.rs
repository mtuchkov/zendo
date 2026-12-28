use super::with_settings;
use crate::core::app::{Cmd, Msg, step};
use crate::core::machine::run_settings::{Answer, Msg as RunMsg};
use crate::runtime::Engine;
use crate::runtime::platform::clock;
use crate::runtime::platform::program::Program;
use crate::runtime::test_app;

// KEEP-9: after an answer of the question at the quit whose write fails, the words after the exit
// name the setting, the file and the error, alone or after what the exit gave up; the engine gives
// them as what the exit gave up.
#[test]
fn the_words_after_the_exit_name_a_setting_that_is_not_kept() {
    let mut app = test_app::app();
    let mut cmds = Vec::new();
    for msg in [
        RunMsg::Wider { code: false, by: 4 },
        RunMsg::Quit { project: false },
        RunMsg::Answer(Answer::Profile),
    ] {
        cmds.extend(step::update(&mut app, Msg::RunSettings(msg), clock::now()));
    }
    assert!(
        cmds.iter().any(|c| matches!(c, Cmd::KeepSettings { .. })),
        "the answer keeps the width"
    );
    assert_eq!(with_settings(&app, None), None, "no answer yet");
    let failed = "the text width 80 is not kept: cannot write /c/config.toml: denied".to_string();
    step::update(&mut app, Msg::kept(vec![failed.clone()]), clock::now());
    assert_eq!(
        with_settings(&app, None),
        Some(format!("zendo ended, and {failed}"))
    );
    assert_eq!(
        with_settings(
            &app,
            Some("zendo ended before the write of a.md ended".into())
        ),
        Some(format!(
            "zendo ended before the write of a.md ended; {failed}"
        ))
    );
    let engine = Engine::new(app);
    assert_eq!(
        engine.given_up(None, Vec::new(), &[]),
        Some(format!("zendo ended, and {failed}"))
    );
}
