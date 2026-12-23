//! The sink of the answers of one component into the queue of the loop (ADR 0043).
use super::{Owned, Sink};
use crate::core::agent;
use crate::core::agent::terms_io;
use crate::core::agent::{background, board_link};
use crate::core::app::Msg;
use crate::core::app::leaving_group;
use crate::core::codenav::lsp;
use crate::core::docs::library;
use crate::core::docs::{tree, writes};
use crate::core::machine::{syntax_ask, version, watch_limit};
use crate::core::media;
use crate::core::media::music;
use crate::core::screen::{copies, pointer, status};
use crate::core::shared::agent::Event;
use std::path::PathBuf;
use tokio::sync::mpsc::{self, UnboundedSender};

// ADR 0043, COMP-6: a sink takes the answer of its owner only and wraps it once into the message
// of the root; its clones send into the same queue, in the order of the sends.
#[test]
fn a_sink_wraps_the_answer_of_its_owner_once() {
    let (queue, mut loop_end) = mpsc::unbounded_channel();
    let music = Sink::new(&queue);
    let status: Sink<status::Msg> = Sink::new(&queue);
    assert!(music.send(music::Msg::Output(true)));
    assert!(status.clone().send(status::Msg::WatchFailed("why".into())));
    assert!(matches!(
        loop_end.try_recv(),
        Ok(Msg::Sound(media::Msg::Music(music::Msg::Output(true))))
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
    let ended = || writes::News::Ended {
        path: PathBuf::from("a.md"),
        done: 1,
    };
    let screen = || pointer::Msg::ScreenText {
        text: "t".into(),
        chat: false,
    };
    let wrapped = [
        background::Msg::Procs {
            me: 1,
            procs: Vec::new(),
            exist: Vec::new(),
        }
        .wrap(),
        watch_limit::Msg::Heard {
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
                Msg::Leaving(leaving_group::Msg::Background(background::Msg::Procs {
                    me: 1,
                    ..
                })),
                Msg::WatchLimit(watch_limit::Msg::Heard {
                    folders: 1,
                    limit: None
                }),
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

/// The pins of the route of each answer: a sink is built from the queue only (ADR 0043).
type Queue<'a> = &'a UnboundedSender<Msg>;
const _: fn(Queue) -> Sink<library::News> = Sink::new;
const _: fn(Queue) -> Sink<tree::News> = Sink::new;
const _: fn(Queue) -> Sink<board_link::Msg> = Sink::new;
const _: fn(Queue) -> Sink<lsp::News> = Sink::new;
const _: fn(Queue) -> Sink<Event> = Sink::new;
const _: fn(Queue) -> Sink<terms_io::News> = Sink::new;
const _: fn(Queue) -> Sink<agent::Msg> = Sink::new;
