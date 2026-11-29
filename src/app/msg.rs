//! The one input of the core (chapter 2 of the zendo book): each event from outside is a message,
//! a value that says what occurred, and each message goes into `update` (MSG-1, MSG-2, MSG-5).
//! The runtime brings the time with the message; the core reads no clock (MSG-3).
use super::*;

/// What can change the state. A message holds data only (MSG-6).
#[derive(Debug)]
pub enum Msg {
    Key(KeyEvent),
    Paste(String),
    Mouse(MouseEvent),
    /// The terminal got or lost the focus.
    Focus(bool),
    Agent(Event),
    /// The poll of the services, until each of them is a subscription.
    Tick,
    /// The find worker has results.
    Found,
    /// The short timer of a drag at the edge of the transcript.
    Pulse,
    /// The write of the saved state ended; the failure, if it failed (COMMAND-2).
    StateSaved(Option<String>),
}

impl Msg {
    /// The type of the message, for the records of the time budget (BUDGET-3).
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Key(_) => "Key",
            Msg::Paste(_) => "Paste",
            Msg::Mouse(_) => "Mouse",
            Msg::Focus(_) => "Focus",
            Msg::Agent(_) => "Agent",
            Msg::Tick => "Tick",
            Msg::Found => "Found",
            Msg::Pulse => "Pulse",
            Msg::StateSaved(_) => "StateSaved",
        }
    }
}

/// The time of a message, as the runtime read it: on the clock that only goes forward, and on the
/// calendar of the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub instant: Instant,
    pub local: chrono::DateTime<Local>,
}

impl At {
    /// The time from `earlier` to this time; zero if `earlier` is later.
    pub fn since(&self, earlier: Instant) -> Duration {
        self.instant.saturating_duration_since(earlier)
    }

    pub fn today(&self) -> chrono::NaiveDate {
        self.local.date_naive()
    }
}

impl App {
    /// The only way into the state: the message changes it, and the commands that it asks for go
    /// back to the runtime (MSG-2, COMMAND-6).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Cmd> {
        self.now = at;
        self.files.today = at.today();
        match msg {
            Msg::Key(key) => self.on_key(key),
            Msg::Paste(text) => self.on_paste(text),
            Msg::Mouse(event) => self.on_mouse(event),
            Msg::Focus(focused) => self.on_focus(focused),
            Msg::Agent(event) => self.on_agent(event),
            Msg::Tick => self.tick(),
            Msg::Found => self.poll_find(),
            Msg::Pulse => self.edge_scroll(),
            Msg::StateSaved(failure) => self.state_saved(failure),
        }
        std::mem::take(&mut self.out)
    }

    /// FAIL-1: a write of the saved state that fails shows once, until a write passes again.
    fn state_saved(&mut self, failure: Option<String>) {
        let failed = failure.is_some();
        if let Some(error) = failure.filter(|_| !self.state_failed) {
            self.flash(format!("the state of zendo is not saved: {error}"));
        }
        self.state_failed = failed;
    }
}
