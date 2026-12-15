//! The questions of the agent in the chat: the user picks a choice with the arrows, `space` and
//! `enter`, or types an own answer; `esc` stops the turn and cancels the question
//! (docs/zendo/activity.md: ACT-4, ACT-5, ACT-11).
use super::{App, Ask, Commands, Item, KeyEvent, SESSIONS, Thread, session_key};
use crate::agent::Question;
use crate::core::app::{attention, events, info};
use crate::core::{agent, transcript};
use crate::keys;
use crate::keys::QuestionAct;

/// The agent asks: the question goes into its thread, and the user who does not see the
/// session hears the bell and sees the blink (ACT-4, ACT-11).
pub(crate) fn on_question(
    app: &mut App,
    cmds: &mut Commands,
    key: String,
    request: u64,
    questions: Vec<Question>,
) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Item {
            key: key.to_string(),
            item: Item::Question(Box::new(Ask::new(request, questions))),
            now: app.now.instant,
        }),
    );
    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        attention::turn_ended(app, cmds, n);
    }
}

/// A key of the chat input while a question waits. True when the key went to the question.
pub(crate) fn question_key(
    app: &mut App,
    cmds: &mut Commands,
    k: &KeyEvent,
    act: Option<keys::ChatAct>,
) -> bool {
    use crate::core::transcript::Choice;
    use crate::keys::ChatAct;
    let key = info::key(app);
    let empty = info::composer(app).input().is_empty();
    let toggle = app.keys.get::<QuestionAct>(k) == Some(QuestionAct::Toggle);
    let Some(a) = app.agent.threads().get(&key).and_then(Thread::asking) else {
        return false;
    };
    let choice = match act {
        Some(ChatAct::Up) if empty => Choice::Up,
        Some(ChatAct::Down) if empty => Choice::Down,
        // The toggle key in the empty input picks a choice of a question with many answers.
        None if empty && toggle && a.current().is_some_and(|q| q.many) => Choice::Toggle,
        Some(ChatAct::Send | ChatAct::SendNow) if a.current().is_some() => {
            Choice::Answer(super::chat::take_text(app, cmds).trim().to_string())
        }
        _ => return false,
    };
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Choose { key, choice }),
    );
    true
}

/// The turn stops: an open question of it is cancelled.
pub(crate) fn cancel_question(app: &mut App, cmds: &mut Commands, key: &str) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Choose {
            key: key.to_string(),
            choice: transcript::Choice::Cancel,
        }),
    );
}
