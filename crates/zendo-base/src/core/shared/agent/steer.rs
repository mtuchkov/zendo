//! What the core and the runtime pass about the messages that the user sends while the agent
//! answers (docs/zendo/chat-during-an-answer.md, ADR 0055): the way of a message, what the agent
//! can do with it, and the wire form of a steering request that the core decides (CORE-3).
use super::Attachment;

/// How the user sent a message: `chat.send`, `chat.steer_now` or `chat.send_now` (CLAUDE-72).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    /// `chat.send`: the agent reads it in the turn when the commands that run now end (INTER-1).
    Send,
    /// `chat.steer_now`: the agent reads at once all that waits, then this (INTER-7).
    SteerNow,
    /// `chat.send_now`: it waits for the end of the turn (CLAUDE-66).
    #[default]
    Later,
}

/// What the agent can do with a message during a turn: the core decides it from the profile of
/// the agent and from what the agent announced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Steering {
    /// Claude through the adapter of zendo: it holds a message and hands it over at the next tool
    /// step, and reports each hand-over and each drop (CLAUDE-75).
    Hold,
    /// Codex: it takes a message at once and reads it at its next step (CLAUDE-79).
    NextStep,
    /// Claude with another adapter: it cannot steer, and the urgent send needs the adapter of
    /// zendo (CLAUDE-78).
    NoAdapter,
    /// Any other agent: it cannot steer (INTER-8, CLAUDE-14).
    #[default]
    Cannot,
}

impl Steering {
    /// The agent takes a message during a turn (INTER-1).
    pub fn steers(self) -> bool {
        matches!(self, Steering::Hold | Steering::NextStep)
    }
}

/// The priority of a steering request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    /// At the next step of the agent (`chat.send`).
    Next,
    /// At once (`chat.steer_now`).
    Now,
}

/// A text with its attachments, as one part of a steering request.
#[derive(Clone, Debug, PartialEq)]
pub struct SteerText {
    pub text: String,
    pub attach: Vec<Attachment>,
}

/// The part of a steering request that only the adapter of zendo reads (ADR 0055).
#[derive(Clone, Debug, PartialEq)]
pub enum ZendoMeta {
    /// The id of the message that the adapter holds.
    Id(String),
    /// The messages that wait, in the order sent: the id of a message that the adapter holds, or
    /// the id and the text of a message that zendo holds.
    Sequence(Vec<(String, Option<SteerText>)>),
}

/// The answer of the agent to a steering request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SteerOutcome {
    /// The adapter of zendo holds the message until the next tool step.
    Held,
    /// The agent took the message.
    Injected,
    /// No turn runs: the message goes as the next question.
    PromptRequired,
    /// The agent did not take the message (CLAUDE-82).
    Failed,
}

/// The id of the message with the number `n` on the wire: unique in the zendo process, so also in
/// the session of the agent.
pub fn wire_id(n: usize) -> String {
    format!("z{n}")
}
