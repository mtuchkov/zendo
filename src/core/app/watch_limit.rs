//! The question of the limit of the watches of the tree in the app (docs/zendo/files/files-watch.md):
//! the parent gives it its messages, its keys and its clicks, and types its command in the F5
//! terminal (COMP-3, COMP-5, FILES-106, FILES-107).
use super::{App, Commands, KeyCode, KeyEvent, Pointed, Target};
use crate::core::watch_limit::{Answer, Msg as LimitMsg, Out as LimitOut};

/// The words of the question of the limit that shows, from its view, for the screen and the
/// tests (VIEW-1).
pub fn limit_question(app: &App) -> Option<String> {
    app.watch_limit.view().question
}

/// A message of the question: a command goes into the first free terminal, typed and not run.
pub(crate) fn watch_limit_msg(app: &mut App, cmds: &mut Commands, msg: LimitMsg) {
    for out in app.watch_limit.update(msg, app.now.instant) {
        match out {
            // With every terminal busy, the command shows in the status bar instead.
            LimitOut::Type(command) if app.agent.cli().free_terminal().is_none() => {
                crate::core::app::info::flash(
                    app,
                    format!("all terminals run a command; to raise the limit, run: {command}"),
                )
            }
            LimitOut::Type(command) => {
                let put = crate::core::terms_io::choice::Msg::Put {
                    command,
                    run: false,
                };
                crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(put));
            }
            LimitOut::Tell(text) => crate::core::app::info::flash(app, text),
        }
    }
}

/// A key while the question is open: `yes` until the restart, `permanent` for good, `no` or `esc`
/// not now (FILES-105); the other keys do nothing.
pub(super) fn key_watch_limit(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let answer = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes) => Some(Answer::UntilRestart),
        Some(QuestionAct::Permanent) => Some(Answer::Permanent),
        Some(QuestionAct::No) => Some(Answer::NotNow),
        _ => (k.code == KeyCode::Esc).then_some(Answer::NotNow),
    };
    if let Some(answer) = answer {
        watch_limit_msg(app, cmds, LimitMsg::Answer(answer));
    }
}

/// A click on an answer of the question (FILES-105).
pub(super) fn click_watch_limit(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(answer) = p.find(|t| {
        if let Target::WatchLimitAnswer(answer) = t {
            Some(*answer)
        } else {
            None
        }
    }) {
        watch_limit_msg(app, cmds, LimitMsg::Answer(answer));
    }
}
