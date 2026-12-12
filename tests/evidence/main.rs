//! The test binary `evidence`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;
#[path = "mod.rs"]
mod evidence;

mod evidence_changes;
mod evidence_comment;
mod evidence_render;
mod evidence_snapshot;
mod snapshots;
