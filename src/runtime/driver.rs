//! A core with a runtime on the calling thread: a message goes into `update`, and its commands
//! are done at once, before the call returns. The tests use it: after a key, the state is what
//! the user would see when each command ended.
use std::ops::{Deref, DerefMut};

use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use super::clock;
use crate::agent::Event;
use crate::app::{App, At, Cmd, Config, Msg};

#[derive(Default)]
pub struct Driver {
    app: App,
}

impl Driver {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        Ok(Self { app: App::new(config)? })
    }

    /// One message with the time of now, and each command that it asks for.
    pub fn send(&mut self, msg: Msg) {
        self.send_at(msg, clock::now());
    }

    /// One message with a time that the caller gives: a test of what the time changes.
    pub fn send_at(&mut self, msg: Msg, at: At) {
        let commands: Vec<Cmd> = self.app.update(msg, at);
        // The core has no command yet: each stage of the move adds a kind
        // (docs/milestones/tea-architecture.md).
        debug_assert!(commands.is_empty());
    }

    /// One frame, at the time of now.
    pub fn draw(&mut self, frame: &mut ratatui::Frame) {
        self.app.draw(frame, clock::now());
    }

    pub fn draw_at(&mut self, frame: &mut ratatui::Frame, at: At) {
        self.app.draw(frame, at);
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        self.send(Msg::Key(key));
    }

    pub fn on_paste(&mut self, text: String) {
        self.send(Msg::Paste(text));
    }

    pub fn on_mouse(&mut self, event: MouseEvent) {
        self.send(Msg::Mouse(event));
    }

    pub fn on_focus(&mut self, focused: bool) {
        self.send(Msg::Focus(focused));
    }

    pub fn on_agent(&mut self, event: Event) {
        self.send(Msg::Agent(event));
    }

    pub fn tick(&mut self) {
        self.send(Msg::Tick);
    }

    pub fn poll_find(&mut self) {
        self.send(Msg::Found);
    }

    pub fn edge_scroll(&mut self) {
        self.send(Msg::Pulse);
    }
}

/// A test reads the state as the user sees it, and sets up a state that no key reaches.
impl Deref for Driver {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

impl DerefMut for Driver {
    fn deref_mut(&mut self) -> &mut App {
        &mut self.app
    }
}
