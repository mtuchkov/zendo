//! One frame of the loop, and the cells and elements of the last frame. The loop fills the frame
//! in memory, and the writer of the frames puts it on the terminal on a thread of its own
//! (FRAME-1, FRAME-3).
use super::modes::cursor_shape;
use super::send;
use crate::runtime::platform::frames::{Writer, Written};
use crate::runtime::platform::program::{Program, Told};
use crate::runtime::platform::route::Route;
use crate::runtime::platform::{Executor, budget, clock, digest, frames};
use anyhow::Result;
use ratatui::Terminal;
use ratatui::backend::{Backend, TestBackend};
use ratatui::buffer::Buffer;
use ratatui::layout::Position;
use std::collections::VecDeque;
use std::io::Write;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Why the loop draws: messages changed the model, or an animation needs one more frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Redraw {
    Messages,
    Frame,
}

/// The frame in memory that the loop fills, the writer of the terminal, and what the writer
/// reported; `H` are the elements of a frame that the view of the program names.
pub(super) struct Screen<H> {
    canvas: Terminal<TestBackend>,
    writer: Writer,
    /// The frames that the writer wrote (FRAME-6).
    pub(super) reports: mpsc::UnboundedReceiver<Written>,
    pub(super) writes: Writes<H>,
}

impl<H> Screen<H> {
    /// The screen of `terminal`, whose other bytes go to `out`; the writer holds the terminal as
    /// `hold` says.
    pub(super) fn new<B>(
        terminal: Terminal<B>,
        out: impl Write + Send + 'static,
        hold: frames::Hold,
    ) -> Self
    where
        B: Backend + Send + 'static,
        B::Error: 'static,
    {
        let size = terminal.size().unwrap_or_default();
        let canvas =
            Terminal::new(TestBackend::new(size.width, size.height)).expect("a terminal in memory");
        let (wrote, reports) = mpsc::unbounded_channel();
        let writer = Writer::spawn(
            terminal,
            out,
            (super::Restore::given(), hold),
            move |frame| {
                let _ = wrote.send(frame);
            },
        );
        Self {
            canvas,
            writer,
            reports,
            writes: Writes::default(),
        }
    }

    /// The bytes of the loop for the terminal, between two frames.
    pub(super) fn bytes(&self) -> frames::Bytes {
        self.writer.bytes()
    }

    /// The program ends: the writer writes the last frame within `wait`, and the loop hears of
    /// each write before the telemetry ends; a write that still runs then and is slow is a
    /// record too (FRAME-8), and the digest of the last minute goes out (FRAME-9).
    pub(super) fn finish<P: Program<Hits = H>>(
        &mut self,
        app: &mut P,
        executor: &Executor<P::Route>,
        wait: Duration,
    ) {
        let running = self.writer.finish_within(wait);
        while let Ok(frame) = self.reports.try_recv() {
            written(app, executor, &mut self.writes, frame, chrono::Utc::now());
        }
        if let Some((number, took)) = running {
            slow(executor, &mut self.writes, (number, took), false);
        }
    }
}

/// The writer of the frames takes over the terminal, and the bytes of the loop go to it; the
/// frames that it wrote come back through the receiver (FRAME-1, FRAME-6).
pub(super) fn open_screen<B, H>(
    (term, out, hold): (
        ratatui::Terminal<B>,
        impl Write + Send + 'static,
        frames::Hold,
    ),
) -> Screen<H>
where
    B: Backend + Send + 'static,
    B::Error: 'static,
{
    let screen = Screen::new(term, out, hold);
    super::effects::send_to(screen.bytes());
    screen
}

/// One frame. The loop keeps its cells: the text of a mouse selection is read from them.
pub(super) fn draw<P: Program>(
    screen: &mut Screen<P::Hits>,
    app: &mut P,
    executor: &Executor<P::Route>,
    why: Redraw,
) -> Result<()> {
    // A writer that is gone shows nothing more: the loop ends, and the terminal goes back. Its
    // reports end as its thread ends (S81-12).
    anyhow::ensure!(
        !screen.writer.gone() && !screen.reports.is_closed(),
        "the writer of the frames stopped"
    );
    let (frame, cursor, hits) = frame(&mut screen.canvas, app, executor, why)?;
    let (number, replaced) = screen.writer.show(frame.clone(), cursor, app.frames());
    screen.writes.built(number, replaced, (frame, hits));
    cursor_shape(app.cursor(), &mut screen.bytes());
    Ok(())
}

/// A frame in memory: its cells, its cursor, and its elements `H` for the mouse.
type Filled<H> = (Buffer, Option<Position>, H);

/// The cells of a frame and its elements `H` for the mouse.
type Cells<H> = (Buffer, H);

/// The messages before a frame, and the frame.
fn frame<P: Program>(
    canvas: &mut Terminal<TestBackend>,
    app: &mut P,
    executor: &Executor<P::Route>,
    why: Redraw,
) -> Result<Filled<P::Hits>> {
    // The frame has the size that the model knows: each new size comes as a message (LAYOUT-4).
    let size = app.screen();
    if canvas.backend().buffer().area.as_size() != size {
        canvas.backend_mut().resize(size.width, size.height);
    }
    // After messages, the core lays the rows that the frame shows (MSG-8); a frame of an
    // animation sends no message (VIEW-10).
    if why == Redraw::Messages {
        let msg = app.message(Told::Frame);
        send(app, executor, msg);
    }
    let mut hits = None;
    let decor = P::cache(executor).lock().unwrap();
    // The view fills the buffer of the frame: the cycle ends there (BUDGET-2).
    let started = budget::start();
    let frame = canvas
        .draw(|f| hits = Some(app.view(f, clock::now(), &decor)))?
        .buffer
        .clone();
    executor.viewed((started, budget::end()));
    let hits = hits.ok_or_else(|| anyhow::anyhow!("the draw of the frame ran no view"))?;
    let backend = canvas.backend();
    let cursor = backend.cursor_visible().then(|| backend.cursor_position());
    Ok((frame, cursor, hits))
}

