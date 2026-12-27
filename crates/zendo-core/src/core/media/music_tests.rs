//! The music component alone: a model and a message, and its model and its out-messages (COMP-4).
use super::{Cmd, Msg, Music, Out, Output, Shown, State};
use std::path::PathBuf;

/// The config file of the tests.
fn config() -> PathBuf {
    "/c.toml".into()
}

/// The music of a config with the setting `music`, or without it.
fn music(setting: Option<bool>) -> Music {
    Music::new(setting, config())
}

/// What the music tells, without what it asks of the player.
fn told(outs: Vec<Out>) -> Vec<Out> {
    outs.into_iter()
        .filter(|o| !matches!(o, Out::Ask(_)))
        .collect()
}

/// What the music asks of the player.
fn asked(outs: Vec<Out>) -> Vec<Cmd> {
    let ask = |o: Out| {
        if let Out::Ask(cmd) = o {
            Some(cmd)
        } else {
            None
        }
    };
    outs.into_iter().filter_map(ask).collect()
}

// LOFI-11: without the setting the music is on and zendo asks at the first start; `music = false`
// keeps it off and asks nothing.
#[test]
fn the_config_sets_the_music() {
    let mut fresh = music(None);
    assert_eq!(
        told(fresh.update(Msg::Start(Output::Test))),
        [Out::QuestionOpened]
    );
    assert_eq!(fresh.state(), State::Plays);
    let mut off = music(Some(false));
    assert_eq!(told(off.update(Msg::Start(Output::Test))), []);
    assert_eq!(off.state(), State::Stopped);
}

// COMP-1, COMP-3, COMP-4, LOFI-12: the question of the first start opens once the output plays,
// and the answer closes it, turns the music off, and saves the setting in the config file of the
// music.
#[test]
fn the_music_runs_alone() {
    let mut m = music(None);
    assert_eq!(
        told(m.update(Msg::Start(Output::System))),
        [],
        "the question waits for the output"
    );
    assert_eq!(
        told(m.update(Msg::Output(true))),
        [Out::QuestionOpened],
        "the output plays: the question opens"
    );
    let out = told(m.update(Msg::Answer(false)));
    assert_eq!(
        out,
        [
            Out::QuestionClosed,
            Out::Save {
                config: config(),
                on: false,
                word: "music off".into(),
                how: true
            }
        ],
        "the parent names the key that plays it (KEYMAP-11)"
    );
    assert_eq!(m.state(), State::Stopped);
    assert_eq!(
        told(m.update(Msg::Start(Output::Test))),
        [],
        "the next start does not ask"
    );
}

// LOFI-3: without an output the music is not available, does not sound, and asks nothing.
#[test]
fn no_output_means_not_available() {
    let mut m = music(None);
    assert_eq!(told(m.update(Msg::Start(Output::Missing))), []);
    assert_eq!(m.state(), State::Unavailable);
    assert!(!m.sounds());
}

// LOFI-8, LOFI-15: the music sounds while it is on and the terminal has the focus.
#[test]
fn the_music_follows_the_setting_and_the_focus() {
    let mut m = music(Some(true));
    m.update(Msg::Start(Output::Test));
    assert_eq!((m.state(), m.sounds()), (State::Plays, true));
    assert_eq!(asked(m.update(Msg::Focus(false))), [Cmd::Play(false)]);
    assert_eq!((m.state(), m.sounds()), (State::Plays, false));
    assert_eq!(asked(m.update(Msg::Focus(true))), [Cmd::Play(true)]);
    m.update(Msg::Toggle);
    assert_eq!((m.state(), m.sounds()), (State::Stopped, false));
}

// COMP-4, LOFI-13, LOFI-15: a call is a chime while the music sounds, else the bell.
#[test]
fn a_call_is_a_chime_or_the_bell() {
    let mut m = music(Some(true));
    m.update(Msg::Start(Output::Test));
    assert_eq!(m.update(Msg::Call), [Out::Ask(Cmd::Chime)]);
    m.update(Msg::Focus(false));
    assert_eq!(
        m.update(Msg::Call),
        [Out::Ring],
        "no chime without the focus"
    );
    m.update(Msg::Focus(true));
    m.update(Msg::Toggle);
    assert_eq!(
        m.update(Msg::Call),
        [Out::Ring],
        "no chime while the music is off"
    );
    assert_eq!(m.chimes(), 1);
}

// LOFI-3, LOFI-8: without an output the button says so; with one it saves the new setting.
#[test]
fn the_button_needs_an_output() {
    let mut m = music(Some(true));
    assert_eq!(
        told(m.update(Msg::Toggle)),
        [Out::Flash("music: no audio output".into())]
    );
    m.update(Msg::Start(Output::Test));
    assert_eq!(
        told(m.update(Msg::Toggle)),
        [Out::Save {
            config: config(),
            on: false,
            word: "music off".into(),
            how: false
        }]
    );
}

// LOFI-3: an output that dies makes the music not available; the button says so.
#[test]
fn a_dead_output_is_not_available() {
    let mut m = music(Some(true));
    m.update(Msg::Start(Output::Test));
    m.update(Msg::Output(false));
    assert_eq!(m.state(), State::Unavailable);
    assert_eq!(m.update(Msg::Call), [Out::Ring]);
}

// COMP-5, COMP-6, LOFI-4: the music asks the player with its own command, which the sound group
// wraps in `sound::Cmd::Music` and the root in `Cmd::Sound`; the output that the start opens is a
// type of the music too.
#[test]
fn the_music_asks_the_player_with_its_own_command() {
    let mut m = music(Some(true));
    assert_eq!(
        asked(m.update(Msg::Start(Output::Test))),
        [Cmd::Start(Output::Test), Cmd::Play(true)]
    );
    assert_eq!(
        m.update(Msg::Call),
        [Out::Ask(Cmd::Chime)],
        "the music sounds: the call is a chime (LOFI-13)"
    );
}

// VIEW-1, LOFI-10: the view gives what the screen draws: the button is lit while the music plays,
// not while it is stopped or not available.
#[test]
fn the_button_is_lit_while_the_music_plays() {
    let mut m = music(Some(true));
    assert_eq!(m.view(), Shown { lit: false }, "no output yet");
    m.update(Msg::Start(Output::Test));
    assert_eq!(m.view(), Shown { lit: true });
    m.update(Msg::Focus(false));
    assert_eq!(
        m.view(),
        Shown { lit: true },
        "the music is on: the button stays lit"
    );
    m.update(Msg::Toggle);
    assert_eq!(m.view(), Shown { lit: false });
}

// LOFI-12: an answer that comes while the question still waits for the output, as a test or a
// script can send it, settles the question: the output that opens later asks nothing.
#[test]
fn an_answer_before_the_output_settles_the_question() {
    let mut m = music(None);
    m.update(Msg::Start(Output::System));
    m.update(Msg::Answer(true));
    assert_eq!(
        told(m.update(Msg::Output(true))),
        [],
        "no question after the answer"
    );
    assert_eq!(m.state(), State::Plays);
}
