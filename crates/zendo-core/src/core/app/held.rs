//! Input that waits for an answer of the runtime. The paste key asks the runtime for the
//! clipboard, and a paste into the chat asks whether the text names dropped files; the keys
//! that come before the answer must act after the paste, as when the read was in the step of
//! the key. The model keeps them and plays them when the answer came (TEXT-18).
use super::{App, Commands};
use crate::core::app::step;
use std::mem;

#[path = "held_model.rs"]
mod model;
pub use model::{Ask, Held, Told};

/// The input that waited plays in its order, each event with its own time. An event of the
/// input can ask for one more answer: the rest waits again.
pub(in crate::core) fn play_held(app: &mut App, cmds: &mut Commands) {
    let now = app.now;
    let Told::Input(input) = app.held.update(Ask::Take) else {
        return;
    };
    let mut input = input.into_iter();
    while !app.held.waits() {
        let Some((msg, at)) = input.next() else { break };
        // The commands of the step so far go first, in their order, as the runtime needs them.
        let before = mem::take(cmds);
        cmds.root = step::update_into(app, before, msg, at);
    }
    app.held.update(Ask::Rest {
        rest: input.collect(),
        now: now.instant,
    });
    app.now = now;
}
