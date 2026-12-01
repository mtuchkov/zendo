//! The tips (docs/zendo/tips.md): the tip menu at start, after the music question at the first
//! start, and a tip in the status bar.
use super::*;
use std::path::PathBuf;

/// The tips of zendo (TIPS-2).
pub const TIPS: &[&str] = &["If a key does not work for you, double-click it to change it."];

/// The tip menu and the tip of the status bar.
#[derive(smart_default::SmartDefault)]
pub struct Tips {
    /// The tip menu waits for the music question (TIPS-1).
    pending: bool,
    /// The tip menu is open.
    pub open: bool,
    /// `Do not show tips at start` is on (TIPS-4).
    pub off: bool,
    /// The tip of the status bar, chosen at random at the start (TIPS-8).
    pub tip: usize,
    /// The config file that the option writes (TIPS-7).
    /// `App::new` names it (`Config::user_config`).
    pub config: PathBuf,
}

/// A number below `n`, from the time of the message.
fn pick(n: usize, at: At) -> usize {
    at.local.timestamp_subsec_nanos() as usize % n.max(1)
}

impl Tips {
    /// Choose the tip of the status bar from the time of the start (TIPS-8).
    pub(crate) fn pick(&mut self, at: At) {
        self.tip = pick(TIPS.len(), at);
    }

    /// The tip of the status bar.
    pub fn status(&self) -> &'static str {
        TIPS[self.tip % TIPS.len()]
    }
}

impl App {
    /// The start: the tip menu comes unless the config has `tips = false` (TIPS-1, TIPS-7).
    pub fn start_tips(&mut self) {
        self.out.push(Cmd::LoadTips { config: self.tips.config.clone() });
    }

    /// The config file says whether the user wants the tips.
    pub(crate) fn tips_loaded(&mut self, wanted: bool) {
        self.tips.pending = wanted;
        self.tips_tick();
    }

    /// Each tick: the tip menu opens once the music question has its answer, or has none to wait
    /// for (TIPS-1).
    pub(crate) fn tips_tick(&mut self) {
        let waits = self.music.asking || (self.music.ask_pending && self.music.state() != crate::music::State::Unavailable);
        if self.tips.pending && !waits {
            self.tips.pending = false;
            self.tips.open = true;
        }
    }

    /// A key while the tip menu is open: `enter` closes it, `space` turns the option on or off,
    /// other keys do nothing (TIPS-3, TIPS-5).
    pub(super) fn key_tips(&mut self, k: KeyEvent) {
        use crate::keys::QuestionAct;
        match self.keys.get::<QuestionAct>(&k) {
            Some(QuestionAct::Ok) => self.close_tips(),
            Some(QuestionAct::Toggle) => self.tips.off = !self.tips.off,
            _ => {}
        }
    }

    /// A click while the tip menu is open: on the option or on `[OK]`; other clicks do nothing.
    pub(super) fn click_tips(&mut self, p: &Pointed) {
        match p.find(|t| if let Target::Tip(ok) = t { Some(*ok) } else { None }) {
            Some(false) => self.tips.off = !self.tips.off,
            Some(true) => self.close_tips(),
            None => {}
        }
    }

    /// `[OK]`: the menu closes; with the option on, the config gets `tips = false` (TIPS-4).
    fn close_tips(&mut self) {
        self.tips.open = false;
        if !self.tips.off {
            return;
        }
        self.out.push(Cmd::SetConfig { config: self.tips.config.clone(), setting: Setting::TipsOff });
    }
}
