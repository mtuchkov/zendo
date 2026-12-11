//! The documents of a repository: notes, the file tree, the project structure, the values of the
//! search of the find panel, and the delta.
pub mod delta;
pub mod disk;
pub mod find_member;
pub mod find_rules;
pub mod grep;
pub mod link_find;
pub mod notes;
pub mod search;
pub(crate) mod search_lines;
pub mod structure;
pub mod tree;
