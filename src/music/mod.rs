//! Lofi music that zendo makes itself (docs/zendo/lofi.md, ADR 0006). The synth runs in the audio
//! thread; the rest of zendo sees only commands (start, stop, chime) and one state (LOFI-4).
pub mod synth;
mod output;
mod tell;

pub use tell::Tell;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

/// The audio output that the music would use, or why there is none (LOFI-3, LOFI-14).
pub fn probe() -> Result<String, String> {
    output::probe()
}

/// What the user sees of the music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Plays,
    Stopped,
    /// The machine has no audio output (LOFI-3).
    Unavailable,
}

/// Where the samples go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// The audio output of this system: CoreAudio on macOS, a player on Linux (LOFI-14).
    System,
    /// An output that takes the commands and plays nothing, for the tests.
    Test,
    /// No output, as over SSH, for the tests (LOFI-3).
    Missing,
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
        Control { playing: AtomicBool::new(false), chimes: AtomicU32::new(0), status: AtomicU8::new(OPENING), tell: None }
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
            let _ = self.status.compare_exchange(OPENING, OPEN, Ordering::Relaxed, Ordering::Relaxed);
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

/// What the model asks of the player of the runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Open the output.
    Start(Output),
    /// The music shall sound, or be silent.
    Play(bool),
    /// One chime in the music (LOFI-13).
    Chime,
}

/// The player of the runtime: it has the audio thread, and the model asks it with `Ask`
/// (ADR 0028).
#[derive(Default)]
pub struct Player {
    control: Arc<Control>,
    /// Hears each change of the output.
    tell: Option<Arc<tell::Teller>>,
}

impl Player {
    /// A player that tells `tell` when its output opens or dies (LOFI-3, ASYNC-1).
    pub fn telling(tell: Tell) -> Self {
        Player { control: Arc::default(), tell: Some(tell::Teller::new(tell)) }
    }

    pub fn ask(&mut self, ask: Ask) {
        match ask {
            // The system output opens on its own thread and does not keep the screen waiting
            // (LOFI-4).
            Ask::Start(output) => {
                let playing = self.control.playing();
                let tell = self.tell.as_ref().map(|teller| (Arc::clone(teller), teller.restart()));
                self.control = Arc::new(Control { tell, ..Control::default() });
                self.control.playing.store(playing, Ordering::Relaxed);
                match output {
                    Output::System => output::start(self.control.clone()),
                    Output::Test => self.control.report(true),
                    Output::Missing => self.control.report(false),
                }
            }
            Ask::Play(on) => self.control.playing.store(on, Ordering::Relaxed),
            Ask::Chime => drop(self.control.chimes.fetch_add(1, Ordering::Relaxed)),
        }
    }

    /// The commands of the player, for the audio thread.
    pub fn control(&self) -> &Control {
        &self.control
    }
}

/// The music setting, the question at the first start, the focus, and what the model knows of
/// the output: data only (MODEL-2).
#[derive(Clone, Debug)]
pub struct Music {
    /// The user wants the music (LOFI-8, LOFI-11).
    pub on: bool,
    /// The config has the setting `music`: zendo asked once (LOFI-12).
    pub asked: bool,
    /// The question waits for the output to open: without one, zendo does not ask (LOFI-12).
    pub ask_pending: bool,
    /// The question of the first start is open (LOFI-12).
    pub asking: bool,
    /// The terminal has the focus (LOFI-15).
    pub focused: bool,
    /// The config file that the button and the question write.
    pub config: PathBuf,
    /// The output plays, as the runtime told last.
    open: bool,
    /// The chimes that the model asked for.
    chimes: u32,
}

impl Default for Music {
    fn default() -> Self {
        // No config file: `App::new` names it (`Config::user_config`). Not started: no output.
        Music { on: true, asked: true, ask_pending: false, asking: false, focused: true, config: PathBuf::new(), open: false, chimes: 0 }
    }
}

impl Music {
    /// The setting of the config: on without it (LOFI-11).
    pub fn from_config(user: &crate::setup::config::UserConfig) -> Self {
        Music { on: user.music.unwrap_or(true), asked: user.music.is_some(), ..Default::default() }
    }

    /// Ask for `output`; the music plays if the user wants it. The output of the system opens
    /// later: the runtime tells when it plays. The output of a test plays at once. What the
    /// player has to do goes into `asks`, here and in the other changes.
    pub fn start(&mut self, output: Output, asks: &mut Vec<Ask>) {
        self.open = output == Output::Test;
        asks.push(Ask::Start(output));
        self.sync(asks);
    }

    /// The runtime told that the output plays, or that it died (LOFI-3).
    pub fn output(&mut self, open: bool) {
        self.open = open;
    }

    pub fn state(&self) -> State {
        match (self.open, self.on) {
            (false, _) => State::Unavailable,
            (true, true) => State::Plays,
            (true, false) => State::Stopped,
        }
    }

    /// The music sounds now: on, with an open output, and with the focus (LOFI-15).
    pub fn sounds(&self) -> bool {
        self.open && self.on && self.focused
    }

    /// Turn the music on or off (LOFI-8).
    pub fn set(&mut self, on: bool, asks: &mut Vec<Ask>) {
        self.on = on;
        self.sync(asks);
    }

    /// The terminal got or lost the focus (LOFI-15).
    pub fn focus(&mut self, focused: bool, asks: &mut Vec<Ask>) {
        self.focused = focused;
        self.sync(asks);
    }

    /// A chime in the music, if the music sounds; false otherwise, so the system sound rings
    /// (LOFI-13).
    pub fn chime(&mut self, asks: &mut Vec<Ask>) -> bool {
        let sounds = self.sounds();
        if sounds {
            self.chimes += 1;
            asks.push(Ask::Chime);
        }
        sounds
    }

    /// The chimes asked for so far, for the tests.
    pub fn chimes(&self) -> u32 {
        self.chimes
    }

    /// The output died, as the runtime reports it; the tests call it too (LOFI-3).
    pub fn lose_output(&mut self) {
        self.open = false;
    }

    fn sync(&self, asks: &mut Vec<Ask>) {
        asks.push(Ask::Play(self.on && self.focused));
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
