//! The questions of the agent in the chat: the user picks a choice with the arrows, `space` and
//! `enter`, or types an own answer; `esc` stops the turn and cancels the question
//! (docs/zendo/activity.md: ACT-4, ACT-5, ACT-11).
use super::*;
use crate::agent::{Pick, Question};

/// A question of the agent in a thread, and what the user picked so far.
#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub request: u64,
    pub questions: Vec<Question>,
    pub picks: Vec<Pick>,
    /// The question that the user answers now.
    pub at: usize,
    /// The choice under the cursor.
    pub cursor: usize,
    /// The answer went to the agent, or the user cancelled the question.
    pub done: bool,
}

impl Ask {
    pub fn new(request: u64, questions: Vec<Question>) -> Self {
        let picks = vec![Pick::default(); questions.len()];
        Ask { request, questions, picks, ..Default::default() }
    }

    /// The question that waits for the user.
    pub fn current(&self) -> Option<&Question> {
        self.questions.get(self.at).filter(|_| !self.done)
    }
}

impl Thread {
    /// The question of the agent that waits for the user in this thread.
    pub fn asking(&self) -> Option<&Ask> {
        self.items.iter().rev().find_map(|it| if let Item::Question(a) = it { Some(a.as_ref()) } else { None }).filter(|a| !a.done)
    }

}

/// The agent asks: the question goes into its thread, and the user who does not see the
/// session hears the bell and sees the blink (ACT-4, ACT-11).
pub(crate) fn on_question(app: &mut App, cmds: &mut Commands, key: String, request: u64, questions: Vec<Question>) {
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item { key: key.to_string(), item: Item::Question(Box::new(Ask::new(request, questions))), now: app.now.instant }));
    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        crate::app::attention::turn_ended(app, cmds, n);
    }
}

/// A key of the chat input while a question waits. True when the key went to the question.
pub(crate) fn question_key(app: &mut App, cmds: &mut Commands, k: &KeyEvent, act: Option<crate::keys::ChatAct>) -> bool {
    use crate::core::transcript::Choice;
    use crate::keys::ChatAct;
    let key = crate::app::info::key(app);
    let empty = crate::app::info::composer(app).input().is_empty();
    let toggle = app.keys.get::<crate::keys::QuestionAct>(k) == Some(crate::keys::QuestionAct::Toggle);
    let Some(a) = app.agent.threads.get(&key).and_then(Thread::asking) else { return false };
    let choice = match act {
        Some(ChatAct::Up) if empty => Choice::Up,
        Some(ChatAct::Down) if empty => Choice::Down,
        // The toggle key in the empty input picks a choice of a question with many answers.
        None if empty && toggle && a.current().is_some_and(|q| q.many) => Choice::Toggle,
        Some(ChatAct::Send | ChatAct::SendNow) if a.current().is_some() => Choice::Answer(super::chat::input(app, cmds, crate::app::ComposerMsg::TakeText).into_iter().find_map(|o| if let crate::app::ComposerOut::Text(v) = o { Some(v) } else { None }).unwrap_or_default().trim().to_string()),
        _ => return false,
    };
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Choose { key, choice }));
    true
}

/// The turn stops: an open question of it is cancelled.
pub(crate) fn cancel_question(app: &mut App, cmds: &mut Commands, key: &str) {
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Choose { key: key.to_string(), choice: crate::core::transcript::Choice::Cancel }));
}
