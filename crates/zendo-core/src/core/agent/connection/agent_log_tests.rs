//! The log of the start alone (COMP-4).
use super::{AgentLog, Cmd, Msg, Out, Shown};
use crate::core::shared::LogFailure;

// COMP-4, TRUST-10: the lines of the start go to the runtime as the command of the log.
#[test]
fn the_lines_of_the_start_ask_the_runtime() {
    let mut log = AgentLog::default();
    let lines = vec!["zendo: trusted".to_string()];
    assert_eq!(
        log.update(Msg::Append(lines.clone())),
        [Out::Do(Cmd::Append(lines))]
    );
    assert_eq!(log, AgentLog::default(), "an append changes no state");
}

// COMMAND-8, FAIL-1, FAIL-6, #354: a line that does not go into the log shows once in a run, with
// the log file; a second failure shows nothing new, as no success comes to end the first.
#[test]
fn a_line_that_does_not_go_into_the_log_shows_once() {
    let mut log = AgentLog::default();
    let failed = || {
        Msg::Failed(LogFailure {
            file: "/repo/.zendo/agent.log".into(),
            error: "Not a directory".into(),
        })
    };
    let text = "zendo cannot write its log /repo/.zendo/agent.log: Not a directory";
    assert_eq!(log.update(failed()), [Out::Tell(text.into())]);
    assert_eq!(log.view(), Shown { failed: true });
    assert!(
        log.update(failed()).is_empty(),
        "a second failure shows nothing new"
    );
}
