//! The chat input as a component (COMP-1, COMP-4; docs/zendo/chat.md, TEXT-1 to TEXT-5): the edit
//! actions, the chars that the keys type, the chips as units, and the history on the edges. The
//! parent gives the width of the input and the history of the session (COMP-7), and does the
//! clipboard, the templates and the shared edits with the copy of the pointer. The chat pane
//! (`pane.rs`), a child of the agent group, holds the input of each slot and asks the runtime with
//! `Cmd` for what an input needs; the answers come back as `News` (COMP-6). The composer owns its
//! model and its messages: its edits (`composer_edit.rs`), its messages (`composer_msg.rs`), its
//! window (`window.rs`) and the chat tools that its model holds (`tools.rs`) are its files.
mod cmd;
pub mod composer;
mod facts;
mod pane;
mod shown;
pub use cmd::{Cmd, News};
pub use composer::Composer;
pub use composer::at::{AT_ROWS, AtKey, AtPick};
pub use composer::composer_edit::{EditMsg, EditOut, update};
pub use composer::composer_msg::{Msg as ComposerMsg, Out as ComposerOut};
pub use composer::slash::Slash;
pub use pane::{ChatPane, Msg, Out};
