//! The holder of a pillar of the root (D-R1-2): `core/app` reads the pillar through `Deref`, and
//! only its parent, `app::shown`, changes it, so the copy of what the pillar tells follows each
//! change. There is no `DerefMut` and no `Default`, and only `keep_pillar` builds one, for the
//! start (`new::model`): the field is private to this module.
use crate::core::shared::At;
use crate::core::{agent, docs, media, screen::look};
use std::ops::Deref;

/// A pillar of the root that only `app::shown` changes.
pub(in crate::core::app) struct Kept<T>(T);

impl<T> Deref for Kept<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// The pillar `value`, kept: only the start of the model builds one.
pub(in crate::core::app) fn keep_pillar<T>(value: T) -> Kept<T> {
    Kept(value)
}

// The update of each kept pillar, which only `app::shown` calls: its functions route it and keep
// the copy of what the pillar tells.
impl Kept<docs::Docs> {
    pub(super) fn update(&mut self, msg: docs::Msg, at: At) -> Vec<docs::Out> {
        self.0.update(msg, at)
    }
}

impl Kept<agent::Agent> {
    pub(super) fn update(&mut self, msg: agent::Msg, at: At) -> Vec<agent::Out> {
        self.0.update(msg, at)
    }
}

impl Kept<media::Sound> {
    pub(super) fn update(&mut self, msg: media::Msg) -> Vec<media::Out> {
        self.0.update(msg)
    }
}

impl Kept<look::Look> {
    pub(super) fn update(&mut self, msg: look::Msg) -> Vec<look::Out> {
        self.0.update(msg)
    }
}

#[cfg(test)]
#[path = "shown_kept_tests.rs"]
pub(in crate::core) mod tests;
