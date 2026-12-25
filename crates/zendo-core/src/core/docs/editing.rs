//! The editing group of the documents (docs/zendo/internals/pillars.md, the groups of the
//! documents): the editor of the note pane and of the float with its read view (the writer), the
//! tabs of the agent sessions (TABS-3), the large documents whose text stays on disk (A6b draft),
//! and the delta with the visit that counts (WORK-1). Its parent, the docs group, gives it what the
//! navigation group knows as facts, the open document, and does what it asks of the storage group
//! and of the runtime, which it tells as out-messages (COMP-3, COMP-7).
use crate::core::shared::At;
use crate::core::shared::delta_base::DeltaView;
use std::collections::BTreeMap;
use std::path::Path;

pub(in crate::core::docs) mod editor;
pub(in crate::core::docs) mod large;
pub(in crate::core::docs) mod tabs;
pub(in crate::core::docs) mod work;

#[cfg(any(test, feature = "testing"))]
mod editor_doc_queries;
mod editor_fit_queries;
mod editor_map_queries;
mod editor_pass_queries;
mod editor_queries;
mod editor_view;
mod large_queries;
mod msg;
mod msgs;
pub(in crate::core::docs) mod plain;
mod plain_editor;
mod tabs_feed;
mod tabs_queries;
mod work_queries;
pub use editor::Geometry;
pub(in crate::core::docs) use msg::{Msg, Out};

/// The models of the editing group.
#[derive(Default)]
pub struct Editing {
    /// The note pane and the float: the draft in the editor and its reader (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    writer: editor::Writer,
    /// The tabs of the note pane of each agent session (TABS-3).
    tabs: BTreeMap<usize, tabs::Tabs>,
    /// The large documents whose text stays on disk (A6b draft).
    large: large::LargeDocs,
    /// The delta and the visit that counts.
    work: work::Work,
}

impl Editing {
    /// The editing group with the large documents that keep `margin` lines around a window: a test
    /// sees the reads of the windows of a small file (A6W-20).
    #[cfg(any(test, feature = "testing"))]
    pub(in crate::core) fn with_large_margin(margin: usize) -> Editing {
        Editing {
            large: large::LargeDocs::with_margin(margin),
            ..Editing::default()
        }
    }

    /// The note pane and the float: the unit tests of the pillar read the model.
    #[cfg(test)]
    pub(in crate::core::docs) fn writer(&self) -> &editor::Writer {
        &self.writer
    }

    /// The delta and the visit that counts: the unit tests read them.
    #[cfg(test)]
    pub(in crate::core::docs) fn work(&self) -> &work::Work {
        &self.work
    }

    /// The large documents (A6b draft): the unit tests read them.
    #[cfg(test)]
    pub(in crate::core::docs) fn large(&self) -> &large::LargeDocs {
        &self.large
    }

    /// The read view of the large document that shows, if any: the unit tests read it.
    #[cfg(test)]
    pub(in crate::core::docs) fn large_shown(&self) -> Option<&large::View> {
        self.large.shown()
    }

    /// What the screen shows of the delta pane: the view of the work.
    pub(in crate::core::docs) fn work_view(&self) -> DeltaView {
        self.work.view()
    }

    /// The message goes to its child, with the part of the time `at` of the message of the root
    /// that the child takes (MSG-3), and `open`, the document that the library has open; what the
    /// child tells goes to the docs group.
    pub(in crate::core::docs) fn update(
        &mut self,
        msg: Msg,
        open: Option<&Path>,
        at: At,
    ) -> Vec<Out> {
        match msg {
            Msg::Editor(msg) => editor::update(&mut self.writer, msg, at)
                .into_iter()
                .map(Out::Editor)
                .collect(),
            Msg::Reader(msg) => editor::read::update(&mut self.writer, msg, at.instant)
                .into_iter()
                .map(Out::Editor)
                .collect(),
            Msg::Work(msg) => self.work.update(msg).into_iter().map(Out::Work).collect(),
            Msg::Tabs(msg) => self.tabs_update(msg, open),
            Msg::Large(msg) => self.large_msg(msg, open),
            Msg::Plain(plain) => self.update(plain.into_msg(), open, at),
        }
    }

    /// A message of the large documents: a fit while the view is gone hides it; a change on the
    /// disk scans again only the large document that shows (A6W-31).
    fn large_msg(&mut self, msg: large::Msg, open: Option<&Path>) -> Vec<Out> {
        match msg {
            large::Msg::Fit { .. } if self.large_left(open) => {
                self.large_msg(large::Msg::Hide, open)
            }
            large::Msg::Touched if !self.large_shows(open) => Vec::new(),
            msg => self.large.update(msg).into_iter().map(Out::Large).collect(),
        }
    }
}

#[cfg(test)]
#[path = "editing_tests.rs"]
mod tests;
