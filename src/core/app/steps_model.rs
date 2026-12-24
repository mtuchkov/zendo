//! The model of the read of the file of a step click that waits for its answer (INTER-9,
//! TICKET-1): the root asks and opens with it (`steps.rs`).
use crate::core::app::{Latest, Ticket};

/// The read of the file of the latest click on a step, and the view of that click. The file opens
/// only in the view of its click: an answer that comes after the user changed the view, by any
/// key, panel or overlay, opens nothing (INTER-9, TICKET-1, A5R-40).
#[derive(Debug, Default)]
pub struct StepWait {
    latest: Latest<Option<super::View>>,
}

/// A message of the read that waits.
#[derive(Debug)]
pub(in crate::core) enum StepMsg {
    /// A click on the file of a step, in this view.
    Click(super::View),
    /// The user went elsewhere: the read that waits ends with no answer.
    Cancel,
    /// The answer of the read with this ticket came, and this is the view now.
    Answer(Ticket, super::View),
}

/// What the read that waits tells.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::core) enum StepOut {
    /// The ticket of the new read, and the ticket of the read that it replaces, which is
    /// cancelled (TICKET-6).
    Ticket(Ticket, Option<Ticket>),
    /// The read that waited, which is cancelled; none when no read waited (TICKET-7).
    Cancelled(Option<Ticket>),
    /// The answer counts: it is of the latest click, and the view is the view of the click.
    Counts(bool),
}

impl StepWait {
    pub(in crate::core) fn update(&mut self, msg: StepMsg) -> StepOut {
        match msg {
            StepMsg::Click(view) => {
                let (ticket, replaced) = self.latest.start();
                *self.latest.edit() = Some(view);
                StepOut::Ticket(ticket, replaced)
            }
            StepMsg::Cancel => {
                *self.latest.edit() = None;
                StepOut::Cancelled(self.latest.cancel())
            }
            StepMsg::Answer(ticket, now) => {
                let clicked = self.latest.value().clone();
                StepOut::Counts(self.latest.resolve(ticket, None) && clicked == Some(now))
            }
        }
    }
}
