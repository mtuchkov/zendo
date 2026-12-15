//! The tell of the output of the music (LOFI-3, ASYNC-1, S81-49): the runtime hears each change of
//! whether the output plays. Only the control of the last start tells, and each tell says the
//! state of its control as it is at the tell, one tell at a time: the last tell is the state.
use std::sync::{Arc, Mutex, PoisonError};

/// Hears that the output plays now, or does not (LOFI-3).
pub type Tell = Arc<dyn Fn(bool) + Send + Sync>;

/// The one that hears the output, shared by the controls of the player. Its lock is held for a
/// compare and the call of `tell`, which only sends a message; the audio thread does not take it.
pub(super) struct Teller {
    tell: Tell,
    /// The number of the last start, and what the tells said last.
    told: Mutex<(u64, bool)>,
}

impl Teller {
    pub(super) fn new(tell: Tell) -> Arc<Teller> {
        Arc::new(Teller {
            tell,
            told: Mutex::new((0, false)),
        })
    }

    /// A new start, with its number: the model takes its output as closed until it opens.
    pub(super) fn restart(&self) -> u64 {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        *told = (told.0 + 1, false);
        told.0
    }

    /// The control of the start `start` reports: when it is the last start and `open` says
    /// something new now, the tell says it.
    pub(super) fn report(&self, start: u64, open: impl Fn() -> bool) {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        let now = open();
        if told.0 == start && told.1 != now {
            told.1 = now;
            (self.tell)(now);
        }
    }
}
