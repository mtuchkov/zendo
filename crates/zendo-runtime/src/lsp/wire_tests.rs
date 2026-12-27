//! The frames of the protocol on the pipes of a language server (part of LSP-1, LSP-4: a broken
//! message does not end the client).

use super::{Frames, Item, MAX_HEADER, frame, pump};
use serde_json::json;
use std::iter;
use tokio::sync::mpsc;

fn all(frames: &mut Frames) -> Vec<Item> {
    iter::from_fn(|| frames.next_item()).collect()
}

#[test]
fn a_frame_holds_the_length_of_its_body() {
    let bytes = frame(&json!({"a": "é"}));
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        "Content-Length: 10\r\n\r\n{\"a\":\"é\"}"
    );
}

#[test]
fn a_frame_comes_whole_from_pieces_of_any_size() {
    let mut bytes = frame(&json!({"id": 1, "result": "漢"}));
    bytes.extend(frame(&json!({"id": 2})));
    for size in [1, 2, 3, 7, 64] {
        let mut frames = Frames::default();
        let mut got = Vec::new();
        for piece in bytes.chunks(size) {
            frames.push(piece);
            got.extend(all(&mut frames));
        }
        assert_eq!(
            got,
            [Ok(json!({"id": 1, "result": "漢"})), Ok(json!({"id": 2}))],
            "pieces of {size} bytes"
        );
    }
}

#[test]
fn other_headers_are_skipped() {
    let mut frames = Frames::default();
    frames.push(
        b"Content-Type: application/vscode-jsonrpc; charset=utf-8\r\ncontent-length: 2\r\n\r\n{}",
    );
    assert_eq!(all(&mut frames), [Ok(json!({}))]);
}

#[test]
fn a_broken_message_is_told_and_the_next_one_comes() {
    let mut frames = Frames::default();
    frames.push(b"Content-Length: 3\r\n\r\n{x}");
    frames.push(b"X-Other: 1\r\n\r\n");
    frames.push(&frame(&json!({"id": 3})));
    let got = all(&mut frames);
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(
        got[0].as_ref().is_err_and(|e| e.contains("no JSON")),
        "{got:?}"
    );
    assert!(
        got[1].as_ref().is_err_and(|e| e.contains("Content-Length")),
        "{got:?}"
    );
    assert_eq!(got[2], Ok(json!({"id": 3})));
}

#[test]
fn a_header_with_no_end_is_dropped() {
    let mut frames = Frames::default();
    frames.push(&vec![b'x'; MAX_HEADER + 1]);
    assert!(matches!(frames.next_item(), Some(Err(_))));
    frames.push(&frame(&json!(1)));
    assert_eq!(frames.next_item(), Some(Ok(json!(1))));
}

#[tokio::test]
async fn the_pump_sends_each_message_and_ends_with_its_input() {
    let mut bytes = frame(&json!({"id": 1}));
    bytes.extend(b"Content-Length: 1\r\n\r\n}");
    bytes.extend(frame(&json!({"id": 2})));
    let (tx, mut rx) = mpsc::unbounded_channel();
    pump(&bytes[..], tx).await;
    let got: Vec<Item> = iter::from_fn(|| rx.try_recv().ok()).collect();
    assert_eq!(got.len(), 3);
    assert_eq!(
        (&got[0], got[1].is_err(), &got[2]),
        (&Ok(json!({"id": 1})), true, &Ok(json!({"id": 2})))
    );
}

#[test]
fn a_log_line_before_a_header_costs_no_frame() {
    let mut frames = Frames::default();
    frames.push(b"a log line of the server\n");
    frames.push(&frame(&json!({"id": 1})));
    frames.push(b"warning: another line\r\n");
    frames.push(&frame(&json!({"id": 2})));
    assert_eq!(
        all(&mut frames),
        [Ok(json!({"id": 1})), Ok(json!({"id": 2}))]
    );
}
