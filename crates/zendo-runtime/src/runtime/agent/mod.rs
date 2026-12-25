//! The handler of the Agent pillar in the runtime (docs/zendo/internals/pillars.md): the gate of
//! the commands for the agent, the worker of the journal of the message board, and the commands of
//! the board and of the forks.
pub(super) mod agent_gate;
pub(super) mod board_worker;
pub(super) mod perform_agent;
pub(super) mod perform_board;
pub(super) mod perform_forks;
