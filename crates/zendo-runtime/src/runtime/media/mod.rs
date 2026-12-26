//! The handler of the Media pillar in the runtime (docs/zendo/internals/pillars.md): the player
//! of the music and the command of the music.
pub mod music;
pub(super) mod perform_music;
pub(in crate::runtime) mod terminal_sound;
