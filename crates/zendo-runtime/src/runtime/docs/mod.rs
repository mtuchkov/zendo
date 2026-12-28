//! The handler of the Documents pillar in the runtime (docs/zendo/internals/pillars.md): the
//! commands of the documents, of find, of the links, of the tabs and of the base window, with the
//! reads and the saves of the large documents.
pub mod block_sum;
pub mod disk_look;
pub(crate) mod find;
pub mod large_save;
pub(super) mod link_resolve;
pub(super) mod perform_backup;
pub(super) mod perform_docs;
pub(super) mod perform_files;
pub(super) mod perform_folder;
pub(super) mod perform_left;
pub(super) mod perform_link;
pub(super) mod perform_reads;
pub(super) mod perform_trash;
pub(super) mod perform_undo;
pub(super) mod perform_view;
pub(in crate::runtime) mod placed;
pub mod range_read;
pub mod range_scan;
pub(super) mod tab_whose;
pub mod tree_git;
pub mod tree_git_base;
pub mod tree_git_read;
pub(super) mod tree_git_submodule;
pub(super) mod write_locked;

#[cfg(test)]
mod tree_tests;
