//! The connection without a process: what it writes into its queue, and the events of the answers
//! (part of NAV-2, NAV-7, LSP-17).

use super::{Cmd, Conn, Encoding, Event, Item, Kind, Path, PathBuf, Value, json};
use crate::core::shared::lsp::client::Answer;
use crate::core::shared::lsp::client::Place;
use crate::lsp::disk::MAX_TEXT;
use crate::lsp::queue::Queue;
use crate::lsp::wire::Frames;
use std::time::Duration;
use std::{fs, iter};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A connection in UTF-8, its queue of frames and its events. The paths of the tests are never on
/// disk.
fn conn() -> (Conn, Queue, UnboundedReceiver<Event>) {
    let queue = Queue::default();
    let (events, rx) = unbounded_channel();
    let mut conn = Conn::new(
        queue.clone(),
        events,
        "rust".into(),
        PathBuf::from("/zendo-conn-test"),
    );
    conn.encoding = Encoding::Utf8;
    (conn, queue, rx)
}

/// The messages that the connection queued so far, taken out of the queue.
fn sent(queue: &mut Queue) -> Vec<Value> {
    let mut cut = Frames::default();
    iter::from_fn(|| queue.try_next()).for_each(|bytes| cut.push(&bytes));
    iter::from_fn(|| cut.next_item())
        .map(Result::unwrap)
        .collect()
}

fn answer(id: u64, path: &str, character: u32) -> Item {
    let range = json!({"start": {"line": 0, "character": character}, "end": {"line": 0, "character": character}});
    Ok(
        json!({"jsonrpc": "2.0", "id": id, "result": {"uri": format!("file://{path}"), "range": range}}),
    )
}

fn ask(ticket: u64, path: &str, column: usize) -> Cmd {
    Cmd::Ask {
        ticket,
        kind: Kind::Definition,
        path: path.into(),
        line: 0,
        column,
    }
}

#[tokio::test]
async fn a_second_ask_with_a_ticket_cancels_the_first() {
    let (mut conn, mut frames, mut events) = conn();
    conn.command(ask(1, "/zendo-conn-test/a.rs", 0))
        .await
        .unwrap();
    assert_eq!(sent(&mut frames).len(), 1, "the first request went out");
    conn.command(ask(1, "/zendo-conn-test/a.rs", 0))
        .await
        .unwrap();
    let got = sent(&mut frames);
    let methods: Vec<&str> = got.iter().map(|m| m["method"].as_str().unwrap()).collect();
    assert_eq!(methods, ["$/cancelRequest", "textDocument/definition"]);
    assert_eq!(
        (&got[0]["params"]["id"], &got[1]["id"]),
        (&json!(1), &json!(2))
    );
    conn.incoming(answer(1, "/zendo-conn-test/b.rs", 0))
        .await
        .unwrap();
    assert!(
        events.try_recv().is_err(),
        "the answer of the first request is dropped"
    );
    conn.incoming(answer(2, "/zendo-conn-test/c.rs", 0))
        .await
        .unwrap();
    let place = Place {
        path: "/zendo-conn-test/c.rs".into(),
        line: 0,
        column: 0,
        text: String::new(),
    };
    assert_eq!(
        events.try_recv().unwrap(),
        Event::Answer {
            ticket: 1,
            answer: Answer::Places(vec![place])
        }
    );
}

// LSP-17: the place in the file of the request counts in its text at the request, also when the
// text changes before the answer comes.
#[tokio::test]
async fn an_answer_counts_in_the_text_of_its_request() {
    let (mut conn, mut frames, mut events) = conn();
    let path = "/zendo-conn-test/a.rs";
    conn.command(Cmd::Open {
        path: path.into(),
        text: "é x\n".into(),
    })
    .await
    .unwrap();
    conn.command(ask(7, path, 2)).await.unwrap();
    conn.command(Cmd::Change {
        path: path.into(),
        text: "x\n".into(),
    })
    .await
    .unwrap();
    let got = sent(&mut frames);
    assert_eq!(
        got[1]["params"]["position"]["character"], 3,
        "char 2 is byte 3"
    );
    conn.incoming(answer(got[1]["id"].as_u64().unwrap(), path, 3))
        .await
        .unwrap();
    let place = Place {
        path: path.into(),
        line: 0,
        column: 2,
        text: "é x".into(),
    };
    assert_eq!(
        events.try_recv().unwrap(),
        Event::Answer {
            ticket: 7,
            answer: Answer::Places(vec![place])
        }
    );
}

#[tokio::test]
async fn a_closed_connection_ends_its_queue() {
    let (mut conn, mut frames, _events) = conn();
    conn.notify("a", json!({})).unwrap();
    conn.close();
    assert!(
        conn.notify("b", json!({})).is_err(),
        "no write after the close"
    );
    assert_eq!(sent(&mut frames).len(), 1);
    assert!(
        frames.next().await.is_none(),
        "the writer sees the end and drops the input of the server"
    );
}

/// The answer of a definition at the byte `character` of the line 0 of `path`, as the only event.
async fn place_of(
    conn: &mut Conn,
    frames: &mut Queue,
    events: &mut UnboundedReceiver<Event>,
    path: &Path,
    character: u32,
) -> Event {
    let ticket = 9;
    conn.command(ask(ticket, "/zendo-conn-test/a.rs", 0))
        .await
        .unwrap();
    let id = sent(frames).last().unwrap()["id"].as_u64().unwrap();
    conn.incoming(answer(id, &path.display().to_string(), character))
        .await
        .unwrap();
    events.try_recv().unwrap()
}

