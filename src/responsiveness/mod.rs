//! Responsiveness of actions (docs/zendo/responsiveness.md): the time that the user waits for the
//! result of each action of the keymap, from the read of its input event to the end of the draw of
//! the screen that shows the result. An action that starts work in the background, a search or a
//! question to the agent, waits for the end of that work (RESP-1). The app times an action
//! where it counts it (`count::did`, USAGE-1), so the code of an action holds no measurement code
//! (RESP-2, ADR 0024). Each action becomes an event of the telemetry log with its time (TELEM-1).

use crate::core::shared::telemetry::{Event, Trigger};
use crate::keys::{ACTIONS, Pane};
use chrono::Utc;
use std::collections::BTreeSet;
use std::mem;
use std::time::{Duration, Instant};

/// The longest wait for a result: after it, the event of the action has no time (RESP-9).
const LONGEST: Duration = Duration::from_secs(512);

/// One piece of work in the background that the user waits for (RESP-1). Each piece has its own
/// identity: a new search or the next question is other work.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Work {
    /// The walk of the files of the open find panel.
    Walk,
    /// The search of query `n` of the find panel.
    Search(u64),
    /// The answer of the agent to question `n` (`Outgoing::n`), in its turn or in the queue. The
    /// number is unique in the process, so a rename of the thread does not change the work.
    Answer(usize),
}

/// The time of a step of the app: on the clock that only goes forward, and on the clock of the
/// wall. The measurements read no clock: the caller brings the time (MSG-3).
#[derive(Clone, Copy, Debug)]
pub struct Stamp {
    pub instant: Instant,
    pub wall: chrono::DateTime<Utc>,
}

/// One run of an action, from the read of its input event.
struct Run {
    pane: Pane,
    name: &'static str,
    trigger: Trigger,
    from: Instant,
}

impl Run {
    /// The event of the run, with the time of its input event on the clock of the wall.
    fn event(&self, wait: Option<Duration>, now: Stamp) -> Event {
        let ago = chrono::Duration::from_std(now.instant.saturating_duration_since(self.from))
            .unwrap_or_default();
        Event {
            at: now.wall - ago,
            pane: self.pane,
            action: self.name,
            trigger: self.trigger,
            wait,
        }
    }
}

/// A run that waits for the end of the work that it started, and then for the write of the first
/// frame built after that end: the frame that shows its result (FRAME-7).
struct Held {
    run: Run,
    works: BTreeSet<Work>,
    frame: Option<u64>,
}

/// The runs of the actions of this zendo process that wait for their results, and the events of
/// the runs that got them.
#[derive(Default)]
pub struct Responsiveness {
    /// Off: no run and no event (TELEM-12).
    on: bool,
    /// The read of the input event that the next actions answer.
    input: Option<Instant>,
    /// The runs of that input.
    waiting: Vec<Run>,
    /// The runs of earlier inputs, which wait for the draw and for the end of their work.
    held: Vec<Held>,
    /// The work that ran when that input came or at the last draw.
    seen: BTreeSet<Work>,
    /// The events that the app takes for the log.
    ready: Vec<Event>,
    /// The number of the frames that the runtime built after messages (FRAME-6).
    frames: u64,
}

impl Responsiveness {
    /// The measurements on; `Default` is off, as in an app of a test.
    pub fn on() -> Responsiveness {
        Responsiveness {
            on: true,
            ..Responsiveness::default()
        }
    }

    /// On, unless `stats = false` (TELEM-12).
    pub fn for_process(on: bool) -> Responsiveness {
        if on {
            Responsiveness::on()
        } else {
            Responsiveness::default()
        }
    }

    /// The input thread read an input event at `at`; the work `now` runs before the loop handles
    /// it. The actions of the input before wait for the work that started since it.
    pub fn input(&mut self, at: Instant, now: &BTreeSet<Work>) {
        if self.on {
            self.close(now);
            self.input = Some(at);
        }
    }

    /// The actions of the last input wait for the work that started since that input (RESP-1).
    fn close(&mut self, now: &BTreeSet<Work>) {
        let started: BTreeSet<Work> = now.difference(&self.seen).cloned().collect();
        let mine = mem::take(&mut self.waiting).into_iter().map(|run| Held {
            run,
            works: started.clone(),
            frame: None,
        });
        self.held.extend(mine);
        self.seen = now.clone();
    }

    /// The action `name` of `pane` ran for the last input. Only an action of the keymap counts
    /// (USAGE-8). An action without an input gets its event at once, with no time.
    pub fn ran(&mut self, pane: Pane, name: &str, trigger: Trigger, now: Stamp) {
        let Some(act) = ACTIONS
            .iter()
            .find(|a| self.on && a.pane == pane && a.name == name)
        else {
            return;
        };
        let run = Run {
            pane,
            name: act.name,
            trigger,
            from: self.input.unwrap_or(now.instant),
        };
        match self.input {
            Some(_) => self.waiting.push(run),
            None => self.ready.push(run.event(None, now)),
        }
    }

    /// The runtime builds a frame after messages, while the work `works` runs in the background:
    /// the frame shows the result of each run whose work ended (FRAME-7). The frames are counted
    /// also when the measurements are off, so that the number of a frame is the same.
    pub fn framed(&mut self, works: &BTreeSet<Work>) {
        self.frames += 1;
        if !self.on {
            return;
        }
        self.close(works);
        self.input = None;
        let frame = self.frames;
        self.held
            .iter_mut()
            .filter(|h| h.frame.is_none() && h.works.is_disjoint(works))
            .for_each(|h| h.frame = Some(frame));
    }

    /// The number of the last frame built after messages.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The writer wrote at `at` a frame that is not older than frame `frame`. A run gets its event
    /// at the write of the first frame that shows its result, or with no time when it waited
    /// longer than 512 seconds (RESP-1, RESP-9, FRAME-7).
    pub fn drawn(&mut self, at: Stamp, frame: u64) {
        let waited = |h: &Held| at.instant.saturating_duration_since(h.run.from);
        let (done, held): (Vec<Held>, Vec<Held>) = mem::take(&mut self.held)
            .into_iter()
            .partition(|h| h.frame.is_some_and(|f| f <= frame) || waited(h) > LONGEST);
        let events = done
            .iter()
            .map(|h| h.run.event(Some(waited(h)).filter(|w| *w <= LONGEST), at));
        self.ready.extend(events);
        self.held = held;
    }

    /// At the exit: each run that still waits gets its event with no time (RESP-9).
    pub fn end(&mut self, now: Stamp) {
        let seen = self.seen.clone();
        self.close(&seen);
        let events = mem::take(&mut self.held)
            .into_iter()
            .map(|h| h.run.event(None, now));
        self.ready.extend(events);
    }

    /// The events of the runs that ended, for the log.
    pub fn take(&mut self) -> Vec<Event> {
        mem::take(&mut self.ready)
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
