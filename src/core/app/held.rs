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
    /// The search of a link that the input waits for: only its latest answer counts (TICKET-1).
    link: Latest<()>,
    /// One of the answers is the open of a document.
    open: bool,
}

/// A message of the input that waits.
#[derive(Debug)]
pub enum Ask {
    /// The model asked the runtime for something that the next input comes after.
    Hold(Instant),
    /// A message came at this time: an input event while the model waits is kept.
    Input(Box<Msg>, At),
    /// One answer came.
    Answered,
    /// The model asked for the target of a link: the input waits for the answer of its ticket.
    Link(Instant),
    /// The answer of the search of a link with this ticket came.
    LinkAnswer(Ticket),
    /// The answer opens a document: the input waits until it shows; the document shows.
    ForOpen(Instant),
    Opened,
    /// The time is `now`: an answer that did not come in time is waited for no longer.
    Late(At),
    /// The input that waited plays now: the model gives it.
    Take,
    /// The input `rest` did not play, since an event asked for one more answer at `now`: it
    /// waits again, before the input that came since.
    Rest { rest: Vec<(Msg, At)>, now: Instant },
}

/// What the input that waits tells.
#[derive(Debug)]
pub enum Told {
    Nothing,
    /// The message is handled now: it is no input, or the model does not wait.
    Back(Box<Msg>),
    /// The last answer came, or it is late: the input that waited plays.
    Play,
    /// The input that waited, in its order.
    Input(Vec<(Msg, At)>),
    /// The ticket of the search of a link.
    Ticket(Ticket),
    /// The answer is of a search that the input waits for no longer: it changes nothing.
    Stale,
}

impl Held {
    pub fn update(&mut self, ask: Ask) -> Told {
        match ask {
            Ask::Hold(now) => {
                self.waits += 1;
                self.since.get_or_insert(now);
                Told::Nothing
            }
            Ask::Input(msg, at) if self.waits > 0 && matches!(*msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) => {
                self.input.push((*msg, at));
                Told::Nothing
            }
            Ask::Input(msg, _) => Told::Back(msg),
            Ask::Answered => {
                self.waits = self.waits.saturating_sub(1);
                if self.waits == 0 { Told::Play } else { Told::Nothing }
            }
            Ask::Link(now) => {
                self.since.get_or_insert(now);
                let (ticket, older) = self.link.start();
                // The answer of an older search counts no more: its wait is the wait of this one.
                self.waits += usize::from(older.is_none());
                Told::Ticket(ticket)
            }
            Ask::LinkAnswer(ticket) if self.link.resolve(ticket, ()) => self.update(Ask::Answered),
            Ask::LinkAnswer(_) => Told::Stale,
            Ask::ForOpen(now) if !self.open => {
                self.open = true;
                self.update(Ask::Hold(now))
            }
            Ask::Opened if std::mem::take(&mut self.open) => self.update(Ask::Answered),
            Ask::ForOpen(_) | Ask::Opened => Told::Nothing,
            Ask::Late(now) if self.since.is_some_and(|since| now.since(since) >= LIMIT) => {
                (self.waits, self.open) = (0, false);
                // A search that still runs is old now: its answer opens nothing (LINK-8).
                let (ticket, _) = self.link.start();
                self.link.resolve(ticket, ());
                Told::Play
            }
            Ask::Late(_) => Told::Nothing,
            Ask::Take => {
                self.since = None;
                Told::Input(std::mem::take(&mut self.input))
            }
            Ask::Rest { mut rest, now } => {
                rest.append(&mut self.input);
                self.since = self.since.or((!rest.is_empty()).then_some(now));
                self.input = rest;
                Told::Nothing
            }
        }
    }

    /// The time at which the input goes on without the answer.
    pub fn until(&self) -> Option<Instant> {
        self.since.map(|since| since + LIMIT)
    }

    fn waits(&self) -> bool {
        self.waits > 0
    }
}

/// An answer came and told `told`. While the document that the answer shows still opens, the
/// input waits for it too: the keys play on the document of the answer, not on the one that
/// the user left (TABS-11, LINK-8, DOC-12).
pub(crate) fn play_when_open(app: &mut App, cmds: &mut Commands, told: Told) {
    if app.docs.files().opening().is_some() {
        app.held.update(Ask::ForOpen(app.now.instant));
    } else if matches!(told, Told::Play) {
        play_held(app, cmds);
    }
}

/// The document that opened shows: the input that waited for it plays.
pub(crate) fn opened(app: &mut App, cmds: &mut Commands) {
    if matches!(app.held.update(Ask::Opened), Told::Play) {
        play_held(app, cmds);
    }
}

/// The input that waited plays in its order, each event with its own time. An event of the
/// input can ask for one more answer: the rest waits again.
pub(crate) fn play_held(app: &mut App, cmds: &mut Commands) {
    let now = app.now;
    let Told::Input(input) = app.held.update(Ask::Take) else { return };
    let mut input = input.into_iter();
    while !app.held.waits() {
        let Some((msg, at)) = input.next() else { break };
        // The commands of the step so far go first, in their order, as the runtime needs them.
        let before = std::mem::take(cmds);
        cmds.root = crate::core::app::step::update_into(app, before, msg, at);
    }
    app.held.update(Ask::Rest { rest: input.collect(), now: now.instant });
    app.now = now;
}
