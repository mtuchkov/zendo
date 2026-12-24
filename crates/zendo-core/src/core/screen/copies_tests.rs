//! The copies alone (COMP-4).
use super::{Cmd, Copies, Msg, Out, Shown};

// COMP-4, PANES-13: the last text that a step copied goes to the runtime as the command of the
// copies.
#[test]
fn a_copy_asks_the_runtime() {
    let mut copies = Copies::default();
    let outs = copies.update(Msg::Copy("word".into()));
    assert_eq!(outs, [Out::Do(Cmd::Copy("word".into()))]);
    assert_eq!(copies, Copies::default(), "a copy changes no state");
}

// COMMAND-8, FAIL-1, FAIL-6: a copy that no tool takes shows once in a run, with the tools and
// what fixes it; a second failure shows nothing new, as no success comes to end the first.
#[test]
fn a_copy_that_no_tool_takes_shows_once() {
    let mut copies = Copies::default();
    let failed = || Msg::Failed {
        tools: vec!["pbcopy".into(), "xsel".into()],
    };
    let text = "the copy went only to the terminal: no clipboard tool took it; install one of pbcopy, xsel";
    assert_eq!(copies.update(failed()), [Out::Tell(text.into())]);
    assert_eq!(copies.view(), Shown { failed: true });
    assert!(
        copies.update(failed()).is_empty(),
        "a second failure shows nothing new"
    );
}
