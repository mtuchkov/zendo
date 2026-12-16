//! The worker of the copies, with tools of the test in the place of the clipboard of the system.
use super::{Copier, Copying};
use crate::core::app::Msg;
use crate::core::copies;
use crate::runtime::sink::Sink;
use crate::testing::waits;
use std::sync::mpsc;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::time;

// PANES-69, COMMAND-8: the worker takes the copies in their order: a copy that comes while the one
// before it runs waits for it, so the tool gets the last copy last; each answer goes to the sink.
#[tokio::test]
async fn the_copies_reach_the_tool_in_their_order() {
    let (sink, mut answers) = unbounded_channel();
    let (started, first_runs) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let copier = Copier::start(Sink::new(&sink, Msg::Copies), sink, move |text| {
        if text == "one" {
            started.send(()).expect("the test waits");
            released.recv().expect("the test releases the copy");
        }
        Some(copies::Msg::Failed {
            tools: vec![text.to_string()],
        })
    });
    copier.copy("one".into());
    first_runs
        .recv_timeout(waits::WITHIN)
        .expect("the first copy runs");
    copier.copy("two".into());
    release.send(()).unwrap();
    let mut got = Vec::new();
    for _ in 0..2 {
        let answer = time::timeout(waits::WITHIN, answers.recv()).await;
        match answer {
            Ok(Some(Msg::Copies(copies::Msg::Failed { tools }))) => got.extend(tools),
            other => panic!("the answer of a copy: {other:?}"),
        }
    }
    assert_eq!(got, ["one", "two"]);
}

// ADR 0043, COMP-6: the copies answer through the sink of the copies; only the failure of the
// guard goes into the queue of the loop itself (COMMAND-10).
const _: fn(Sink<copies::Msg>, &UnboundedSender<Msg>) -> Copying = Copying::new;