fn units(path: &Path, column: usize, text: &str) -> Event {
    Event::Answer {
        ticket: 9,
        answer: Answer::Places(vec![Place {
            path: path.into(),
            line: 0,
            column,
            text: text.into(),
        }]),
    }
}

// A place in a file that is no regular file, or too large, keeps the column of the server: zendo
// reads no FIFO, which would wait for a writer, and no file over `MAX_TEXT`.
#[tokio::test]
async fn a_fifo_and_a_large_file_give_no_text() {
    let dir = test_folder::temp("zendo-conn-texts");
    fs::create_dir_all(&dir).unwrap();
    let fifo = dir.join("fifo.rs");
    waits::fifo(&fifo);
    let large = dir.join("large.rs");
    fs::write(&large, format!("éx\n{}", "y".repeat(MAX_TEXT as usize))).unwrap();
    let small = dir.join("small.rs");
    fs::write(&small, "éx\n").unwrap();
    let (mut conn, mut frames, mut events) = conn();
    let limit = Duration::from_secs(20);
    let got = time::timeout(
        limit,
        place_of(&mut conn, &mut frames, &mut events, &fifo, 3),
    )
    .await
    .expect("a FIFO does not stop the connection");
    assert_eq!(got, units(&fifo, 3, ""));
    assert_eq!(
        place_of(&mut conn, &mut frames, &mut events, &large, 3).await,
        units(&large, 3, "")
    );
    assert_eq!(
        place_of(&mut conn, &mut frames, &mut events, &small, 3).await,
        units(&small, 2, "éx"),
        "a regular file gives its text"
    );
    assert_eq!(
        place_of(&mut conn, &mut frames, &mut events, &dir, 3).await,
        units(&dir, 3, ""),
        "a folder has no text"
    );
    let request = Cmd::Ask {
        ticket: 10,
        kind: Kind::Definition,
        path: fifo.clone(),
        line: 0,
        column: 1,
    };
    time::timeout(limit, conn.command(request))
        .await
        .expect("a request in a FIFO does not wait")
        .unwrap();
}

/// The method and the text or the version of each message.
fn what(m: &Value) -> String {
    let p = &m["params"];
    let text = p["textDocument"]["text"]
        .as_str()
        .or(p["contentChanges"][0]["text"].as_str())
        .unwrap_or_default();
    format!(
        "{} {} {text}",
        m["method"].as_str().unwrap_or_default(),
        p["textDocument"]["uri"]
            .as_str()
            .unwrap_or_default()
            .trim_start_matches("file:///zendo-conn-test/")
    )
}

// LSP-17: a change of a file that still waits in the queue gives way to the newer change, so a
// server that reads slowly does not make the queue grow with each key; the order of the other
// messages stays.
#[tokio::test]
async fn a_change_that_waits_gives_way_to_the_next() {
    let (mut conn, mut queue, _events) = conn();
    let (a, b) = ("/zendo-conn-test/a.rs", "/zendo-conn-test/b.rs");
    let text = |path: &str, text: &str| (path.into(), text.to_string());
    for (path, t) in [
        text(a, "a1"),
        text(b, "b1"),
        text(a, "a2"),
        text(b, "b2"),
        text(a, "a3"),
    ] {
        conn.command(Cmd::Change { path, text: t }).await.unwrap();
    }
    conn.command(ask(1, a, 0)).await.unwrap();
    conn.command(Cmd::Change {
        path: a.into(),
        text: "a4".into(),
    })
    .await
    .unwrap();
    conn.command(Cmd::Close { path: a.into() }).await.unwrap();
    conn.command(Cmd::Change {
        path: a.into(),
        text: "a5".into(),
    })
    .await
    .unwrap();
    conn.command(Cmd::Change {
        path: a.into(),
        text: "a6".into(),
    })
    .await
    .unwrap();
    let got: Vec<String> = sent(&mut queue).iter().map(what).collect();
    let want = [
        "textDocument/didOpen a.rs a1",
        "textDocument/didOpen b.rs b1",
        "textDocument/didChange a.rs a3",
        "textDocument/didChange b.rs b2",
        "textDocument/definition a.rs ",
        "textDocument/didChange a.rs a4",
        "textDocument/didClose a.rs ",
        "textDocument/didOpen a.rs a5",
        "textDocument/didChange a.rs a6",
    ];
    assert_eq!(got, want);
}

// Part of NAV-7: a request that is cancelled while it waits in the queue leaves it, with no
// `$/cancelRequest`, so the changes around it give way to each other again (LSP-17).
#[tokio::test]
async fn a_cancelled_request_that_waits_never_goes_out() {
    let (mut conn, mut queue, mut events) = conn();
    let a = "/zendo-conn-test/a.rs";
    conn.command(Cmd::Change {
        path: a.into(),
        text: "a1".into(),
    })
    .await
    .unwrap();
    conn.command(Cmd::Change {
        path: a.into(),
        text: "a2".into(),
    })
    .await
    .unwrap();
    conn.command(ask(1, a, 0)).await.unwrap();
    conn.command(Cmd::Cancel { ticket: 1 }).await.unwrap();
    conn.command(Cmd::Change {
        path: a.into(),
        text: "a3".into(),
    })
    .await
    .unwrap();
    let got: Vec<String> = sent(&mut queue).iter().map(what).collect();
    assert_eq!(
        got,
        [
            "textDocument/didOpen a.rs a1",
            "textDocument/didChange a.rs a3"
        ]
    );
    conn.incoming(answer(1, a, 0)).await.unwrap();
    assert!(
        events.try_recv().is_err(),
        "no answer for the cancelled request"
    );
}
