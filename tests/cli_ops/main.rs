//! The test binary `cli_ops`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod dev_scripts;
mod doctor_fix;
#[cfg(unix)]
mod doctor_npx;
mod hooks;
mod install_script;
mod mcp;
mod notes_sync;
mod notes_sync_writes;
mod telemetry;
mod usage;
mod user_config;
