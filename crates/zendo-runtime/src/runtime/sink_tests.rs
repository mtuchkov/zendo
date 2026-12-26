//! The sink of the answers of one component into the queue of the loop (ADR 0043).
use super::{Outlet, Owned, Sink};
use crate::core::agent;
use crate::core::app::Msg;
use crate::core::codenav;
use crate::core::machine::{syntax_ask, version, watch_limit};
use crate::core::media;
use crate::core::media::music;
use crate::core::screen::{copies, pointer, status};
use crate::core::shared::agent::Event;
use crate::core::shared::library_io;
use crate::core::shared::tree_io;
use crate::core::shared::watches::{WatchFailed, WatchStop};
use crate::core::shared::writes_io;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::mpsc::{self, UnboundedSender};
use zendo_core::core::shared::board::BoardNews;
use zendo_core::core::shared::session::TermNews;

// ADR 0043, COMP-6: a sink takes the answer of its owner only and wraps it once into the message
// of the root; its clones send into the same queue, in the order of the sends.
#[test]
fn a_sink_wraps_the_answer_of_its_owner_once() {
    let (queue, mut loop_end) = mpsc::unbounded_channel();
    let music = Sink::new(&queue);
    let status: Sink<status::Msg> = Sink::new(&queue);
    assert!(music.send(music::Msg::Output(true)));
    let failed = || WatchFailed::Disk("why".into());
    assert!(status.clone().send(status::Msg::Watch(failed())));
    assert!(matches!(
        loop_end.try_recv(),
        Ok(Msg::Sound(media::Msg::Music(music::Msg::Output(true))))
    ));
    assert!(matches!(
        loop_end.try_recv(),
        Ok(Msg::Status(status::Msg::Watch(told))) if told == failed()
    ));
    assert!(loop_end.try_recv().is_err(), "one message for each answer");
}

// ADR 0043: when the loop is gone, a send tells it and the sink is closed, so that a source ends.
#[test]
fn a_sink_without_a_loop_is_closed() {
    let (queue, loop_end) = mpsc::unbounded_channel();
    let music = Sink::new(&queue);
    assert!(!music.is_closed());
    drop(loop_end);
    assert!(music.is_closed());
    assert!(!music.send(music::Msg::Output(false)));
}

// ADR 0043, COMP-6: the type of each answer names the one variant of the root that carries it to
// its owner; the parent groups (`docs`, `agent`) get the answers of their children.
#[test]
fn each_answer_goes_to_the_variant_of_its_owner() {
    let ended = || writes_io::News::Ended {
        path: PathBuf::from("a.md"),
        done: 1,
    };
    let screen = || pointer::Msg::ScreenText {
        text: "t".into(),
        chat: false,
    };
    let wrapped = [
        agent::Scan::scanned(1, Vec::new(), Vec::new()).wrap(),
        WatchStop {
            folders: 1,
            limit: None,
        }
        .wrap(),
        syntax_ask::Msg::Changed {
            dir: PathBuf::from("s"),
        }
        .wrap(),
        version::Msg::Found(None).wrap(),
        copies::Msg::Failed { tools: Vec::new() }.wrap(),
        screen().wrap(),
        ended().wrap(),
    ];
    assert!(
        matches!(
            &wrapped,
            [
                Msg::Agent(agent::Msg::Scan(_)),
                Msg::WatchLimit(watch_limit::Msg::Heard(WatchStop {
                    folders: 1,
                    limit: None
                })),
                Msg::Syntax(syntax_ask::Msg::Changed { .. }),
                Msg::Version(version::Msg::Found(None)),
                Msg::Copies(copies::Msg::Failed { .. }),
                Msg::Mouse(pointer::Msg::ScreenText { .. }),
                Msg::Docs(_),
            ]
        ),
        "{wrapped:?}"
    );
    assert_eq!(
        format!("{:?}", wrapped[6]),
        format!("{:?}", Msg::docs(ended()))
    );
}

// ADR 0043, PILLAR-18: a watch of the platform tells plain facts, and the sink of each gives it
// to its owner: the stop at the limit to the question of the limit (FILES-104), a failure to the
// status bar (FAIL-1).
#[test]
fn the_facts_of_a_watch_go_to_their_owners() {
    let wrapped = [
        WatchStop {
            folders: 3,
            limit: Some(2),
        }
        .wrap(),
        WatchFailed::Tree("tree".into()).wrap(),
        WatchFailed::Disk("disk".into()).wrap(),
    ];
    assert!(
        matches!(
            &wrapped,
            [
                Msg::WatchLimit(watch_limit::Msg::Heard(WatchStop {
                    folders: 3,
                    limit: Some(2)
                })),
                Msg::Status(status::Msg::Watch(WatchFailed::Tree(tree))),
                Msg::Status(status::Msg::Watch(WatchFailed::Disk(disk))),
            ] if tree == "tree" && disk == "disk"
        ),
        "{wrapped:?}"
    );
}

// PILLAR-18, ADR 0043: a sink is the outlet of a mechanism of the platform, which names no owner:
// the answer reaches the queue of the loop, and the outlet is closed when the loop is gone.
#[test]
fn a_sink_is_the_outlet_of_a_mechanism() {
    let (queue, mut loop_end) = mpsc::unbounded_channel();
    let outlet: Arc<dyn Outlet<WatchStop>> = Sink::outlet(&queue);
    assert!(outlet.send(WatchStop {
        folders: 1,
        limit: None
    }));
    assert!(matches!(
        loop_end.try_recv(),
        Ok(Msg::WatchLimit(watch_limit::Msg::Heard(WatchStop {
            folders: 1,
            ..
        })))
    ));
    drop(loop_end);
    assert!(outlet.is_closed());
}

/// The pins of the route of each answer: a sink is built from the queue only (ADR 0043).
type Queue<'a> = &'a UnboundedSender<Msg>;
const _: fn(Queue) -> Sink<library_io::News> = Sink::new;
const _: fn(Queue) -> Sink<tree_io::News> = Sink::new;
const _: fn(Queue) -> Sink<BoardNews> = Sink::new;
const _: fn(Queue) -> Sink<codenav::News> = Sink::new;
const _: fn(Queue) -> Sink<Event> = Sink::new;
const _: fn(Queue) -> Sink<TermNews> = Sink::new;
const _: fn(Queue) -> Sink<agent::Scan> = Sink::new;
