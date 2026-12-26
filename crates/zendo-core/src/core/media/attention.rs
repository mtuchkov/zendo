//! The attention of the user as a component (COMP-1, COMP-4; docs/zendo/attention.md): the bell
//! and the blink of a slot whose turn or command ended while the user did not see it, the blink
//! of a fork through the slot of its parent, and the sound setting. Whether the user sees a slot
//! or a fork, where the blink of a fork shows, and how the call sounds, the parent knows (COMP-7).
use std::path::PathBuf;
use std::time::Instant;

/// The bell, the blinks, the sound setting, and the focus of the terminal.
pub struct Attention {
    /// The bell rings (ATTN-1); the config sets it, the sound button changes it (ATTN-8, ATTN-9).
    sound: bool,
    /// The config file that the sound button writes.
    config: PathBuf,
    /// The terminal has the focus; without focus events, always (ATTN-11).
    focused: bool,
    /// The bells that zendo rang.
    bells: usize,
    /// For each slot, the sessions and then the terminals: since when its button blinks. A slot
    /// past them, a fork, does not blink by its id: a fork has no slot button.
    blink: Vec<Option<Instant>>,
    /// The forks that blink: the zendo session id of each, the slot of its parent, and since when
    /// it blinks (ATTN-13).
    forks: Vec<(usize, usize, Instant)>,
    /// The slots that the screen showed at the last look of the parent (ATTN-4).
    shown: Vec<usize>,
    /// The forks that the screen showed, and the open forks, at the last look of the parent
    /// (ATTN-13); none before the first one.
    shown_forks: Option<(Vec<usize>, Vec<usize>)>,
}

impl Attention {
    pub fn sound(&self) -> bool {
        self.sound
    }

    pub fn config(&self) -> &PathBuf {
        &self.config
    }

    pub fn focused(&self) -> bool {
        self.focused
    }

    pub fn bells(&self) -> usize {
        self.bells
    }

    /// The model with the setting `sound` of the config, on without it (ATTN-9), that saves the
    /// setting in the file `config` (ATTN-8), for `slots` slots of the sessions and the
    /// terminals, which the parent counts.
    pub fn new(sound: Option<bool>, config: PathBuf, slots: usize) -> Self {
        Attention {
            sound: sound.unwrap_or(true),
            config,
            focused: true,
            bells: 0,
            blink: vec![None; slots],
            forks: Vec::new(),
            shown: Vec::new(),
            shown_forks: None,
        }
    }

    /// The slots that the screen showed at the last look: with the focus, their blinks end (ATTN-4,
    /// ATTN-11).
    fn look_slots(&mut self) {
        if self.focused {
            for n in self.shown.clone() {
                self.stop(n);
            }
        }
    }

    /// The forks that the screen showed, and the open forks, at the last look: with the focus, the
    /// blinks of the forks on it end; the blink of a fork that closed ends also without it
    /// (ATTN-11, ATTN-13).
    fn look_forks(&mut self) {
        let Some((seen, open)) = &self.shown_forks else {
            return;
        };
        let focused = self.focused;
        let blinks = |f: &usize| open.contains(f) && !(focused && seen.contains(f));
        self.forks.retain(|(f, ..)| blinks(f));
    }

    /// Start the blink of slot `n`; a blink that runs keeps its start. `LookAgain` when a blink
    /// starts now.
    fn start(&mut self, n: usize, now: Instant) -> Option<Out> {
        let b = self.blink.get_mut(n)?;
        let new = b.is_none();
        b.get_or_insert(now);
        new.then_some(Out::LookAgain)
    }

    fn stop(&mut self, n: usize) {
        if let Some(b) = self.blink.get_mut(n) {
            *b = None;
        }
    }

    pub fn since(&self, n: usize) -> Option<Instant> {
        self.blink.get(n).copied().flatten()
    }

    pub fn blinking(&self) -> bool {
        self.blink.iter().any(Option::is_some) || !self.forks.is_empty()
    }

