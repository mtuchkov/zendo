//! The plain data of the commands of the file tree and of the news that the runtime answers (ADR
//! 0009, COMP-6): a scan of the repository and the read of `project-structure.toml`. The runtime
//! does the work; the tree decides. No model lives here.
use crate::core::shared::disk::StructureNow;
use crate::core::shared::tree;
use std::path::PathBuf;

/// A command of the file tree, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Walk the repository, or ask git for the changes of a worktree (ADR 0009).
    ScanTree(tree::Scan),
    /// Read `project-structure.toml` of the repository `root`.
    LoadStructure { root: PathBuf },
}

/// What the runtime tells the file tree: the answer of a scan, or `project-structure.toml` as it
/// read it.
#[derive(Debug)]
pub enum News {
    Scanned(Box<tree::Scanned>),
    Structure(Box<StructureNow>),
}
