//! The command of the music, performed with the speaker (LOFI-3, LOFI-4, LOFI-13).
use super::music;
use crate::core::media::music::{Cmd, Output};
use crate::runtime::media::music::{Speaker, follow, synth::Synth};
use std::sync::{Arc, Mutex};

// LOFI-4, LOFI-13: the runtime gives what the model asked to the speaker, and the audio thread
// takes the commands of the control before each block: one chime for each one asked.
#[test]
fn the_synth_follows_the_commands_of_the_music() {
    let mut speaker = Speaker::default();
    [Cmd::Start(Output::Test), Cmd::Play(true), Cmd::Chime]
        .into_iter()
        .for_each(|ask| music(&mut speaker, ask));
    assert!(speaker.control().open(), "the output of a test plays");
    assert!(speaker.control().playing());
    let mut s = Synth::new(8000, 1);
    let mut seen = 0;
    follow(speaker.control(), &mut s, &mut seen);
    assert_eq!(seen, 1);
    follow(speaker.control(), &mut s, &mut seen);
    assert_eq!(seen, 1);
}

// LOFI-3, ASYNC-1 (8.5): the speaker tells by itself when its output opens or dies, once for each
// change: the loop asks for no news. A new start keeps whether the music sounds.
#[test]
fn the_speaker_tells_each_change_of_its_output() {
    let told = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&told);
    let mut speaker = Speaker::telling(Arc::new(move |open| heard.lock().unwrap().push(open)));
    music(&mut speaker, Cmd::Play(true));
    music(&mut speaker, Cmd::Start(Output::Test));
    assert!(
        speaker.control().playing(),
        "the new start keeps the music on"
    );
    speaker.control().report(false);
    speaker.control().report(false);
    music(&mut speaker, Cmd::Start(Output::Missing));
    assert!(speaker.control().failed());
    assert_eq!(
        *told.lock().unwrap(),
        [true, false],
        "open, then gone; an output that never opened tells nothing"
    );
}
