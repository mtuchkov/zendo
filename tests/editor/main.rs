//! The test binary `editor`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod agent_edits;
mod agent_work;
mod annotations;
mod decoration;
mod delta_pane;
mod document_text;
mod float;
mod merge_git;
mod new_note;
mod note_to_spec;
mod notes_repo;
mod read_window_marks;
mod selection_keys;
mod table_selection;
mod templates;
mod text_input;
mod undo;
mod write_conflicts;
mod write_keys;
