//! The engine gives the loop the messages of the core for what the loop tells it.
use super::Engine;
use crate::core::app::{Msg, leaving_group};
use crate::runtime::platform::program::{Program, Told};

// VIEW-11, MSG-8, FRAME-7, WRITE-7, FAIL-6: each thing that the loop tells the program is
// the one message of the core for it: the timer, the frame after messages, the newest frame that
// a write shows, the steps of a quit, a way out, and the words of what the exit gave up.
#[test]
fn each_thing_the_loop_tells_is_its_message_of_the_core() {
    let pairs = [
        (Told::Tick, Msg::Tick),
        (Told::Frame, Msg::Frame),
        (Told::Drawn(3), Msg::Drawn { frame: 3 }),
        (Told::Settle, Msg::leaving(leaving_group::Msg::settle())),
        (Told::WayOut, Msg::leaving(leaving_group::Msg::way_out())),
        (Told::Say("gone".into()), Msg::say("gone".into())),
    ];
    for (told, msg) in pairs {
        assert_eq!(
            format!("{:?}", Engine::message(told.clone())),
            format!("{msg:?}"),
            "{told:?}"
        );
    }
}
