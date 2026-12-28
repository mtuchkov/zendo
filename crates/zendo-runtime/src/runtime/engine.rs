//! The binding of the app to the loop of the platform: the model of the app with the step, the
//! subscriptions, the times, the view and the queries of the core over it, and the mouse that
//! knows the elements of the frame that the terminal shows (ADR 0028, PILLAR-12, MOUSE-1). The
//! loop and the exit name only the trait `Program`, which the engine implements here.
use super::exit_words::{given_up, moves_of, way_out_words};
use super::media::terminal_sound;
use super::perform::keys;
use super::platform::event_loop::{Effect, input};
use super::platform::program::{Cursor, Program, Told};
use super::screen::pointer::{self, Mouse};
use super::{Executor, Router};
use crate::core::app::wake;
use crate::core::app::{App, At, Cmd, Msg, Sub, Target, leaving_group, query, step, sub};
use crate::core::screen::pointer as core_pointer;
use crate::core::ui;
use crate::core::ui::caret as ui_caret;
use crate::text::decor::Decor;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::Event;
use ratatui::layout::{Rect, Size};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The app that the loop runs: it owns the model, as the caller of the loop owned it before,
/// and the mouse with the elements of the last frame that the terminal shows.
pub struct Engine {
    app: App,
    mouse: Mouse,
}

impl Engine {
    /// The engine of the model `app`.
    pub fn new(app: App) -> Self {
        Self {
            app,
            mouse: Mouse::default(),
        }
    }

    /// The text of a mouse selection in the cells `frame` of the last frame, as the message of the
    /// pointer (MOUSE-2, ADR 0043).
    pub(in crate::runtime) fn screen_text(
        &self,
        frame: Option<&Buffer>,
        ask: core_pointer::Cmd,
    ) -> core_pointer::Msg {
        pointer::screen_text(frame, &self.mouse, ask)
    }
}

/// The message of what the loop tells, with `mouse`, which knows the elements of the last frame
/// (MSG-1, MOUSE-1).
pub fn message(told: Told, mouse: &mut Mouse) -> Msg {
    match told {
        Told::Input(event) => input_message(event, mouse),
        Told::Keyboard { legacy } => Msg::Keyboard { legacy },
        Told::Tick => Msg::Tick,
        Told::Frame => Msg::Frame,
        Told::Drawn(frame) => Msg::Drawn { frame },
        Told::Settle => Msg::leaving(leaving_group::Msg::settle()),
        Told::InOrder(busy) => Msg::leaving(leaving_group::Msg::in_order(busy)),
        Told::Stopping(count) => Msg::leaving(leaving_group::Msg::stopping(count)),
        Told::WayOut => Msg::leaving(leaving_group::Msg::way_out()),
        Told::Say(words) => Msg::say(words),
    }
}

/// The message of an event of the terminal (MSG-1). A mouse event names the elements that the
/// last frame shows under the pointer (MOUSE-1). A key and a mouse event become the types of
/// zendo in the seam of the keys of the platform (ADR 0049, step K1).
fn input_message(event: Event, mouse: &mut Mouse) -> Msg {
    match event {
        // A key that goes up ends `m` or `u` held in read mode (FILES-45, FILES-47).
        Event::Key(k) => Msg::Key(input::key(k)),
        Event::Paste(s) => Msg::Paste(s),
        Event::Mouse(m) => mouse.message(input::mouse(m)),
        Event::FocusGained => Msg::Focus(true),
        Event::FocusLost => Msg::Focus(false),
        Event::Resize(width, height) => Msg::Resize { width, height },
    }
}

/// The owner of the engine reads the model as the user sees it, as it did with the model it
/// owned: the program reads the words of the end and the ask for an upgrade after the loop. Only
/// `update` changes the model (MODEL-3): the engine gives no `&mut App`.
impl Deref for Engine {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

impl Program for Engine {
    type Route = Router;
    type Hits = Vec<(Rect, Target)>;
    type Cache = Decor;

    fn update(&mut self, msg: Msg, at: At) -> Vec<Cmd> {
        step::update(&mut self.app, msg, at)
    }

    fn message(&mut self, told: Told) -> Msg {
        message(told, &mut self.mouse)
    }

    fn effect(cmd: Cmd) -> Effect<Self> {
        keys::effect(cmd)
    }

    fn ring() -> bool {
        terminal_sound::ring()
    }

    fn subscriptions(&self) -> Vec<Sub> {
        sub::subscriptions(&self.app)
    }

    fn next_wake(&self) -> Option<Instant> {
        wake::next_wake(&self.app)
    }

    fn frame_wait(&self) -> Option<Duration> {
        wake::frame_wait(&self.app)
    }

    fn screen(&self) -> Size {
        query::screen(&self.app)
    }

    fn frames(&self) -> u64 {
        query::frames(&self.app)
    }

    fn cache(executor: &Executor) -> &Mutex<Decor> {
        &executor.context().decor
    }

    fn view(&self, frame: &mut ratatui::Frame, at: At, decor: &Decor) -> Vec<(Rect, Target)> {
        ui::draw_screen(frame, &self.app, at, decor)
    }

    fn show(&mut self, hits: Self::Hits) {
        self.mouse.show(hits);
    }

    fn cursor(&self) -> Cursor {
        let caret = ui_caret::caret(&self.app);
        Cursor {
            block: caret.block,
            color: caret.color,
        }
    }

    fn root(&self) -> &Path {
        query::root(&self.app)
    }

    fn quit(&self) -> bool {
        query::quit(&self.app)
    }

    fn quits(&self) -> bool {
        query::quits(&self.app)
    }

    fn exit_waits(&self) -> bool {
        query::exit_waits(&self.app)
    }

    fn in_order(&self) -> Option<bool> {
        query::in_order(&self.app)
    }

    fn stopping(&self) -> Option<usize> {
        query::stopping(&self.app)
    }

    fn moves(&self, change: Option<&'static str>) -> Vec<String> {
        moves_of(&self.app, change)
    }

    fn given_up(
        &self,
        change: Option<&'static str>,
        moves: Vec<String>,
        unsent: &[PathBuf],
    ) -> Option<String> {
        given_up(&self.app, change, moves, unsent)
    }

    fn way_out_words(
        &self,
        change: Option<&'static str>,
        moves: Vec<String>,
        unsent: &[PathBuf],
    ) -> Option<String> {
        way_out_words(&self.app, change, moves, unsent)
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "exit_tests.rs"]
mod exit_tests;
