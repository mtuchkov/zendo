//! The queue of the input of a server (ADR 0037; part of LSP-17).

use super::{Queue, What};
use std::iter;
use std::path::Path;
use tokio::task;

fn texts(queue: &Queue) -> Vec<String> {
    iter::from_fn(|| queue.try_next())
        .map(|b| String::from_utf8(b).unwrap())
        .collect()
}

#[test]
fn a_change_replaces_the_last_waiting_change_of_its_file() {
    let queue = Queue::default();
    let (a, b) = (Some(Path::new("/a")), Some(Path::new("/b")));
    queue.push(a, What::Other, b"open a".to_vec()).unwrap();
    queue.push(a, What::Change, b"change a 1".to_vec()).unwrap();
    queue.push(b, What::Change, b"change b".to_vec()).unwrap();
    queue.push(None, What::Other, b"other".to_vec()).unwrap();
    queue.push(a, What::Change, b"change a 2".to_vec()).unwrap();
    assert_eq!(texts(&queue), ["open a", "change a 2", "change b", "other"]);
    queue.push(a, What::Change, b"change a 3".to_vec()).unwrap();
    assert_eq!(
        texts(&queue),
        ["change a 3"],
        "a change that went out is not replaced"
    );
}

#[test]
fn a_change_after_another_message_of_its_file_waits_behind_it() {
    let queue = Queue::default();
    let a = Some(Path::new("/a"));
    queue.push(a, What::Change, b"change 1".to_vec()).unwrap();
    queue
        .push(a, What::Request(4), b"request".to_vec())
        .unwrap();
    queue.push(a, What::Change, b"change 2".to_vec()).unwrap();
    assert_eq!(texts(&queue), ["change 1", "request", "change 2"]);
}

#[tokio::test]
async fn the_writer_waits_for_frames_and_ends_after_the_close() {
    let queue = Queue::default();
    let reader = queue.clone();
    let got = tokio::spawn(async move {
        let mut out = Vec::new();
        while let Some(bytes) = reader.next().await {
            out.push(bytes);
        }
        out
    });
    queue.push(None, What::Other, b"1".to_vec()).unwrap();
    task::yield_now().await;
    queue.push(None, What::Other, b"2".to_vec()).unwrap();
    queue.close();
    assert!(
        queue.push(None, What::Other, b"3".to_vec()).is_err(),
        "no frame after the close"
    );
    assert_eq!(got.await.unwrap(), [b"1".to_vec(), b"2".to_vec()]);
}

#[test]
fn a_broken_writer_refuses_more_frames() {
    let queue = Queue::default();
    queue.broke();
    assert!(queue.push(None, What::Other, b"x".to_vec()).is_err());
}

#[test]
fn a_cancelled_request_that_waits_leaves_the_queue() {
    let queue = Queue::default();
    let a = Some(Path::new("/a"));
    queue.push(a, What::Change, b"change 1".to_vec()).unwrap();
    queue
        .push(a, What::Request(5), b"request".to_vec())
        .unwrap();
    assert!(queue.remove(5), "the request still waits");
    assert!(!queue.remove(5));
    queue.push(a, What::Change, b"change 2".to_vec()).unwrap();
    assert_eq!(
        texts(&queue),
        ["change 2"],
        "the next change takes the place of the first again"
    );
    queue
        .push(a, What::Request(6), b"request".to_vec())
        .unwrap();
    assert_eq!(texts(&queue), ["request"]);
    assert!(!queue.remove(6), "a request that went out stays sent");
}