/// A write of a frame slower than this is a record of its own (FRAME-8).
const SLOW_WRITE: Duration = Duration::from_millis(100);
/// At most this many records of slow writes in a second (FRAME-8).
const SLOW_WRITES_A_SECOND: u32 = 10;

/// The writes of frames that the loop heard of: the records of slow writes in this second, the
/// last frame after messages that a write showed, and the frames on their way to the terminal.
pub(super) struct Writes<H> {
    second: Option<Instant>,
    slow: u32,
    drawn: u64,
    on_way: VecDeque<(u64, Cells<H>)>,
}

impl<H> Default for Writes<H> {
    fn default() -> Self {
        Self {
            second: None,
            slow: 0,
            drawn: 0,
            on_way: VecDeque::new(),
        }
    }
}

impl<H> Writes<H> {
    /// The loop built frame `number`; it `replaced` the one before it, which the writer never
    /// writes.
    pub(super) fn built(&mut self, number: u64, replaced: bool, cells: Cells<H>) {
        if replaced {
            self.on_way.pop_back();
        }
        self.on_way.push_back((number, cells));
    }

    /// The writer wrote frame `number`, which shows the frame after messages `shows`: the cells of
    /// the frame, as the frames before it that it never wrote are gone, and what the write tells
    /// the program: the core hears once of each newer frame after messages (FRAME-7); a frame of an
    /// animation shows nothing newer and calls no `update` (VIEW-10).
    fn wrote(&mut self, number: u64, shows: u64) -> (Option<Cells<H>>, Option<Told>) {
        let older = self.on_way.iter().take_while(|(n, _)| *n <= number).count();
        let cells = self
            .on_way
            .drain(..older)
            .find(|(n, _)| *n == number)
            .map(|(_, cells)| cells);
        let told = (shows > self.drawn).then(|| {
            self.drawn = shows;
            Told::Drawn(shows)
        });
        (cells, told)
    }

    /// A frame that the loop built waits for the report of its write: its report still wakes the
    /// loop. A test waits for a loop that has nothing on its way (ASYNC-1).
    #[cfg(any(test, feature = "testing"))]
    pub(super) fn on_way(&self) -> bool {
        !self.on_way.is_empty()
    }
}

/// The writer wrote a frame: the mouse and a selection read the frame that the terminal shows
/// (MOUSE-1, MOUSE-2); the core hears that a result shows (FRAME-7), and a slow write is a record
/// in the telemetry, apart from the budget (FRAME-5, FRAME-8). The write goes into the digest of the
/// minute of `utc`, the clock of the loop (FRAME-9, S81-16).
pub(super) fn written<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    writes: &mut Writes<P::Hits>,
    written: Written,
    utc: chrono::DateTime<chrono::Utc>,
) {
    let (cells, told) = writes.wrote(written.number, written.shows);
    if let Some((frame, hits)) = cells {
        shown().frame = Some(frame);
        app.show(hits);
    }
    if let Some(told) = told {
        let msg = app.message(told);
        send(app, executor, msg);
    }
    // Each write is in the digest of its minute; the digest of the minute before goes to the
    // telemetry (FRAME-5, FRAME-9). A frame that sent nothing to the terminal is no write
    // (FRAME-4).
    if let Some(took) = written.took {
        executor.wrote(digest::minute_of(utc), took);
        slow(executor, writes, (written.number, took), true);
    }
}

/// A write of frame `number` that took `took`, `ended` or still running at the exit: a record
/// when it is slow, at most ten in a second (FRAME-8).
fn slow<R: Route, H>(
    executor: &Executor<R>,
    writes: &mut Writes<H>,
    (number, took): (u64, Duration),
    ended: bool,
) {
    if took <= SLOW_WRITE {
        return;
    }
    let now = Instant::now();
    if writes
        .second
        .is_none_or(|second| now.duration_since(second) >= Duration::from_secs(1))
    {
        (writes.second, writes.slow) = (Some(now), 0);
    }
    if writes.slow < SLOW_WRITES_A_SECOND {
        writes.slow += 1;
        executor.measure(serde_json::json!({ "kind": "slow_frame_write", "frame": number, "micros": u64::try_from(took.as_micros()).unwrap_or(u64::MAX), "ended": ended }));
    }
}

/// What the terminal shows: the cells of the last frame; the program keeps its elements.
#[derive(Default)]
pub(super) struct Shown {
    pub(super) frame: Option<Buffer>,
}

/// The last frame that the loop drew.
pub(super) fn shown() -> MutexGuard<'static, Shown> {
    static SHOWN: LazyLock<Mutex<Shown>> = LazyLock::new(Default::default);
    SHOWN.lock().unwrap()
}

#[cfg(test)]
#[path = "terminal_frame_tests.rs"]
mod tests;
