//! The model of the music: the setting, the question at the first start, the focus, and what the
//! model knows of the output, data only (MODEL-2). Only `update` changes it (MODEL-3).
use super::{Cmd, Msg, Out, Output, Shown, State};
use std::path::PathBuf;

/// The music setting, the question at the first start, the focus, and the output as the runtime
/// told it last.
#[derive(Clone, Debug)]
pub struct Music {
    /// The user wants the music (LOFI-8, LOFI-11).
    on: bool,
    /// The config has the setting `music`: zendo asked once (LOFI-12).
    asked: bool,
    /// The question waits for the output to open: without one, zendo does not ask (LOFI-12).
    ask_pending: bool,
    /// The question of the first start is open (LOFI-12).
    asking: bool,
    /// The terminal has the focus (LOFI-15).
    focused: bool,
    /// The config file that the button and the question write; empty: none (LOFI-8).
    config: PathBuf,
    /// The output plays, as the runtime told last.
    open: bool,
    /// The chimes that the model asked for.
    chimes: u32,
}

impl Music {
    /// The music of the setting `music` of the config, on without it (LOFI-11), which saves its
    /// setting in `config`. Not started: no output.
    pub fn new(setting: Option<bool>, config: PathBuf) -> Self {
        Music {
            on: setting.unwrap_or(true),
            asked: setting.is_some(),
            ask_pending: false,
            asking: false,
            focused: true,
            config,
            open: false,
            chimes: 0,
        }
    }

    /// The music after the message: what it tells, and then what the player has to do.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let mut asks = Vec::new();
        let mut out = self.said(msg, &mut asks);
        out.extend(asks.into_iter().map(Out::Ask));
        out
    }

    fn said(&mut self, msg: Msg, asks: &mut Vec<Cmd>) -> Vec<Out> {
        match msg {
            // Without the setting in the config, the question waits for the output (LOFI-12).
            Msg::Start(output) => {
                self.start(output, asks);
                self.ask_pending = !self.asked;
            }
            Msg::Output(open) => self.open = open,
            // Without an audio output, say so (LOFI-3).
            Msg::Toggle if self.state() == State::Unavailable => {
                return vec![Out::Flash("music: no audio output".into())];
            }
            Msg::Toggle => {
                self.set(!self.on, asks);
                return vec![self.save(if self.on { "music on" } else { "music off" }, false)];
            }
            Msg::Call if self.chime(asks) => {}
            Msg::Call => return vec![Out::Ring],
            Msg::Focus(focused) => {
                self.focused = focused;
                self.sync(asks);
            }
            Msg::Answer(keep) => return self.answer(keep, asks),
        }
        // The question of the first start opens once the output plays (LOFI-12).
        if self.ask_pending && self.state() != State::Unavailable {
            (self.ask_pending, self.asking) = (false, true);
            return vec![Out::QuestionOpened];
        }
        Vec::new()
    }

    /// The answer to the question of the first start: it closes, and the setting goes into the
    /// config (LOFI-12).
    fn answer(&mut self, keep: bool, asks: &mut Vec<Cmd>) -> Vec<Out> {
        let closed = self.asking.then_some(Out::QuestionClosed);
        (self.asking, self.ask_pending, self.asked) = (false, false, true);
        self.set(keep, asks);
        let word = if keep {
            "music on at each start"
        } else {
            "music off"
        };
        closed.into_iter().chain([self.save(word, !keep)]).collect()
    }

    /// Ask for `output`; the music plays if the user wants it. The output of the system opens
    /// later: the runtime tells when it plays. The output of a test plays at once.
    fn start(&mut self, output: Output, asks: &mut Vec<Cmd>) {
        self.open = output == Output::Test;
        asks.push(Cmd::Start(output));
        self.sync(asks);
    }

    /// Turn the music on or off (LOFI-8).
    fn set(&mut self, on: bool, asks: &mut Vec<Cmd>) {
        self.on = on;
        self.sync(asks);
    }

    /// A chime in the music, if the music sounds; false otherwise, so the system sound rings
    /// (LOFI-13).
    fn chime(&mut self, asks: &mut Vec<Cmd>) -> bool {
        let sounds = self.sounds();
        if sounds {
            self.chimes += 1;
            asks.push(Cmd::Chime);
        }
        sounds
    }

    fn sync(&self, asks: &mut Vec<Cmd>) {
        asks.push(Cmd::Play(self.on && self.focused));
    }

    fn save(&self, word: &str, how: bool) -> Out {
        Out::Save {
            config: self.config.clone(),
            on: self.on,
            word: word.to_string(),
            how,
        }
    }

    /// What the screen draws of the music (VIEW-1, LOFI-10).
    pub fn view(&self) -> Shown {
        Shown {
            lit: self.state() == State::Plays,
        }
    }

    /// What the user sees of the music, for the tests.
    pub fn state(&self) -> State {
        match (self.open, self.on) {
            (false, _) => State::Unavailable,
            (true, true) => State::Plays,
            (true, false) => State::Stopped,
        }
    }

    /// The music sounds now: on, with an open output, and with the focus (LOFI-15). For the tests.
    pub fn sounds(&self) -> bool {
        self.open && self.on && self.focused
    }

    /// The chimes asked for so far, for the tests.
    pub fn chimes(&self) -> u32 {
        self.chimes
    }

    /// The config file that the button and the question write, for the tests.
    pub fn config(&self) -> &PathBuf {
        &self.config
    }
}
