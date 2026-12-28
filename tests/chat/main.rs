//! The test binary `chat`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod acp_mock;
mod agent_env;
mod agent_names;
mod board;
mod chat_flows;
mod chat_history;
mod chat_queue;
mod chat_tools;
mod chip_view;
mod claude_cli;
mod codex_hooks;
mod say_flow;
mod side_chats;
mod start_instructions;
mod transcript_follow;
mod transcript_frames;
mod transcript_selection;
