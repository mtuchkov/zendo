use crate::core::agent;
use std::time::Duration;

// BG-3, FAIL-1, COMMAND-8, #354: a refused stop whose line of the log fails: the refusal shows,
// and the failure of the log waits for it, so the user sees both.
#[test]
fn a_refused_stop_whose_log_fails_shows_both() {
    use super::{App, Commands};
    use crate::core::app::events::agent_msg;
    use crate::core::app::new::tests;
    use crate::core::screen::status::{self, FLASH};
    use crate::core::shared::LogFailure;
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let refused = agent::Msg::from(agent::Stop::refused(1, "npm run dev".into()));
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    agent_msg(&mut app, &mut cmds, refused);
    agent_msg(
        &mut app,
        &mut cmds,
        agent::Msg::from(agent::Stop::log_failed(failure.clone())),
    );
    let said = |app: &App| app.status.view().said.unwrap_or_default();
    let text = "zendo did not stop npm run dev: its group 1 is not a background process";
    assert_eq!(said(&app), text, "the refusal stays in sight");
    let later = app.now.instant + FLASH + Duration::from_millis(1);
    app.status.update(status::Msg::Tick, later);
    assert_eq!(
        said(&app),
        failure.words(),
        "the failure of the log shows after it"
    );
}

// FAIL-1, COMMAND-8, COMP-3, #354: one broken log file shows once in a run: the failure of the
// log of the start shows, and the failure of the log of a stop, which the background processes
// pass up, shows nothing new.
#[test]
fn a_broken_log_shows_once_for_the_start_and_the_stops() {
    use super::{App, Commands};
    use crate::core::app::events::agent_msg;
    use crate::core::app::new::tests;
    use crate::core::screen::status::{self, FLASH};
    use crate::core::shared::LogFailure;
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    agent_msg(
        &mut app,
        &mut cmds,
        agent::Msg::from(agent::LogLines::failed(failure.clone())),
    );
    let said = |app: &App| app.status.view().said.unwrap_or_default();
    assert_eq!(
        said(&app),
        failure.words(),
        "the failure of the start shows"
    );
    app.status
        .update(status::Msg::Say("one".into()), app.now.instant);
    agent_msg(
        &mut app,
        &mut cmds,
        agent::Msg::from(agent::Stop::log_failed(failure.clone())),
    );
    let later = app.now.instant + FLASH + Duration::from_millis(1);
    app.status.update(status::Msg::Tick, later);
    assert_eq!(said(&app), "", "the failure of the stop shows nothing new");
}
