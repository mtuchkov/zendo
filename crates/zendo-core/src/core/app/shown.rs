//! The copy of the facts that choose a receiver (D-R1-2): each pillar tells them after an update
//! that changed them (`Out::Shown`), and the root keeps them here. A function of the root reads the
//! copy only to pick the receiver of a key, a click or a paste, to keep its own focus, or to name
//! the pane of its own count; each other fact of a pillar stays with the pillar. Each update of
//! the four pillars goes through a function of this module, so the copy follows each change at
//! once, before the root reads it again.
use super::App;
use crate::core::shared::shown::{AgentShown, DocsShown, LookShown, SoundShown};
use crate::core::{agent, docs, media, screen::look};

#[path = "shown_kept.rs"]
pub(in crate::core::app) mod kept;
pub(in crate::core::app) use kept::Kept;

/// The pillar `value`, kept by this module: only the start of the model builds one.
pub(in crate::core::app) fn keep_pillar<T>(value: T) -> Kept<T> {
    Kept::of(value)
}

/// The facts that the pillars told last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::core::app) struct Shown {
    pub(in crate::core::app) docs: DocsShown,
    pub(in crate::core::app) agent: AgentShown,
    pub(in crate::core::app) sound: SoundShown,
    pub(in crate::core::app) look: LookShown,
}

/// A message of the docs group: the copy keeps what it tells of write mode and the float, and its
/// other outs come back to the caller.
pub(in crate::core::app) fn docs(app: &mut App, msg: docs::Msg) -> Vec<docs::Out> {
    let outs = app.docs.update(msg, app.now);
    let keep = |out| match out {
        docs::Out::Shown(shown) => {
            app.shown.docs = shown;
            None
        }
        out => Some(out),
    };
    outs.into_iter().filter_map(keep).collect()
}

/// A message of the agent group: the copy keeps what it tells of its panes, and its other outs
/// come back to the caller.
pub(in crate::core::app) fn agent(app: &mut App, msg: agent::Msg) -> Vec<agent::Out> {
    let outs = app.agent.update(msg, app.now);
    let keep = |out| match out {
        agent::Out::Shown(shown) => {
            app.shown.agent = shown;
            None
        }
        out => Some(out),
    };
    outs.into_iter().filter_map(keep).collect()
}

/// A message of the sound group: the copy keeps what it tells of the focus of the terminal, and its
/// other outs come back to the caller.
pub(in crate::core::app) fn sound(app: &mut App, msg: media::Msg) -> Vec<media::Out> {
    let outs = app.sound.update(msg);
    let keep = |out| match out {
        media::Out::Shown(shown) => {
            app.shown.sound = shown;
            None
        }
        out => Some(out),
    };
    outs.into_iter().filter_map(keep).collect()
}

/// A message of the look group: the copy keeps what it tells of the theme picker, and its other
/// outs come back to the caller.
pub(in crate::core::app) fn look(app: &mut App, msg: look::Msg) -> Vec<look::Out> {
    let outs = app.look.update(msg);
    let keep = |out| match out {
        look::Out::Shown(shown) => {
            app.shown.look = shown;
            None
        }
        out => Some(out),
    };
    outs.into_iter().filter_map(keep).collect()
}

#[cfg(test)]
#[path = "shown_tests.rs"]
pub(in crate::core) mod tests;
