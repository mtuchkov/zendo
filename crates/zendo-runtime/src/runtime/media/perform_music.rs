//! The command of the music (docs/zendo/lofi.md): the runtime performs what the model of the music
//! asks with the speaker of `runtime::media::music`, which has the audio thread (ADR 0028, CORE-1).
use super::music::Speaker;
use crate::core::media::music::{Cmd, Output};

/// Do what the music asks of the player. The output of the system opens on its own thread and
/// does not keep the screen waiting (LOFI-4); the output of a test plays at once, and a missing
/// one never opens (LOFI-3).
pub(in crate::runtime) fn music(speaker: &mut Speaker, ask: Cmd) {
    match ask {
        Cmd::Start(output) => {
            speaker.restart();
            match output {
                Output::System => speaker.open(),
                Output::Test => speaker.control().report(true),
                Output::Missing => speaker.control().report(false),
            }
        }
        Cmd::Play(on) => speaker.play(on),
        Cmd::Chime => speaker.chime(),
    }
}

#[cfg(test)]
#[path = "perform_music_tests.rs"]
mod tests;
