//! The frames of the Language Server Protocol on the pipes of a server (ADR 0037): a header
//! `Content-Length: N`, other headers that zendo skips, an empty line, and `N` bytes of JSON.
//!
//! `Frames` cuts frames out of the bytes as they come, in pieces of any size. A frame whose header
//! or JSON is broken is skipped, and `Frames` tells it as an error; the frames after it still come.
//! A log line that a server writes on its output before a header costs no frame.

use serde_json::Value;
use std::str;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::sync::mpsc::UnboundedSender;

/// The end of the headers of a frame.
const END: &[u8] = b"\r\n\r\n";

/// A header block longer than this, with no end, is no header: `Frames` drops it.
const MAX_HEADER: usize = 64 * 1024;

/// A message, or what broke a frame.
pub type Item = Result<Value, String>;

/// The bytes of the message `message` in a frame.
pub fn frame(message: &Value) -> Vec<u8> {
    let body = message.to_string();
    let mut out = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    out.extend_from_slice(body.as_bytes());
    out
}

/// The frames of a stream of bytes, cut as the bytes come.
#[derive(Default)]
pub struct Frames {
    buf: Vec<u8>,
}

impl Frames {
    /// More bytes of the stream.
    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// The next whole frame; none while its bytes are not all there.
    pub fn next_item(&mut self) -> Option<Item> {
        let Some(head) = self.buf.windows(END.len()).position(|w| w == END) else {
            return (self.buf.len() > MAX_HEADER).then(|| {
                self.buf.clear();
                Err("a header with no end".to_string())
            });
        };
        let start = head + END.len();
        let Some(length) = length(&self.buf[..head]) else {
            self.buf.drain(..start);
            return Some(Err("a header with no Content-Length".to_string()));
        };
        if self.buf.len() < start + length {
            return None;
        }
        let body: Vec<u8> = self.buf.drain(..start + length).skip(start).collect();
        Some(serde_json::from_slice(&body).map_err(|e| format!("a message that is no JSON: {e}")))
    }
}

/// The value of the last header `Content-Length` of a header block, in any case of its name. A
/// log line of the server before the header, out of any frame, is part of the block and costs no
/// frame: the search finds the header after it.
fn length(head: &[u8]) -> Option<usize> {
    const NAME: &[u8] = b"content-length:";
    let lower = head.to_ascii_lowercase();
    let at = lower.windows(NAME.len()).rposition(|w| w == NAME)? + NAME.len();
    let value = head[at..].split(|b| *b == b'\r' || *b == b'\n').next()?;
    str::from_utf8(value).ok()?.trim().parse().ok()
}

/// Reads the frames of `input` until its end, and sends each item to `out`. The end of `input`, or
/// an error of the read, ends the task: the channel closes.
pub async fn pump<R: AsyncRead + Unpin>(mut input: R, out: UnboundedSender<Item>) {
    let mut frames = Frames::default();
    let mut chunk = vec![0u8; 16 * 1024];
    while let Ok(n @ 1..) = input.read(&mut chunk).await {
        frames.push(&chunk[..n]);
        while let Some(item) = frames.next_item() {
            if out.send(item).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
