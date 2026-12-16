//! The messages that a test sends to a part of the model without a key, as the parts of the core
//! send them; and the world of a test: what a real run takes from the config, the machine or the
//! saved state (S12 step 3). A test changes the model only through these and the steps.
use super::Driver;
use crate::core::app::{App, ComposerMsg, fit, side_info, step};
use crate::core::docs::{EditorPlain, LibraryPlain, PlainMsg, TreePlain};
use crate::core::editor::read;
use crate::core::{
    agent, app, attention, background, editor, library, music, status, tips, transcript, tree,
};
use crate::text::decor::Decor;
use ratatui::layout::Rect;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

impl Driver {
    /// A step of a test with no key for the docs group: the message of one of its children,
    /// which the root gives to the group (COMP-5). It goes in plain data, as the root message is
    /// `Send`, and the driver names no function of the core for it.
    pub fn docs_msg(&mut self, msg: PlainMsg) {
        self.send_step(app::Msg::docs(msg));
    }

    /// A message of the read view of the note pane, as a key or a click sends it: the corrections
    /// of the view, as a fit, come from the core alone, and a test does not send them.
    pub fn reader(&mut self, msg: read::Msg) {
        let plain = read::PlainMsg::try_from(msg)
            .unwrap_or_else(|msg| panic!("a test sends no {msg:?} to the read view"));
        self.editor(editor::Msg::Read(Box::new(plain)));
    }

    /// A message of the editor of the note pane and the float, which a test sends as a key or a
    /// click sends it: a message that only the core composes is no request of a test.
    pub fn editor(&mut self, msg: editor::Msg) {
        let plain = EditorPlain::try_from(msg)
            .unwrap_or_else(|msg| panic!("a test sends no {msg:?} to the editor"));
        self.docs_msg(PlainMsg::Editor(plain));
    }

    /// A message of the tree, which a test sends as a key or a click sends it.
    pub fn tree(&mut self, msg: tree::Msg) {
        let plain = TreePlain::try_from(msg)
            .unwrap_or_else(|msg| panic!("a test sends no {msg:?} to the tree"));
        self.docs_msg(PlainMsg::Tree(plain));
    }

    /// A message of the library, which a test sends as a key or a click sends it.
    pub fn files(&mut self, msg: library::Msg) {
        let plain = LibraryPlain::try_from(msg)
            .unwrap_or_else(|msg| panic!("a test sends no {msg:?} to the library"));
        self.docs_msg(PlainMsg::Library(plain));
    }

    /// A message of the chat input of the active agent session, which the root gives to the
    /// agent group (COMP-5); the input of the slot that the query names takes it. A test reads
    /// what the input has through the model.
    pub fn composer(&mut self, msg: ComposerMsg) {
        let session = side_info::input_slot(self);
        self.agent_msg(agent::Msg::Input { session, msg });
    }

    /// A message of the agent group, which the root gives to the group as the runtime tells it
    /// (COMP-5): the driver names no function of the core for it.
    pub fn agent_msg(&mut self, msg: agent::Msg) {
        self.send_step(app::Msg::agent(msg));
    }

    /// A message of the status bar, which the root gives to the status bar as the runtime tells
    /// it (COMP-5), at the time of the steps: a message that the core shows there.
    pub fn status_msg(&mut self, msg: status::Msg) {
        self.send_step(app::Msg::Status(msg));
    }

    /// A message of the tips, which the root gives to the tips as the runtime tells it (COMP-5).
    pub fn tips_msg(&mut self, msg: tips::Msg) {
        self.send_step(app::Msg::Tips(msg));
    }

    /// A message of a step that a test takes with no key, at the time of the steps
    /// (`step_time`).
    pub(super) fn send_step(&mut self, msg: app::Msg) {
        let at = self.step_time();
        self.send_at(msg, at);
    }

    /// The time of a step that a test takes with no key, and of the answers to its commands: the
    /// step takes no time, so it goes at the time of the model, which the last message, the
    /// answers of a draw or the start gave it, or at the time of the last message when that is
    /// later. A later message of the test at a time that it gives does not go before it, and no
    /// step takes the time of the model back (S81-84, MSG-3).
    pub(in crate::runtime) fn step_time(&self) -> app::At {
        let model: &App = self;
        match self.last {
            Some(last) if last > model.now.instant => {
                let now = self.now();
                let back = now.instant.saturating_duration_since(last);
                app::At {
                    instant: last,
                    local: now.local - chrono::Duration::from_std(back).unwrap_or_default(),
                }
            }
            _ => model.now,
        }
    }

    /// A message of the music, which the root gives to the music as the player of the runtime
    /// sends it (COMP-5): the driver names no function of the core for it.
    pub fn music_msg(&mut self, msg: music::Msg) {
        self.send(app::Msg::Music(msg));
    }

    /// A message of the background processes, which the root gives to them as the runtime tells
    /// it (COMP-5): the driver names no function of the core for it.
    pub fn bg_msg(&mut self, msg: background::Msg) {
        self.send(app::Msg::Background(msg));
    }

    /// A message of the attention, which the root gives to the attention as the parts of the core
    /// tell it (COMP-5): the driver names no function of the core for it.
    pub fn attention_msg(&mut self, msg: attention::Msg) {
        self.send(app::Msg::Attention(msg));
    }

    /// A message of the transcripts.
    pub fn transcript(&mut self, msg: transcript::Msg) {
        self.agent_msg(agent::Msg::Transcript(msg));
    }

    /// The commands of one message, which the driver does not do: a test of what `update` asks.
    pub fn commands_of(&mut self, msg: app::Msg, at: app::At) -> Vec<app::Cmd> {
        self.went_to(at);
        self.arrange(|app| step::update(app, msg, at))
    }

    /// The draw of the view alone, at `at`: no message of the runtime comes first, and the
    /// elements of the frame go to the caller.
    pub fn draw_alone(&self, frame: &mut ratatui::Frame, at: app::At) -> Vec<(Rect, app::Target)> {
        fit::draw(
            self,
            frame,
            at,
            &self
                .context
                .decor
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }

    /// The cache of the view that the highlight commands of the driver fill (DOC-3).
    pub fn decor(&self) -> &Mutex<Decor> {
        &self.context.decor
    }

    /// The commands that a step with no change asks for, which the driver does not do: the step
    /// of a message that changes nothing, at the time of the steps.
    pub fn asks_now(&mut self) -> Vec<app::Cmd> {
        let at = self.step_time();
        self.commands_of(app::Msg::Highlighted, at)
    }

    /// The files whose title the find panel asked the runtime for so far, in the order of the
    /// asks (FIND-61).
    pub fn titles_read(&self) -> &[PathBuf] {
        &self.titles
    }

    /// The world of a test, before the step that needs it: what a real run takes from the
    /// config, the machine or the saved state (a mock program, a config file, a saved session).
    /// No command comes from it.
    pub fn arrange<R>(&mut self, world: impl FnOnce(&mut App) -> R) -> R {
        self.alone(|app, _| world(app))
    }
}
