//! The music component alone: a model and a message, and its model and its out-messages (COMP-4).
use super::{Cmd, Msg, Music, Out, Output};

/// What the music tells, without what it asks of the player.
fn told(outs: Vec<Out>) -> Vec<Out> {
    outs.into_iter()
        .filter(|o| !matches!(o, Out::Ask(_)))
        .collect()
}

// COMP-1, COMP-4, LOFI-12: the question of the first start opens once the output plays, and the
// answer turns the music off and saves the setting.
#[test]
fn the_music_runs_alone() {
    let mut music = Music::default();
    music.asked = false;
    assert_eq!(told(music.update(Msg::Start(Output::System))), []);
    assert!(
        !music.asking && music.ask_pending,
        "the question waits for the output"
    );
    music.update(Msg::Output(true));
    assert!(music.asking, "the output plays: the question opens");
    let out = told(music.update(Msg::Answer(false)));
    assert_eq!(
        out,
        [Out::Save {
            on: false,
            word: "music off".into(),
            how: true
        }],
        "the parent names the key that plays it (KEYMAP-11)"
    );
    assert!(!music.asking && music.asked && !music.on);
}

// COMP-4, LOFI-13, LOFI-15: a call is a chime while the music sounds, else the bell.
#[test]
fn a_call_is_a_chime_or_the_bell() {
    let mut music = Music::default();
    music.update(Msg::Start(Output::Test));
    music.update(Msg::Focus(true));
    let sounds = music.sounds();
    assert_eq!(
        told(music.update(Msg::Call)),
        if sounds { vec![] } else { vec![Out::Ring] }
    );
    music.update(Msg::Focus(false));
    assert_eq!(
        told(music.update(Msg::Call)),
        [Out::Ring],
        "no chime without the focus"
    );
}

// LOFI-3, LOFI-8: without an output the button says so; with one it saves the new setting.
#[test]
fn the_button_needs_an_output() {
    let mut music = Music::default();
    assert_eq!(
        told(music.update(Msg::Toggle)),
        [Out::Flash("music: no audio output".into())]
    );
    music.update(Msg::Start(Output::Test));
    let on = music.on;
    assert_eq!(
        told(music.update(Msg::Toggle)),
        [Out::Save {
            on: !on,
            word: (if on { "music off" } else { "music on" }).into(),
            how: false
        }]
    );
}

// COMP-5, COMP-6, LOFI-4: the music asks the player with its own command, which the root wraps
// in its `Cmd::Music`; the output that the start opens is a type of the music too.
#[test]
fn the_music_asks_the_player_with_its_own_command() {
    let mut music = Music::default();
    let asks: Vec<Cmd> = music
        .update(Msg::Start(Output::Test))
        .into_iter()
        .filter_map(|o| {
            if let Out::Ask(cmd) = o {
                Some(cmd)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(asks, [Cmd::Start(Output::Test), Cmd::Play(true)]);
    assert_eq!(
        music.update(Msg::Call),
        [Out::Ask(Cmd::Chime)],
        "the music sounds: the call is a chime (LOFI-13)"
    );
}
