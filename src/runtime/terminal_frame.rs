//! One frame of the loop, and the cells and elements of the last frame. The loop fills the frame
//! in memory, and the writer of the frames puts it on the terminal on a thread of its own
//! (FRAME-1, FRAME-3).
use super::modes::cursor_shape;
use super::send;
use crate::core::app::{App, Msg, Target};
use crate::runtime::frames::{Writer, Written};
use crate::runtime::{Executor, clock};
use anyhow::Result;
use ratatui::Terminal;
use ratatui::backend::{Backend, TestBackend};
use ratatui::buffer::Buffer;
use ratatui::layout::Position;
use std::time::{Duration, Instant};

/// Why the loop draws: messages changed the model, or an animation needs one more frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Redraw {
    Messages,
    Frame,
}

impl Redraw {
    /// The message that the write of the frame gives the core. The write of a frame after messages
    /// ends the measurements of the actions (RESP-1, FRAME-7); a frame of an animation calls no
    /// `update` (VIEW-10).
    pub(super) fn told(self) -> Option<Msg> {
        (self == Redraw::Messages).then_some(Msg::Drawn)
    }
}

/// The frame in memory that the loop fills, and the writer of the terminal.
pub(super) struct Screen {
    canvas: Terminal<TestBackend>,
    writer: Writer,
}

impl Screen {
    /// The screen of `terminal`; `written` hears of each frame that the writer wrote.
    pub(super) fn new<B: Backend + Send + 'static>(terminal: Terminal<B>, out: impl std::io::Write + Send + 'static, written: impl Fn(Written) + Send + 'static) -> Self {
        let size = terminal.size().unwrap_or_default();
        let canvas = Terminal::new(TestBackend::new(size.width, size.height)).expect("a terminal in memory");
        Self { canvas, writer: Writer::spawn(terminal, out, super::Restore::given(), written) }
    }

    /// The bytes of the loop for the terminal, between two frames.
    pub(super) fn bytes(&self) -> crate::runtime::frames::Bytes {
        self.writer.bytes()
    }
}

/// One frame. The loop keeps its cells: the text of a mouse selection is read from them.
pub(super) fn draw(screen: &mut Screen, app: &mut App, executor: &Executor, why: Redraw) -> Result<()> {
    // A writer that is gone shows nothing more: the loop ends, and the terminal goes back.
    anyhow::ensure!(!screen.writer.gone(), "the writer of the frames stopped");
    let (frame, cursor, hits) = frame(&mut screen.canvas, app, executor, why)?;
    screen.writer.show(frame.clone(), cursor, why.told().is_some());
    let mut shown = shown();
    shown.frame = Some(frame);
    shown.mouse.show(hits);
    drop(shown);
    cursor_shape(app, &mut screen.bytes());
    Ok(())
}

/// A frame in memory: its cells, its cursor, and its elements for the mouse.
type Filled = (Buffer, Option<Position>, Vec<(ratatui::layout::Rect, Target)>);

/// The messages before a frame, and the frame.
fn frame(canvas: &mut Terminal<TestBackend>, app: &mut App, executor: &Executor, why: Redraw) -> Result<Filled> {
    // The frame has the size that the model knows: each new size comes as a message (LAYOUT-4).
    if canvas.backend().buffer().area.as_size() != app.screen {
        canvas.backend_mut().resize(app.screen.width, app.screen.height);
    }
    // After messages, the core lays the rows that the frame shows (MSG-8); a frame of an
    // animation sends no message (VIEW-10).
    if why == Redraw::Messages {
        send(app, executor, Msg::Frame);
    }
    let mut hits = Vec::new();
    let decor = executor.decor().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let frame = canvas.draw(|f| hits = crate::core::app::fit::draw(app, f, clock::now(), &decor))?.buffer.clone();
    let backend = canvas.backend();
    let cursor = backend.cursor_visible().then(|| backend.cursor_position());
    Ok((frame, cursor, hits))
}

/// A write of a frame slower than this is a record of its own (FRAME-8).
const SLOW_WRITE: Duration = Duration::from_millis(100);
/// At most this many records of slow writes in a second (FRAME-8).
const SLOW_WRITES_A_SECOND: u32 = 10;

/// The writes of frames that the loop heard of: the records of slow writes in this second.
#[derive(Default)]
pub(super) struct Writes {
    second: Option<Instant>,
    slow: u32,
}

/// The writer wrote a frame: the core hears that a result shows (FRAME-7), and a slow write is a
/// record in the telemetry, apart from the budget (FRAME-5, FRAME-8).
pub(super) fn written(app: &mut App, executor: &Executor, writes: &mut Writes, written: Written) {
    if let Some(msg) = Redraw::Messages.told().filter(|_| written.tell) {
        send(app, executor, msg);
    }
    if written.took <= SLOW_WRITE {
        return;
    }
    let now = Instant::now();
    if writes.second.is_none_or(|second| now.duration_since(second) >= Duration::from_secs(1)) {
        (writes.second, writes.slow) = (Some(now), 0);
    }
    if writes.slow < SLOW_WRITES_A_SECOND {
        writes.slow += 1;
        executor.measure(serde_json::json!({ "kind": "slow_frame_write", "frame": written.number, "micros": u64::try_from(written.took.as_micros()).unwrap_or(u64::MAX) }));
    }
}

/// What the terminal shows: the cells of the last frame, and its elements for the mouse.
#[derive(Default)]
pub(super) struct Shown {
    pub(super) frame: Option<ratatui::buffer::Buffer>,
    pub(super) mouse: crate::runtime::pointer::Mouse,
}

/// The last frame that the loop drew.
pub(super) fn shown() -> std::sync::MutexGuard<'static, Shown> {
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<Shown>> = std::sync::LazyLock::new(Default::default);
    SHOWN.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
#[path = "terminal_frame_tests.rs"]
mod tests;
