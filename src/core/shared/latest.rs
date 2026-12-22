//! A field that a command fills keeps only the answer to its latest request (chapter 12 of the
//! zendo book; TICKET-1, TICKET-2).
//!
//! A value can have a second source that is not an answer to a request: a text that zendo wrote
//! itself. Such a value takes a ticket of its own and answers it at once.
//! `resolve` stays the only way in for an answer, and a request that still waits is old.
//!
//! Events can edit data that came with an answer. That data lives inside the value, so the types
//! cannot hold it without its answer (MODEL-6), and `edit` changes it in place (TICKET-12).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

impl Ticket {
    /// The number of the ticket, for a service that names its requests by numbers, as a language
    /// server does; a number makes no ticket, so `resolve` stays the only way in.
    pub fn number(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Latest<T> {
    value: T,
    waiting: Option<Ticket>,
    next: u64,
}

impl<T> Latest<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            waiting: None,
            next: 0,
        }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    /// The value, for an edit in place by an event. It replaces no answer: a request that waits
    /// still waits, and its answer takes the place of the edited value (TICKET-12).
    pub fn edit(&mut self) -> &mut T {
        &mut self.value
    }

    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// The ticket of the request that waits.
    pub fn waiting(&self) -> Option<Ticket> {
        self.waiting
    }

    /// The ticket of a new request, and the ticket of the request that it replaces, which the
    /// caller cancels (TICKET-4, TICKET-6).
    pub fn start(&mut self) -> (Ticket, Option<Ticket>) {
        let ticket = Ticket(self.next);
        self.next += 1;
        (ticket, self.waiting.replace(ticket))
    }

    /// The request that waits ends with no answer: the thing that it asked for is gone. Its
    /// ticket, which the caller cancels; a late answer to it is old (TICKET-1, TICKET-7).
    pub fn cancel(&mut self) -> Option<Ticket> {
        self.waiting.take()
    }

    /// Writes the answer only if it is for the latest request (TICKET-5). It is the only way in
    /// for an answer (TICKET-2); `edit` is for the events that change what an answer gave.
    pub fn resolve(&mut self, ticket: Ticket, value: T) -> bool {
        if self.waiting != Some(ticket) {
            return false;
        }
        self.waiting = None;
        self.value = value;
        true
    }
}

#[cfg(test)]
#[path = "latest_tests.rs"]
mod tests;
