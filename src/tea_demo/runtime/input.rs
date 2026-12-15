//! The terminal input: a permanent thread of its own that reads the keyboard and the mouse and
//! only wakes the loop (ASYNC-7).

use ratatui::crossterm::event::{self, Event as Term, KeyEventKind, MouseButton, MouseEventKind};
use ratatui::layout::{Position, Size};
use tokio::sync::mpsc::UnboundedSender;

use super::{Event, Input};
use std::thread;

pub fn spawn(events: UnboundedSender<Event>) {
    thread::spawn(move || {
        while let Ok(term) = event::read() {
            let input = match term {
                Term::Key(key) if key.kind == KeyEventKind::Press => Input::Key(key),
                Term::Mouse(m) if m.kind == MouseEventKind::Down(MouseButton::Left) => {
                    Input::Click(Position::new(m.column, m.row))
                }
                Term::Resize(width, height) => Input::Resize(Size::new(width, height)),
                _ => continue,
            };
            if events.send(Event::Input(input)).is_err() {
                return;
            }
        }
    });
}
