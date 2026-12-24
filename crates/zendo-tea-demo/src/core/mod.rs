//! The core of the tea demo only decides (chapter 1 of the zendo book). It holds all the state,
//! takes each event as a message, and returns the orders to the runtime as commands. It does no IO,
//! reads no clock and draws no random number (CORE-1):
//! `crates/zendo-checks/tests/governance/tea_demo_source.rs` checks it.
//!
//! The parts depend on each other in one direction, and the same test checks that too:
//!
//! - `app` is the root. It is the parent of the components and the only part that names them.
//! - `board`, `store`, `status_bar` and `conflict_dialog` are the components. A component has its
//!   model, its messages, its `update` and its `view`, and it names no other component (COMP-2).
//!   `update` is the only function that changes a model; it returns a `Vec` of each kind that the
//!   component has: its commands, then its out-messages for the parent (COMP-3).
//! - `ui`, `latest`, `keymap`, `file`, `rng` and `sizes` are the types that every part may use.
//!
//! The runtime runs the commands of each component and builds their answers, so it sees the
//! commands and the messages of the components. The address of an answer is the wrapper that the
//! root gives it (COMP-6).

mod app;
pub mod board;
mod conflict_dialog;
pub mod file;
pub mod keymap;
mod latest;
mod rng;
mod sizes;
pub mod status_bar;
pub mod store;
mod ui;

pub use app::{Cmd, Config, Model, Msg, Save, Sub, init, subscriptions, unsaved, update, view};
pub use latest::Ticket;
pub use rng::Seed;
pub use ui::Hit;
