//! The sink of the answers of one component into the queue of the loop (ADR 0043).
use super::Sink;
use crate::core::app::Msg;
use crate::core::{music, status};
use tokio::sync::mpsc;

// ADR 0043, COMP-6: a sink takes the answer of its owner only and wraps it once into the message
// of the root; its clones send into the same queue, in the order of the sends.
#[test]
fn a_sink_wraps_the_answer_of_its_owner_once() {
    let (queue, mut loop_end) = mpsc::unbounded_channel();
    let music = Sink::new(&queue, Msg::Music);
    let status: Sink<status::Msg> = Sink::new(&queue, Msg::Status);
    assert!(music.send(music::Msg::Output(true)));
    assert!(status.clone().send(status::Msg::WatchFailed("why".into())));
    assert!(matches!(
        loop_end.try_recv(),
        Ok(Msg::Music(music::Msg::Output(true)))
    ));
    assert!(matches!(
        loop_end.try_recv(),
        Ok(Msg::Status(status::Msg::WatchFailed(why))) if why == "why"
    ));
    assert!(loop_end.try_recv().is_err(), "one message for each answer");
}

// ADR 0043: when the loop is gone, a send tells it and the sink is closed, so that a source ends.
#[test]
fn a_sink_without_a_loop_is_closed() {
    let (queue, loop_end) = mpsc::unbounded_channel();
    let music = Sink::new(&queue, Msg::Music);
    assert!(!music.is_closed());
    drop(loop_end);
    assert!(music.is_closed());
    assert!(!music.send(music::Msg::Output(false)));
}
