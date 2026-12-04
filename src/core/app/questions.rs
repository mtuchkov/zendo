//! The questions of the agent in the chat: the user picks a choice with the arrows, `space` and
//! `enter`, or types an own answer; `esc` stops the turn and cancels the question
//! (docs/zendo/activity.md: ACT-4, ACT-5, ACT-11).
use super::*;
use crate::agent::Question;

impl Thread {
    /// The question of the agent that waits for the user in this thread.
    pub fn asking(&self) -> Option<&Ask> {
        let at = self.items.last_question()?;
        if let Item::Question(a) = &self.items[at] { Some(a.as_ref()).filter(|a| !a.done) } else { None }
    }

}

/// The agent asks: the question goes into its thread, and the user who does not see the
/// session hears the bell and sees the blink (ACT-4, ACT-11).
pub(crate) fn on_question(app: &mut App, cmds: &mut Commands, key: String, request: u64, questions: Vec<Question>) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item { key: key.to_string(), item: Item::Question(Box::new(Ask::new(request, questions))), now: app.now.instant }));
    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        crate::core::app::attention::turn_ended(app, cmds, n);
    }
}

/// A key of the chat input while a question waits. True when the key went to the question.
pub(crate) fn question_key(app: &mut App, cmds: &mut Commands, k: &KeyEvent, act: Option<crate::keys::ChatAct>) -> bool {
    use crate::core::transcript::Choice;
    use crate::keys::ChatAct;
    let key = crate::core::app::info::key(app);
    let empty = crate::core::app::info::composer(app).input().is_empty();
    let toggle = app.keys.get::<crate::keys::QuestionAct>(k) == Some(crate::keys::QuestionAct::Toggle);
    let Some(a) = app.agent.threads().get(&key).and_then(Thread::asking) else { return false };
    let choice = match act {
        Some(ChatAct::Up) if empty => Choice::Up,
        Some(ChatAct::Down) if empty => Choice::Down,
        // The toggle key in the empty input picks a choice of a question with many answers.
        None if empty && toggle && a.current().is_some_and(|q| q.many) => Choice::Toggle,
        Some(ChatAct::Send | ChatAct::SendNow) if a.current().is_some() => Choice::Answer(super::chat::input(app, cmds, crate::core::app::ComposerMsg::TakeText).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Text(v) = o { Some(v) } else { None }).unwrap_or_default().trim().to_string()),
        _ => return false,
    };
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Choose { key, choice }));
    true
}

/// The turn stops: an open question of it is cancelled.
pub(crate) fn cancel_question(app: &mut App, cmds: &mut Commands, key: &str) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Choose { key: key.to_string(), choice: crate::core::transcript::Choice::Cancel }));
}
