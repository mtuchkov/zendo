//! The test binary `sessions_term`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod activity;
mod attention;
mod background;
mod cli_messages;
mod core_messages;
mod handoff;
#[cfg(target_os = "linux")]
mod links_terminal;
mod panic_probe;
mod perform_programs;
mod process_groups;
mod program_terminal;
mod session_input;
mod session_names;
mod sessions;
mod tea_demo_terminal;
mod terminal;
mod terminal_mouse;
mod terminal_output;
mod terminal_service;
mod zendo_runs;
