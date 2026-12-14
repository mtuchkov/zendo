//! The messages that a test sends to a part of the model without a key, as the parts of the core
//! send them; and the world of a test: what a real run takes from the config, the machine or the
//! saved state (S12 step 3). A test changes the model only through these and the steps.
use super::Driver;
use crate::core::app::{App, ComposerMsg, ComposerOut, FilesMsg};
use crate::core::docs::Msg as DocsMsg;

impl Driver {
    /// A message of the docs group, with each command that it asks for.
    pub fn docs_msg(&mut self, msg: DocsMsg) {
        self.step(|app, cmds| crate::core::app::files_apply::docs_msg(app, cmds, msg));
    }

    /// A message of the read view of the note pane.
    pub fn reader(&mut self, msg: crate::core::editor::read::Msg) {
        self.docs_msg(DocsMsg::Reader(msg));
    }

    /// A message of the editor of the note pane and the float.
    pub fn editor(&mut self, msg: crate::core::editor::Msg) {
        self.docs_msg(DocsMsg::Editor(msg));
    }

    /// A message of the tree, at the time of the step.
    pub fn tree(&mut self, msg: crate::core::tree::Msg) {
        self.step(|app, cmds| {
            crate::core::app::files_apply::docs_msg(app, cmds, DocsMsg::Tree(msg, app.now.instant))
        });
    }

    /// A message of the library.
    pub fn files(&mut self, msg: FilesMsg) {
        self.docs_msg(DocsMsg::Files(msg));
    }

    /// A message of the chat input of the active agent session; its outs come back.
    pub fn composer(&mut self, msg: ComposerMsg) -> Vec<ComposerOut> {
        self.step(|app, cmds| crate::core::app::chat::input(app, cmds, msg))
    }

    /// A message of the music, which the root gives to the music as the player of the runtime
    /// sends it (COMP-5): the driver names no function of the core for it.
    pub fn music_msg(&mut self, msg: crate::core::music::Msg) {
        self.send(crate::core::app::Msg::Music(msg));
    }

    /// A message of the background processes, which the root gives to them as the runtime tells
    /// it (COMP-5): the driver names no function of the core for it.
    pub fn bg_msg(&mut self, msg: crate::core::background::Msg) {
        self.send(crate::core::app::Msg::Background(msg));
    }

    /// A message of the attention, which the root gives to the attention as the parts of the core
    /// tell it (COMP-5): the driver names no function of the core for it.
    pub fn attention_msg(&mut self, msg: crate::core::attention::Msg) {
        self.send(crate::core::app::Msg::Attention(msg));
    }

    /// A message of the transcripts.
    pub fn transcript(&mut self, msg: crate::core::transcript::Msg) {
        self.agent_msg(crate::core::agent::Msg::Transcript(msg));
    }

    /// The commands of one message, which the driver does not do: a test of what `update` asks.
    pub fn commands_of(
        &mut self,
        msg: crate::core::app::Msg,
        at: crate::core::app::At,
    ) -> Vec<crate::core::app::Cmd> {
        self.went_to(at);
        self.arrange(|app| crate::core::app::step::update(app, msg, at))
    }

    /// The draw of the view alone, at `at`: no message of the runtime comes first, and the
    /// elements of the frame go to the caller.
    pub fn draw_alone(
        &self,
        frame: &mut ratatui::Frame,
        at: crate::core::app::At,
    ) -> Vec<(ratatui::layout::Rect, crate::core::app::Target)> {
        crate::core::app::fit::draw(
            self,
            frame,
            at,
            &self
                .context
                .decor
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// The cache of the view that the highlight commands of the driver fill (DOC-3).
    pub fn decor(&self) -> &std::sync::Mutex<crate::text::decor::Decor> {
        &self.context.decor
    }

    /// The commands that the end of a step with no change asks for, which the driver does not do.
    pub fn asks_now(&mut self) -> Vec<crate::core::app::Cmd> {
        self.arrange(|app| crate::core::app::step::finish(app, Default::default()))
    }

    /// The files whose title the find panel asked the runtime for so far, in the order of the
    /// asks (FIND-61).
    pub fn titles_read(&self) -> &[std::path::PathBuf] {
        &self.titles
    }

    /// The world of a test, before the step that needs it: what a real run takes from the
    /// config, the machine or the saved state (a mock program, a config file, a saved session).
    /// No command comes from it.
    pub fn arrange<R>(&mut self, world: impl FnOnce(&mut App) -> R) -> R {
        self.alone(|app, _| world(app))
    }
}
