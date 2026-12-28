//! The engine gives the loop the messages of the core for what the loop tells it.
use super::Engine;
use crate::core::app::{Msg, leaving_group};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::runtime::platform::program::{Program, Told};
use crate::runtime::test_app;
use ratatui::crossterm::event::{self as term, Event};

// MSG-1, VIEW-11, MSG-8, FRAME-7, WRITE-7, FAIL-6: each thing that the loop tells the program is
// the one message of the core for it: a key, a paste, the focus, the size and the keyboard of the
// terminal, the timer, the frame after messages, the newest frame that a write shows, the steps
// of a quit, a way out, and the words of what the exit gave up.
#[test]
fn each_thing_the_loop_tells_is_its_message_of_the_core() {
    let mut engine = Engine::new(test_app::app());
    let key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    let term_key = term::KeyEvent::new(term::KeyCode::Char('x'), term::KeyModifiers::NONE);
    let pairs = [
        (Told::Input(Event::Key(term_key)), Msg::Key(key)),
        (
            Told::Input(Event::Paste("text".into())),
            Msg::Paste("text".into()),
        ),
        (Told::Input(Event::FocusLost), Msg::Focus(false)),
        (
            Told::Input(Event::Resize(80, 24)),
            Msg::Resize {
                width: 80,
                height: 24,
            },
        ),
        (
            Told::Keyboard { legacy: true },
            Msg::Keyboard { legacy: true },
        ),
        (Told::Tick, Msg::Tick),
        (Told::Frame, Msg::Frame),
        (Told::Drawn(3), Msg::Drawn { frame: 3 }),
        (Told::Settle, Msg::leaving(leaving_group::Msg::settle())),
        (
            Told::InOrder(true),
            Msg::leaving(leaving_group::Msg::in_order(true)),
        ),
        (Told::WayOut, Msg::leaving(leaving_group::Msg::way_out())),
        (Told::Say("gone".into()), Msg::say("gone".into())),
    ];
    for (told, msg) in pairs {
        assert_eq!(
            format!("{:?}", engine.message(told.clone())),
            format!("{msg:?}"),
            "{told:?}"
        );
    }
}
