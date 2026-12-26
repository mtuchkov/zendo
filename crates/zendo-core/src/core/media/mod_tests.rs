//! The sound group alone: a model and a message, and its model, its commands and its
//! out-messages (COMP-4), with no other component.
use super::{Cmd, Msg, Out, SafeCmd, Shown, Sound};
use crate::core::media::{attention, music};
use crate::core::shared::shown::SoundShown;
use std::path::PathBuf;
use zendo_test_support::testing;

/// The config file of the tests.
fn config() -> PathBuf {
    "/c.toml".into()
}

/// The group of a config with no setting: the sound and the music are on, for three slots.
fn sound() -> Sound {
    Sound::new(None, None, config(), 3)
}

/// The group whose music sounds: the output of a test plays at once (LOFI-13).
fn playing() -> Sound {
    let mut sound = Sound::new(None, Some(true), config(), 3);
    sound.update(Msg::Music(music::Msg::Start(music::Output::Test)));
    sound
}

/// The end of the turn of slot `slot`, which the user does not see.
fn ended(slot: usize) -> Msg {
    Msg::ended(slot, false, testing::now())
}

/// The commands that the group gives the player of the runtime.
fn asked(outs: &[Out]) -> Vec<Cmd> {
    let ask = |o: &Out| {
        if let Out::Ask(cmd) = o {
            Some(*cmd)
        } else {
            None
        }
    };
    outs.iter().filter_map(ask).collect()
}

// COMP-8, ATTN-1, LOFI-13: the call of the attention goes to the music inside the group; while the
// music sounds, it is a chime, and no bell rings.
#[test]
fn the_group_gives_the_call_of_the_attention_to_the_music() {
    let mut sound = playing();
    let outs = sound.update(ended(1));
    assert_eq!(
        asked(&outs),
        [Cmd::Music(music::Cmd::Chime)],
        "the call is a chime: {outs:?}"
    );
    assert!(
        !outs.iter().any(|o| matches!(o, Out::Safe(_))),
        "no bell: {outs:?}"
    );
    assert_eq!(
        (sound.music().chimes(), sound.attention().bells()),
        (1, 0),
        "one chime, no bell"
    );
    assert!(
        sound.attention().view().since(1).is_some(),
        "the slot blinks"
    );
}

// COMP-8, LOFI-13, ATTN-12: a call that the music cannot chime goes back to the attention inside
// the group, which rings the bell: the root gets only the safe command of the bell.
#[test]
fn the_group_gives_the_bell_of_the_music_back_to_the_attention() {
    let mut sound = sound();
    let outs = sound.update(Msg::Music(music::Msg::Call));
    assert_eq!(
        outs,
        [Out::Safe(SafeCmd::Attention(attention::SafeCmd::Ring))],
        "the music does not sound: the bell"
    );
    assert_eq!(
        (sound.music().chimes(), sound.attention().bells()),
        (0, 1),
        "one bell, no chime"
    );
}

// COMP-8, ATTN-1, LOFI-13: an end that the user does not see, while the music does not sound,
// goes from the attention to the music and back: one bell, and the call never leaves the group.
#[test]
fn an_end_with_no_music_rings_the_bell_once() {
    let mut sound = sound();
    let outs = sound.update(ended(2));
    assert_eq!(
        outs,
        [
            Out::Safe(SafeCmd::Attention(attention::SafeCmd::Ring)),
            Out::LookAgain
        ],
        "one bell, and the blink that started"
    );
    assert_eq!(sound.attention().bells(), 1);
}

// ATTN-8, LOFI-8, CMD-19: the sound button and the music button each give their setting to the
// parent, which writes the config.
#[test]
fn the_buttons_give_their_settings_to_the_parent() {
    let mut sound = playing();
    let outs = sound.update(Msg::toggle_sound());
    assert_eq!(
        outs,
        [Out::SaveSound {
            config: config(),
            on: false
        }]
    );
    let outs = sound.update(Msg::toggle_music());
    let saved = Out::SaveMusic {
        config: config(),
        on: false,
        word: "music off".into(),
        how: false,
    };
    assert_eq!(outs.first(), Some(&saved), "the music saves: {outs:?}");
    assert_eq!(
        asked(&outs),
        [Cmd::Music(music::Cmd::Play(false))],
        "the music stops"
    );
}

// LOFI-12, LOFI-3, OVERLAY-1, OVERLAY-3: the question of the first start opens and closes through
// the parent, and the music says that it has no output.
#[test]
fn the_question_and_the_flash_of_the_music_go_to_the_parent() {
    let mut sound = sound();
    let outs = sound.update(Msg::toggle_music());
    assert_eq!(outs, [Out::Flash("music: no audio output".into())]);
    let outs = sound.update(Msg::Music(music::Msg::Start(music::Output::Test)));
    assert!(
        outs.contains(&Out::QuestionOpened),
        "the question opens: {outs:?}"
    );
    let outs = sound.update(Msg::answer(true));
    assert_eq!(
        outs.first(),
        Some(&Out::QuestionClosed),
        "it closes: {outs:?}"
    );
}

// ATTN-11, LOFI-15: the focus of the terminal goes to both children: the attention marks it, and
// the music pauses without it.
#[test]
fn the_focus_goes_to_the_attention_and_the_music() {
    let mut sound = playing();
    let outs: Vec<Out> = Msg::focus(false)
        .into_iter()
        .flat_map(|msg| sound.update(msg))
        .collect();
    assert!(!sound.focused(), "the attention has no focus");
    assert!(!sound.music().sounds(), "the music pauses");
    assert_eq!(asked(&outs), [Cmd::Music(music::Cmd::Play(false))]);
}

// VIEW-1, LOFI-10, ATTN-8: the view of the group lights the music button while the music plays,
// and the sound button while the sound is on.
#[test]
fn the_view_lights_the_buttons() {
    let mut sound = playing();
    assert_eq!(
        sound.view(),
        Shown {
            music: true,
            sound: true
        }
    );
    sound.update(Msg::toggle_sound());
    sound.update(Msg::toggle_music());
    assert_eq!(
        sound.view(),
        Shown {
            music: false,
            sound: false
        }
    );
}

// ATTN-2, ATTN-4, ATTN-13: the queries of the group give what the attention knows of the blinks.
#[test]
fn the_group_tells_the_blinks_of_its_attention() {
    let mut sound = Sound::new(Some(false), None, config(), 3);
    let at = testing::now();
    sound.update(Msg::ended(1, false, at));
    sound.update(Msg::fork(9, 2, false, at));
    assert_eq!((sound.blinks(), sound.forks()), (vec![1], vec![9]));
    assert_eq!(
        (sound.since(1), sound.fork_since(9), sound.forks_since(2)),
        (Some(at), Some(at), Some(at))
    );
    sound.update(Msg::seen(vec![1]));
    sound.update(Msg::forks(vec![9], vec![9]));
    assert!(!sound.blinking(), "no blink is left");
}

// D-R1-2: the group tells the focus of the terminal once after an update that changed it, and
// nothing after an update that did not; a new group has the focus, as the copy of the root starts.
#[test]
fn the_group_tells_the_focus_once_per_change() {
    let mut s = sound();
    assert_eq!(s.shown(), SoundShown::default());
    let [attention, music] = Msg::focus(false);
    let lost = SoundShown { focused: false };
    assert!(s.update(attention).contains(&Out::Shown(lost)));
    assert!(!s.update(music).iter().any(|o| matches!(o, Out::Shown(_))));
    let [attention, _] = Msg::focus(true);
    assert!(
        s.update(attention)
            .contains(&Out::Shown(SoundShown::default()))
    );
}
