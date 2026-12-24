//! Lofi music that zendo makes itself (docs/zendo/lofi.md, ADR 0006): the synth, the audio output
//! and the speaker that controls them, which only the runtime calls. The synth runs in the audio
//! thread; the model of the music is in the core (`core::media::music`), and the runtime performs
//! its commands with the speaker (LOFI-4, ADR 0028).
mod output;
pub mod synth;
mod tell;

pub use tell::Tell;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

/// The audio output that the music would use, or why there is none (LOFI-3, LOFI-14).
pub fn probe() -> Result<String, String> {
    output::probe()
}

/// The output opens on its own thread, so the screen does not wait for it (LOFI-4).
const OPENING: u8 = 0;
/// The output plays the samples of the synth.
const OPEN: u8 = 1;
/// The output did not open, or it died, as a sound server that restarts (LOFI-3).
const FAILED: u8 = 2;

/// The commands from zendo to the audio thread, and the state of the output back: lock-free, so
/// no side waits (LOFI-4). Each change of the output is told at once (ASYNC-1).
pub struct Control {
    playing: AtomicBool,
    chimes: AtomicU32,
    status: AtomicU8,
    /// The one that hears the output, and the number of the start of this control.
    tell: Option<(Arc<tell::Teller>, u64)>,
}

impl Default for Control {
    fn default() -> Self {
        Control {
            playing: AtomicBool::new(false),
            chimes: AtomicU32::new(0),
            status: AtomicU8::new(OPENING),
            tell: None,
        }
    }
}

impl Control {
    /// The output plays.
    pub fn open(&self) -> bool {
        self.status.load(Ordering::Relaxed) == OPEN
    }

    /// The output died or did not open.
    pub fn failed(&self) -> bool {
        self.status.load(Ordering::Relaxed) == FAILED
    }

    /// The output thread reports that the output plays, or that it has none. Only an opening
    /// output can become open: a failure that came first stays.
    pub(crate) fn report(&self, open: bool) {
        if open {
            let _ =
                self.status
                    .compare_exchange(OPENING, OPEN, Ordering::Relaxed, Ordering::Relaxed);
        } else {
            self.status.store(FAILED, Ordering::Relaxed);
        }
        if let Some((teller, start)) = &self.tell {
            teller.report(*start, || self.open());
        }
    }

    /// The music shall sound now.
    pub fn playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    /// The count of chimes asked for so far; the audio thread plays one for each new count.
    pub fn chimes(&self) -> u32 {
        self.chimes.load(Ordering::Relaxed)
    }
}

/// Apply the commands of `control` to `synth` before each block of samples.
pub(crate) fn follow(control: &Control, synth: &mut synth::Synth, chimes: &mut u32) {
    synth.set_playing(control.playing());
    let now = control.chimes();
    if now != *chimes {
        *chimes = now;
        synth.chime();
    }
}

/// The speaker of the music: the control of the audio thread of the last start. The runtime
/// performs the command of the music with it (ADR 0028); it names no type of the core.
#[derive(Default)]
pub struct Speaker {
    control: Arc<Control>,
    /// Hears each change of the output.
    tell: Option<Arc<tell::Teller>>,
}

impl Speaker {
    /// A speaker that tells `tell` when its output opens or dies (LOFI-3, ASYNC-1).
    pub fn telling(tell: Tell) -> Self {
        Speaker {
            control: Arc::default(),
            tell: Some(tell::Teller::new(tell)),
        }
    }

    /// A new start: a new control, which keeps whether the music shall sound. The control of the
    /// start before tells nothing more (S81-49).
    pub fn restart(&mut self) {
        let playing = self.control.playing();
        let tell = self
            .tell
            .as_ref()
            .map(|teller| (Arc::clone(teller), teller.restart()));
        self.control = Arc::new(Control {
            tell,
            ..Control::default()
        });
        self.control.playing.store(playing, Ordering::Relaxed);
    }

    /// Open the audio output of the system for the control of the last start. It opens on its own
    /// thread and does not keep the screen waiting (LOFI-4).
    pub fn open(&self) {
        output::start(self.control.clone());
    }

    /// The music shall sound, or be silent.
    pub fn play(&self, on: bool) {
        self.control.playing.store(on, Ordering::Relaxed);
    }

    /// One chime in the music (LOFI-13).
    pub fn chime(&self) {
        self.control.chimes.fetch_add(1, Ordering::Relaxed);
    }

    /// The commands of the speaker, for the audio thread.
    pub fn control(&self) -> &Control {
        &self.control
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
