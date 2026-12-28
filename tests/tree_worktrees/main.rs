//! The test binary `tree_worktrees`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod branch;
mod disk_look;
mod disk_reads;
mod doc_tabs;
mod file_watch;
mod forks;
mod page_moves;
mod rename;
mod tree_fold;
mod tree_git;
mod tree_git_base;
mod tree_git_main;
mod tree_git_submodule;
mod tree_open;
mod tree_scroll;
mod tree_start;
mod tree_text;
mod tree_views;
mod watch_limit;
mod work;
mod worktree;
mod worktree_base;
mod worktree_moves;
mod worktree_submodules;
