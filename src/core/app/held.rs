//! Input that waits for an answer of the runtime. The paste key asks the runtime for the
//! clipboard, and a paste into the chat asks whether the text names dropped files; the keys
//! that come before the answer must act after the paste, as when the read was in the step of
//! the key. The model keeps them and plays them when the answer came (TEXT-18).
use super::*;

/// The longest wait for the answer: after it, the keys go on without it.
const LIMIT: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Held {
    /// The answers that the input waits for.
    waits: usize,
    /// Since when it waits.
    since: Option<Instant>,
    /// The keys, pastes and mouse events that came since, with their times.
    input: Vec<(Msg, At)>,
}

impl Held {
    /// The model asked the runtime for something that the next input comes after.
    pub fn hold(&mut self, now: Instant) {
        self.waits += 1;
        self.since.get_or_insert(now);
    }

    /// An input event while the model waits is kept: none comes back. Each other message, and
    /// each one while the model does not wait, comes back to be handled now.
    pub fn back(&mut self, msg: Msg, at: At) -> Option<Msg> {
        if self.waits > 0 && matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) {
            self.input.push((msg, at));
            return None;
        }
        Some(msg)
    }

    /// One answer came. True when it was the last one: the input that waited plays.
    pub fn answered(&mut self) -> bool {
        self.waits = self.waits.saturating_sub(1);
        self.waits == 0
    }

    /// The answer did not come in time: true once, and the input goes on without it.
    pub fn late(&mut self, now: At) -> bool {
        let late = self.since.is_some_and(|since| now.since(since) >= LIMIT);
        if late {
            self.waits = 0;
        }
        late
    }

    /// The time at which the input goes on without the answer.
    pub fn until(&self) -> Option<Instant> {
        self.since.map(|since| since + LIMIT)
    }

    fn waits(&self) -> bool {
        self.waits > 0
    }
}

impl App {
    /// The input that waited plays in its order, each event with its own time. An event of the
    /// input can ask for one more answer: the rest waits again.
    pub(crate) fn play_held(&mut self) {
        self.held.since = None;
        let now = self.now;
        let mut input = std::mem::take(&mut self.held.input).into_iter();
        while !self.held.waits() {
            let Some((msg, at)) = input.next() else { break };
            let commands = self.update(msg, at);
            self.out.extend(commands);
        }
        let rest: Vec<(Msg, At)> = input.chain(std::mem::take(&mut self.held.input)).collect();
        self.held.since = self.held.since.or((!rest.is_empty()).then_some(now.instant));
        self.held.input = rest;
        self.now = now;
    }
}


