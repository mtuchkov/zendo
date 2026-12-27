//! The sources of the agent that look on a clock, alone.
use super::{BoardEye, scan, watch_board, watch_procs};
use crate::core::agent;
use crate::core::app::Msg;
use crate::core::shared::board::{BoardNews, BoardWatch};
use crate::runtime::platform::sources::Watched;
use crate::runtime::sink::Sink;
use std::fs;
use tokio::sync::mpsc;
use zendo_test_support::test_folder;

// COMP-5, COMP-6, BOARD-1, ADR 0043: the source of the board tells a change of the journal as the
// news of the board, which the sink of the board wraps into the message of the agent group; it is
// quiet while nothing changes.
#[test]
fn the_board_source_tells_the_board_link_through_the_agent_group() {
    let dir = test_folder::temp("zendo-sources-board");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let watch = BoardWatch {
        dir: dir.clone(),
        repo: "repo".into(),
        posts: Vec::new(),
        sessions: Vec::new(),
    };
    let mut eye = BoardEye::default();
    let told = eye.look(&watch).expect("the first look tells the journal");
    assert!(
        matches!(&told, BoardNews::Stirred(alive) if alive.is_empty()),
        "the first look tells the journal: {told:?}"
    );
    assert!(eye.look(&watch).is_none(), "nothing changed: no message");
    let (queue, mut inbox) = mpsc::unbounded_channel();
    Sink::<BoardNews>::new(&queue).send(told);
    let wrapped = inbox.try_recv();
    assert!(matches!(&wrapped, Ok(Msg::Agent(_))), "{wrapped:?}");
}

// ADR 0043, COMP-6: the process tree tells the background processes, the board its link, each
// through the sink of its owner.
const _: fn(Watched<Vec<u32>>, Sink<agent::Scan>) = watch_procs;
const _: fn(Watched<BoardWatch>, Sink<BoardNews>) = watch_board;
const _: fn(&mut BoardEye, &BoardWatch) -> Option<BoardNews> = BoardEye::look;
const _: fn(&[u32]) -> agent::Scan = scan;
