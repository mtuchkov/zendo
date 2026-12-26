//! The binding of the app to the loop of the platform: the model of the app with the step, the
//! subscriptions, the times, the view and the queries of the core over it (ADR 0028, PILLAR-12).
//! The loop and the exit name only the trait `Program`, which the engine implements here.
use super::exit_words::{given_up, moves_of, way_out_words};
use super::platform::program::{Program, Told};
use crate::core::app::wake;
use crate::core::app::{App, At, Cmd, Msg, Sub, Target, fit, leaving_group, query, step, sub};
use crate::core::ui::caret::{self as ui_caret, Caret};
use crate::text::decor::Decor;
use ratatui::layout::{Rect, Size};
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The app that the loop runs: it owns the model, as the caller of the loop owned it before.
pub struct Engine {
    app: App,
}

impl Engine {
    /// The engine of the model `app`.
    pub fn new(app: App) -> Self {
        Self { app }
    }
}

/// The owner of the engine reads the model as the user sees it, and sets up a state that no key
/// reaches, as it did with the model it owned.
impl Deref for Engine {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

impl DerefMut for Engine {
    fn deref_mut(&mut self) -> &mut App {
        &mut self.app
    }
}

impl Program for Engine {
    fn update(&mut self, msg: Msg, at: At) -> Vec<Cmd> {
        step::update(&mut self.app, msg, at)
    }

    fn message(told: Told) -> Msg {
        match told {
            Told::Tick => Msg::Tick,
            Told::Frame => Msg::Frame,
            Told::Drawn(frame) => Msg::Drawn { frame },
            Told::Settle => Msg::leaving(leaving_group::Msg::settle()),
            Told::WayOut => Msg::leaving(leaving_group::Msg::way_out()),
            Told::Say(words) => Msg::say(words),
        }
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

    fn view(&self, frame: &mut ratatui::Frame, at: At, decor: &Decor) -> Vec<(Rect, Target)> {
        fit::draw(&self.app, frame, at, decor)
    }

    fn caret(&self) -> Caret {
        ui_caret::caret(&self.app)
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

    fn writes_done(&self) -> bool {
        query::writes_done(&self.app)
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
