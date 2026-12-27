//! The open base window: its field, the local branches, the selection and what it does now
//! (FILES-92 to FILES-95, FILES-99).
use super::{Cmd, Label, Out};
use crate::core::shared::base_window::BaseView;
pub use crate::core::shared::base_window::Stage;
use crate::text::field::Field;
use std::path::Path;

/// The open window.
#[derive(Clone, Debug)]
pub struct Window {
    pub(super) label: Label,
    pub(super) field: Field,
    /// The local branches; none while git reads them.
    pub(super) branches: Option<Vec<String>>,
    /// Why the branches did not come (FILES-95).
    pub(super) note: Option<String>,
    pub(super) sel: usize,
    /// The user moved the selection since the last change of the text (FILES-93).
    pub(super) moved: bool,
    pub(super) stage: Stage,
}

impl Window {
    pub(super) fn new(label: Label) -> Self {
        Self {
            label,
            field: Field::new(""),
            branches: None,
            note: None,
            sel: 0,
            moved: false,
            stage: Stage::Pick,
        }
    }

    /// The branches that match the text, without regard to case (FILES-92).
    pub fn rows(&self) -> Vec<&str> {
        let text = self.field.text().trim().to_lowercase();
        self.branches
            .iter()
            .flatten()
            .filter(|b| b.to_lowercase().contains(&text))
            .map(String::as_str)
            .collect()
    }

    /// Git still reads the branches.
    pub fn loading(&self) -> bool {
        self.branches.is_none()
    }

    /// Why the branches did not come: the unit tests read it.
    #[cfg(test)]
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    #[cfg(test)]
    pub fn selected(&self) -> usize {
        self.sel
    }

    #[cfg(test)]
    pub fn stage(&self) -> &Stage {
        &self.stage
    }

    #[cfg(test)]
    pub fn field(&self) -> &Field {
        &self.field
    }

    /// What the window shows (FILES-92).
    pub(super) fn view(&self) -> BaseView {
        BaseView {
            dir: self.label.dir.clone(),
            text: self.field.text().to_string(),
            selection: self.field.selection(),
            cursor_width: self.field.cursor_width(),
            rows: self.rows().into_iter().map(String::from).collect(),
            loading: self.loading(),
            note: self.note.clone(),
            selected: self.sel,
            stage: self.stage.clone(),
        }
    }

    /// The name that enter takes (FILES-93): the typed name when it is a branch; else the selected
    /// row when the user moved the selection or typed nothing; else, or with no row, the typed name.
    pub(super) fn chosen(&self) -> Option<String> {
        let text = self.field.text().trim();
        if self.branches.iter().flatten().any(|b| b == text) {
            return Some(text.to_string());
        }
        let row = (self.moved || text.is_empty())
            .then(|| self.rows().get(self.sel).map(|r| r.to_string()))
            .flatten();
        row.or_else(|| (!text.is_empty()).then(|| text.to_string()))
    }

    /// The selected row goes into the field (`tab`).
    pub(super) fn complete(&mut self) {
        if let Some(row) = self.rows().get(self.sel).map(|r| r.to_string()) {
            self.field.set(&row);
            (self.sel, self.moved) = (0, false);
        }
    }

    /// The selection moves one row down or up.
    pub(super) fn step(&mut self, down: bool) {
        let rows = self.rows().len();
        if rows == 0 {
            return;
        }
        let last = rows - 1;
        self.sel = if down {
            (self.sel + 1).min(last)
        } else {
            self.sel.saturating_sub(1)
        };
        self.moved = true;
    }

    /// The text changed: the selection starts again at the first row.
    pub(super) fn typed(&mut self) {
        (self.sel, self.moved) = (0, false);
    }

    /// Git checks `name`.
    pub(super) fn check(&mut self, name: String) -> Vec<Out> {
        self.stage = Stage::Wait {
            name: name.clone(),
            fetch: false,
        };
        vec![Out::Ask(Cmd::Check {
            root: self.label.root.clone(),
            dir: self.label.dir.clone(),
            name,
        })]
    }

    /// Git fetches `name` from `origin`.
    pub(super) fn fetch(&mut self, name: String) -> Out {
        self.stage = Stage::Wait {
            name: name.clone(),
            fetch: true,
        };
        Out::Ask(Cmd::Fetch {
            root: self.label.root.clone(),
            dir: self.label.dir.clone(),
            name,
        })
    }

    /// The window waits for the check (`fetch` false) or the fetch of `name` in `dir`.
    pub(super) fn waits(&self, dir: &Path, name: &str, fetch: bool) -> bool {
        self.label.dir == dir
            && self.stage
                == Stage::Wait {
                    name: name.to_string(),
                    fetch,
                }
    }
}
