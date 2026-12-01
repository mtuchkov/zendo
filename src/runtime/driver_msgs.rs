//! The messages that a test sends to a part of the model without a key, as the parts of the core
//! send them; and the world of a test: what a real run takes from the config, the machine or the
//! saved state (S12 step 3). A test changes the model only through these and the steps.
use super::Driver;
use crate::app::{App, ComposerMsg, ComposerOut, FilesMsg, TreeMsg};
use crate::core::docs::Msg as DocsMsg;

impl Driver {
    /// A message of the docs group, with each command that it asks for.
    pub fn docs_msg(&mut self, msg: DocsMsg) {
        self.step(|app, cmds| crate::app::files_apply::docs_msg(app, cmds, msg));
    }

    /// A message of the read view of the note pane.
    pub fn reader(&mut self, msg: crate::core::reader::Msg) {
        self.docs_msg(DocsMsg::Reader(msg));
    }

    /// A message of the editor of the note pane and the float.
    pub fn editor(&mut self, msg: crate::core::editor::Msg) {
        self.docs_msg(DocsMsg::Editor(msg));
    }

    /// A message of the tree.
    pub fn tree(&mut self, msg: TreeMsg) {
        self.docs_msg(DocsMsg::Tree(msg));
    }

    /// A message of the library.
    pub fn files(&mut self, msg: FilesMsg) {
        self.docs_msg(DocsMsg::Files(msg));
    }

    /// A message of the chat input of the active agent session; its outs come back.
    pub fn composer(&mut self, msg: ComposerMsg) -> Vec<ComposerOut> {
        self.step(|app, cmds| crate::app::chat::input(app, cmds, msg))
    }

    /// A message of the transcripts.
    pub fn transcript(&mut self, msg: crate::core::transcript::Msg) {
        self.agent_msg(crate::core::agent::Msg::Transcript(msg));
    }

    /// The commands of one message, which the driver does not do: a test of what `update` asks.
    pub fn commands_of(&mut self, msg: crate::app::Msg, at: crate::app::At) -> Vec<crate::app::Cmd> {
        self.arrange(|app| crate::app::step::update(app, msg, at))
    }

    /// The draw of the view alone, at `at`: no message of the runtime comes first, and the
    /// elements of the frame go to the caller.
    pub fn draw_alone(&mut self, frame: &mut ratatui::Frame, at: crate::app::At) -> Vec<(ratatui::layout::Rect, crate::app::Target)> {
        self.arrange(|app| crate::app::fit::draw(app, frame, at))
    }

    /// The commands that the end of a step with no change asks for, which the driver does not do.
    pub fn asks_now(&mut self) -> Vec<crate::app::Cmd> {
        self.arrange(|app| crate::app::step::finish(app, Default::default()))
    }

    /// The world of a test, before the step that needs it: what a real run takes from the
    /// config, the machine or the saved state (a mock program, a config file, a saved session).
    /// No command comes from it.
    pub fn arrange<R>(&mut self, world: impl FnOnce(&mut App) -> R) -> R {
        self.alone(|app, _| world(app))
    }
}