    /// The forks that blink (ATTN-13).
    pub fn forks(&self) -> impl Iterator<Item = usize> + '_ {
        self.forks.iter().map(|(fork, ..)| *fork)
    }

    /// Since when the fork `fork` blinks (ATTN-13).
    pub fn fork_since(&self, fork: usize) -> Option<Instant> {
        self.forks
            .iter()
            .find(|(f, ..)| *f == fork)
            .map(|(.., t)| *t)
    }

    /// Since when the first fork of slot `parent` that blinks blinks (ATTN-13).
    pub fn forks_since(&self, parent: usize) -> Option<Instant> {
        let of = self.forks.iter().filter(|(_, p, _)| *p == parent);
        of.map(|(.., t)| *t).min()
    }

    /// Start the blink of the fork `fork` through the slot `parent`; a blink that runs keeps its
    /// start, and a parent past the slots gets none: a fork gets no slot of its own.
    fn start_fork(&mut self, fork: usize, parent: usize, at: Instant) -> Option<Out> {
        let new = parent < self.blink.len() && self.fork_since(fork).is_none();
        new.then(|| self.forks.push((fork, parent, at)))?;
        Some(Out::LookAgain)
    }

    /// The slots that blink.
    pub fn blinks(&self) -> impl Iterator<Item = usize> + '_ {
        self.blink
            .iter()
            .enumerate()
            .filter_map(|(n, b)| b.map(|_| n))
    }
}

/// A message of the attention.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The turn or the command of slot `slot` ended; `seen`: the screen shows the slot, which the
    /// user sees while the terminal has the focus (ATTN-1, ATTN-2, ATTN-11).
    Ended {
        slot: usize,
        seen: bool,
        at: Instant,
    },
    /// Ring the terminal bell for a call that the music does not chime (LOFI-13).
    Ring,
    /// A message of the board came to slot `slot`; `shown`: the screen shows the slot. Unless the
    /// user sees it, with the focus, it blinks from `at`, with no call (BOARD-2, ATTN-11).
    Blink {
        slot: usize,
        shown: bool,
        at: Instant,
    },
    /// The screen shows these slots now: with the focus, their blinks end (ATTN-4, ATTN-11).
    Seen(Vec<usize>),
    /// The screen shows the forks `seen` now, and the forks `open` are open: with the focus, the
    /// blinks of the forks on the screen end; the blink of each fork that closed ends (ATTN-13).
    Forks { seen: Vec<usize>, open: Vec<usize> },
    /// The turn of the fork `fork` of the agent session of slot `parent` ended, or a question of it
    /// waits; `seen`: the screen shows the fork. Unless the user sees it, with the focus, it blinks
    /// from `at`, through that slot (ATTN-13, ACT-11).
    Fork {
        fork: usize,
        parent: usize,
        seen: bool,
        at: Instant,
    },
    /// The terminal got or lost the focus (ATTN-11).
    Focus(bool),
    /// The sound button (ATTN-8).
    ToggleSound,
}

/// A command of the attention that gets no answer: the writer of the frames, or the player of
/// the sound, owns its work (COMMAND-9, ADR 0042).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeCmd {
    /// Ring the bell of the terminal (ATTN-1, ATTN-12).
    Ring,
}

/// What the attention tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Give the safe command to the runtime (COMP-6, COMMAND-9).
    Safe(SafeCmd),
    /// Call the user: a chime in the music, else the bell (LOFI-13).
    Call,
    /// Save the setting `sound` in the config file (ATTN-8).
    Save { config: PathBuf, on: bool },
    /// A blink started, or the focus came back: the parent gives what the screen shows at its
    /// next look (ATTN-4, ATTN-11).
    LookAgain,
}

impl Attention {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Ended { seen, .. } if seen && self.focused => {}
            Msg::Ended { slot, at, .. } => {
                let started = self.start(slot, at);
                let call = self.sound.then_some(Out::Call);
                return call.into_iter().chain(started).collect();
            }
            Msg::Ring => {
                self.bells += 1;
                return vec![Out::Safe(SafeCmd::Ring)];
            }
            Msg::Blink { shown, .. } if shown && self.focused => {}
            Msg::Blink { slot, at, .. } => return self.start(slot, at).into_iter().collect(),
            Msg::Seen(slots) => {
                self.shown = slots;
                self.look_slots();
            }
            Msg::Fork { seen, .. } if seen && self.focused => {}
            Msg::Fork {
                fork, parent, at, ..
            } => return self.start_fork(fork, parent, at).into_iter().collect(),
            Msg::Forks { seen, open } => {
                self.shown_forks = Some((seen, open));
                self.look_forks();
            }
            // What the screen showed at the last look can be old: the next look decides.
            Msg::Focus(focused) => {
                self.focused = focused;
                return focused.then_some(Out::LookAgain).into_iter().collect();
            }
            Msg::ToggleSound => {
                self.sound = !self.sound;
                let config = self.config.clone();
                return vec![Out::Save {
                    config,
                    on: self.sound,
                }];
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
#[path = "attention_tests.rs"]
mod tests;
