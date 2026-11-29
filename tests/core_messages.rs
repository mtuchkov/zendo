//! The messages of the core (docs/zendo/internals/messages.md).
mod common;

use common::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;
use zendo::app::Msg;
use zendo::runtime::Driver as App;
use zendo::runtime::clock;

fn screen(app: &mut App, at: zendo::app::At) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(140, 40)).unwrap();
    term.draw(|f| app.draw_at(f, at)).unwrap();
    term.backend().buffer().clone()
}

/// The keys of a short visit: move in the note, and start a selection.
fn keys() -> Vec<KeyEvent> {
    "jjkvj".chars().map(|c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)).collect()
}

// MSG-3, MSG-4: the same first state and the same messages with the same times give the same
// screen; the core takes the time only from its messages.
#[test]
fn the_same_messages_give_the_same_screen() {
    let files = [("docs/notes/2026-11-18-a.md", "# A\n\nfirst line\n\nsecond line\n\nthird line\n")];
    let start = clock::now();
    let run = |name: &str, keys: Vec<KeyEvent>| {
        let root = repo(name, &files);
        let mut app = app(&root);
        let mut at = start;
        for key in keys {
            at.instant += Duration::from_millis(40);
            app.send_at(Msg::Key(key), at);
        }
        at.instant += Duration::from_secs(1);
        app.send_at(Msg::Tick, at);
        let frame = screen(&mut app, at);
        let _ = std::fs::remove_dir_all(root);
        frame
    };
    let (first, second) = (run("messages-one", keys()), run("messages-two", keys()));
    assert_eq!(first, second);
    assert_ne!(first, run("messages-none", Vec::new()), "the keys changed nothing, so the test shows nothing");
}

// MSG-3, VIEW-11: time is data of the messages. A message of the status bar shows for four
// seconds of message time, with times that are ten days away from the clock of the machine: a
// core that read a clock would keep it, or drop it at once.
#[test]
fn the_time_of_the_core_is_the_time_of_its_messages() {
    // With a structure file, the status bar has room for the message.
    let root = repo("messages-time", &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n"), ("project-structure.toml", "")]);
    let mut app = app(&root);
    let mut at = clock::now();
    at.instant += Duration::from_secs(10 * 24 * 3600);
    at.local += chrono::Duration::days(10);
    app.send_at(Msg::Tick, at);
    app.flash("the time is data");
    let shows = |app: &mut App, at| screen(app, at).content().iter().map(|cell| cell.symbol()).collect::<String>().contains("the time is data");
    at.instant += Duration::from_secs(3);
    app.send_at(Msg::Tick, at);
    assert!(shows(&mut app, at), "three seconds of message time: the message still shows");
    at.instant += Duration::from_secs(2);
    app.send_at(Msg::Tick, at);
    assert!(!shows(&mut app, at), "five seconds of message time: the message is gone");
    let _ = std::fs::remove_dir_all(root);
}
