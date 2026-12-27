//! The documents of a repository: notes, the file tree, the project structure, the search of notes,
//! and the delta.
pub mod delta;
pub mod disk;
pub mod link_find;
pub mod notes;
pub mod search;
pub(crate) mod search_lines;
pub mod structure;
pub mod tree;
