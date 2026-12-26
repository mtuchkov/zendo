//! The questions of the agent in the chat: the user picks a choice with the arrows, `space` and
//! `enter`, or types an own answer; `esc` stops the turn and cancels the question
//! (docs/zendo/activity.md: ACT-4, ACT-5, ACT-11).
use super::{App, Ask, Commands, Item, KeyEvent};
use crate::core::agent;
use crate::core::app::{attention, events, info, side_info};
use crate::keys;
use crate::keys::QuestionAct;

/// The agent asks: the question goes into its thread, and the user who does not see the
/// session hears the bell and sees the blink; a fork blinks with no bell (ACT-4, ACT-11,
/// ATTN-13).
pub(in crate::core) fn on_question(app: &mut App, cmds: &mut Commands, key: String, ask: Box<Ask>) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::thread_item(key.clone(), Item::Question(ask)),
    );
    attention::calls(app, cmds, &key);
}

/// A key of the chat input while a question waits. True when the key went to the question.
pub(in crate::core) fn question_key(
    app: &mut App,
    cmds: &mut Commands,
    k: &KeyEvent,
    act: Option<keys::ChatAct>,
) -> bool {
    use crate::keys::ChatAct;
    use agent::AnswerKey;
    let toggle = app.keys.get::<QuestionAct>(k) == Some(QuestionAct::Toggle);
    let act = match act {
        Some(ChatAct::Up) => AnswerKey::Up,
        Some(ChatAct::Down) => AnswerKey::Down,
        Some(ChatAct::Send | ChatAct::SendNow) => AnswerKey::Send,
        // The toggle key picks a choice of a question with many answers.
        None if toggle => AnswerKey::Toggle,
        _ => return false,
    };
    // The group decides with its question and its input whether the key goes to the question.
    let key = agent::InputWish::QuestionKey {
        key: info::key(app),
        slot: side_info::input_slot(app),
        act,
    };
    let outs = events::agent_update(app, cmds, agent::Msg::Wish(agent::Wish::Input(key)));
    let took = outs
        .iter()
        .any(|o| matches!(o, agent::Out::Told(agent::Told::QuestionTook)));
    events::agent_said(app, cmds, outs);
    took
}

/// The turn stops: an open question of it is cancelled.
pub(in crate::core) fn cancel_question(app: &mut App, cmds: &mut Commands, key: &str) {
    events::agent_msg(app, cmds, agent::Msg::question_cancel(key.to_string()));
}
