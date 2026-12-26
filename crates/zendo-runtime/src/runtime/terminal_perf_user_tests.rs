//! The user of the acceptance test of the time budget: a thread that sends the keys and the wheel
//! of a step one at a time, each when the loop settled after the one before, as a key that the
//! user holds while the loop keeps up, and that names the steps with their times; and the terminal
//! of the test, which keeps the text of its last frames.
use super::super::Input;
use crate::core::app::Msg;
use chrono::{DateTime, Utc};
use ratatui::backend::{Backend, ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind,
};
use ratatui::layout::{Position, Size};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{hint, thread};
use tokio::sync::mpsc::UnboundedSender;
use zendo_test_support::testing::waits::WITHIN;

/// The size of the terminal of the test.
pub(super) const WIDTH: u16 = 120;
pub(super) const HEIGHT: u16 = 40;

/// The last frames that the terminal got, with their times.
pub(super) type Frames = Arc<Mutex<VecDeque<(Instant, String)>>>;

/// A test terminal that keeps the text of its last 256 frames.
pub(super) struct Watched(pub(super) TestBackend, pub(super) Frames);

impl Backend for Watched {
    type Error = <TestBackend as Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        content: I,
    ) -> Result<(), Self::Error> {
        self.0.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.0.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.0.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.0.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.0.clear_region(clear_type)
    }
    fn size(&self) -> Result<Size, Self::Error> {
        self.0.size()
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.0.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        let text: String = self
            .0
            .buffer()
            .content()
            .chunks(usize::from(WIDTH))
            .map(|row| row.iter().map(Cell::symbol).collect::<String>() + "\n")
            .collect();
        let mut frames = self.1.lock().unwrap();
        frames.push_back((Instant::now(), text));
        if frames.len() > 256 {
            frames.pop_front();
        }
        drop(frames);
        self.0.flush()
    }
}

/// A step of the user and its times: by the clock of the telemetry, to find its records, and its
/// length.
pub(super) struct Step {
    pub(super) name: String,
    pub(super) from: DateTime<Utc>,
    pub(super) to: DateTime<Utc>,
    pub(super) took: Duration,
}

/// The user: the keys of the loop, the frames of the terminal, the messages of the services, and
/// the steps so far.
pub(super) struct User {
    keys: UnboundedSender<Input>,
    frames: Frames,
    results: Option<UnboundedSender<Msg>>,
    pub(super) steps: Vec<Step>,
    /// The end of the last step: the next step starts there, so the steps cover the run.
    since: (Instant, DateTime<Utc>),
}

impl User {
    pub(super) fn new(
        keys: UnboundedSender<Input>,
        frames: Frames,
        began: (Instant, DateTime<Utc>),
    ) -> Self {
        User {
            keys,
            frames,
            results: None,
            steps: Vec::new(),
            since: began,
        }
    }

    /// The channel of the messages of the services of the loop.
    pub(super) fn with_results(&mut self, results: Option<UnboundedSender<Msg>>) {
        self.results = results;
    }

    /// The step `name`: what `act` does, from the end of the last step; `act` ends when the loop
    /// settled. The telemetry stamps its records to the millisecond, so the next step starts in
    /// the next millisecond: no record of this step has the millisecond of the next one.
    pub(super) fn step(&mut self, name: &str, act: impl FnOnce(&Self)) {
        act(self);
        let to = (Instant::now(), Utc::now());
        self.steps.push(Step {
            name: name.into(),
            from: self.since.1,
            to: to.1,
            took: to.0.saturating_duration_since(self.since.0),
        });
        while Utc::now().timestamp_millis() == to.1.timestamp_millis() {
            hint::spin_loop();
        }
        self.since = (Instant::now(), Utc::now());
    }

    /// Waits until the loop waits again after `after`, with no frame on its way to the terminal.
    pub(super) fn settled(&self, after: Instant) {
        let end = Instant::now() + WITHIN;
        while !super::super::tests::waits_so_with(after, true, |_, _| true) {
            assert!(
                Instant::now() < end,
                "the loop settles within {WITHIN:?}; the last frame:\n{}",
                self.last_frame()
            );
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// The event `event` comes now; then the loop settles.
    pub(super) fn send(&self, event: Event) {
        let read = Instant::now();
        let _ = self.keys.send(Input { event, read });
        self.settled(read);
    }

    pub(super) fn press(&self, code: KeyCode, modifiers: KeyModifiers) {
        self.send(Event::Key(KeyEvent::new(code, modifiers)));
    }

    pub(super) fn key(&self, code: KeyCode) {
        self.press(code, KeyModifiers::NONE);
    }

    /// The key `code`, `n` times, each in a cycle of its own.
    pub(super) fn keys(&self, code: KeyCode, n: usize) {
        (0..n).for_each(|_| self.key(code));
    }

    /// `n` turns of the wheel at the cell `(column, row)`, each in a cycle of its own.
    pub(super) fn wheel(&self, down: bool, n: usize, (column, row): (u16, u16)) {
        let kind = if down {
            MouseEventKind::ScrollDown
        } else {
            MouseEventKind::ScrollUp
        };
        (0..n).for_each(|_| {
            self.send(Event::Mouse(MouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            }))
        });
    }

    /// The message `msg` of a service comes now, as the runtime gives it; then the loop settles.
    pub(super) fn serve(&self, msg: Msg) {
        let sent = Instant::now();
        let _ = self
            .results
            .as_ref()
            .expect("the messages of the services")
            .send(msg);
        self.settled(sent);
    }

    /// Waits for a frame at or after `since` that `seen` takes, and then for the loop to settle;
    /// the failure names `what`.
    pub(super) fn shows(&self, since: Instant, what: &str, seen: impl Fn(&str) -> bool) {
        let end = Instant::now() + WITHIN;
        let found = || {
            self.frames
                .lock()
                .unwrap()
                .iter()
                .find(|(at, text)| *at >= since && seen(text))
                .map(|(at, _)| *at)
        };
        let at = loop {
            if let Some(at) = found() {
                break at;
            }
            assert!(
                Instant::now() < end,
                "not within {WITHIN:?}: {what}; the last frame:\n{}",
                self.last_frame()
            );
            thread::sleep(Duration::from_millis(1));
        };
        self.settled(at);
    }

    /// The text of the last frame.
    pub(super) fn last_frame(&self) -> String {
        self.frames
            .lock()
            .unwrap()
            .back()
            .map(|(_, text)| text.clone())
            .unwrap_or_default()
    }
}
