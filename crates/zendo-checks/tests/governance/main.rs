//! The test binary `governance` of the crate of the checks (ADR 0049): one module for each former
//! file `tests/<module>.rs`, `test_binaries`, the check of the top-level files of `tests/`, and
//! `workspace`, the check of the dependencies of the crates. The checks find each file from the
//! root of the repository (`zendo_checks::root`).

mod app_graph;
mod baseline_check;
mod book_review;
mod boyscout;
mod clippy_files;
mod code_size;
mod core_source;
mod core_update;
mod doc_limits;
mod exceptions;
mod external_programs;
mod graph_changes;
mod handoffs;
mod hook_awk;
mod ink_source;
mod message_time;
mod old_name;
mod one_arm;
mod panics;
mod pre_commit;
mod release;
mod short_paths;
mod shown_updates;
mod tea_demo_source;
mod tea_rules;
mod test_binaries;
mod traceability;
mod user_data_writes;
mod version_source;
mod workflows;
mod workspace;
mod wrappers;
