//! What the end of a draw tells the program, on the test program (`test_program`): the messages
//! of the frames, the frame of the mouse and the records of the writes (ADR 0049).
use super::{
    Duration, Executor, Redraw, Screen, Terminal, TestBackend, Writes, clock, draw, frame, shown,
    written,
};
use crate::core::shared::At;
use crate::runtime::platform::frames;
use crate::runtime::platform::program::Program;
use crate::runtime::platform::test_program::TestProgram;
use crate::runtime::platform::test_route::{Records, Services, TestRoute};
use ratatui::backend::{Backend, ClearType, WindowSize};
use ratatui::buffer::{self, Buffer, Cell};
use ratatui::layout::{Position, Size};
use std::io;
use std::sync::mpsc::{self as sync_mpsc, Receiver, Sender};
use tokio::sync::mpsc;
use tokio::time;
use zendo_test_support::testing::waits::WITHIN;

type Hits = <TestProgram as Program>::Hits;

/// An executor of the test program with no work.
fn executor() -> Executor<TestRoute> {
    recording().0
}

/// An executor of the test program with no work, and the records that its services take.
fn recording() -> (Executor<TestRoute>, Records) {
    let (results, _answers) = mpsc::unbounded_channel();
    let services = Services::default();
    let records = Records::clone(&services.records);
    let executor = Executor::start_serving(|_, _| Vec::new(), (), results, services);
    (executor, records)
}

/// The records of the kind `kind` of `records`.
fn records(records: &Records, kind: &str) -> Vec<serde_json::Value> {
    let records = records.lock().unwrap();
    records
        .iter()
        .filter(|record| record["kind"] == kind)
        .cloned()
        .collect()
}

// RESP-1, FRAME-7, VIEW-10 (S81-2): a write tells the program the newest frame after messages that
// it shows, once; a write of a frame of an animation that shows nothing newer calls no `update`.
#[test]
fn a_write_tells_the_core_once_of_each_newer_frame() {
    let mut writes = Writes::default();
    let told = |writes: &mut Writes<Hits>, shows| {
        let (_, told) = writes.wrote(0, shows);
        told.map(|told| format!("{told:?}"))
    };
    assert_eq!(told(&mut writes, 0), None, "no frame after messages yet");
    assert_eq!(told(&mut writes, 1), Some("Drawn(1)".into()));
    assert_eq!(
        told(&mut writes, 1),
        None,
        "an animation shows nothing newer"
    );
    assert_eq!(told(&mut writes, 3), Some("Drawn(3)".into()));
}

// MOUSE-1, MOUSE-2 (S81-7): the mouse and a selection read the frame that the terminal shows: a
// frame on its way is not shown yet, and a frame that a newer one replaced is never shown.
#[test]
fn the_mouse_reads_the_frame_that_the_terminal_shows() {
    let mut writes = Writes::default();
    let cells = |text: &str| (Buffer::with_lines([text]), ());
    writes.built(1, false, cells("a"));
    writes.built(2, false, cells("b"));
    writes.built(3, true, cells("c"));
    let shown = |writes: &mut Writes<Hits>, number| {
        let (cells, _) = writes.wrote(number, 0);
        cells.map(|(buffer, ())| text(&buffer))
    };
    assert_eq!(shown(&mut writes, 1), Some("a".into()));
    assert_eq!(
        writes.on_way.len(),
        1,
        "frame 2 was replaced: only frame 3 is on its way"
    );
    assert_eq!(shown(&mut writes, 3), Some("c".into()));
    assert_eq!(shown(&mut writes, 3), None, "shown once");
}

/// The text of the cells of a frame.
fn text(buf: &Buffer) -> String {
    buf.content().iter().map(buffer::Cell::symbol).collect()
}

// MSG-8, VIEW-10 (review W53X-4, W53X-7): before a frame after messages the loop tells the program
// `Frame`, so that it lays what the messages added; the frame of an animation tells nothing.
#[tokio::test]
async fn the_frame_after_messages_lays_its_rows_first() {
    let mut program = TestProgram::default();
    let executor = executor();
    let mut term = Terminal::new(TestBackend::new(20, 5)).expect("a terminal");
    frame(&mut term, &mut program, &executor, Redraw::Frame).expect("a frame");
    assert!(
        program.told.is_empty(),
        "a frame of an animation tells nothing"
    );
    frame(&mut term, &mut program, &executor, Redraw::Messages).expect("a frame");
    assert_eq!(
        program.told,
        ["told:Frame"],
        "the frame after messages tells it"
    );
}

/// A write of a frame of `millis`.
fn write(number: u64, millis: u64) -> frames::Written {
    frames::Written {
        number,
        shows: 0,
        took: Some(Duration::from_millis(millis)),
    }
}

// FRAME-5, FRAME-8, BUDGET-7: a write of a frame slower than 100 ms is a record of the telemetry, at
// most ten in a second; a fast write is none.
#[tokio::test]
async fn a_slow_write_of_a_frame_is_a_record() {
    let mut program = TestProgram::default();
    let (mut executor, kept) = recording();
    let mut writes = Writes::default();
    written(
        &mut program,
        &executor,
        &mut writes,
        write(1, 20),
        chrono::Utc::now(),
    );
    (2..14).for_each(|number| {
        let now = chrono::Utc::now();
        written(
            &mut program,
            &executor,
            &mut writes,
            write(number, 150),
            now,
        )
    });
    let _ = executor.finish(WITHIN);
    let records = records(&kept, "slow_frame_write");
    assert_eq!(records.len(), 10, "{records:?}");
    assert_eq!(
        (records[0]["frame"].as_u64(), records[0]["micros"].as_u64()),
        (Some(2), Some(150_000))
    );
}

// FRAME-4, FRAME-8, FRAME-9 (issue #152): a frame equal to the one on the screen sent nothing to
// the terminal: its report adds no time to the digest of the writes and no record of a slow write,
// and the core still hears of the frame after messages that it shows (FRAME-7).
#[tokio::test]
async fn a_frame_that_sent_nothing_is_no_write() {
    let mut program = TestProgram::default();
    let (mut executor, kept) = recording();
    let mut writes = Writes::default();
    let minute = |m: i64| chrono::DateTime::from_timestamp(m * 60, 0).unwrap();
    written(
        &mut program,
        &executor,
        &mut writes,
        write(1, 150),
        minute(7),
    );
    let still = frames::Written {
        number: 2,
        shows: 2,
        took: None,
    };
    written(&mut program, &executor, &mut writes, still, minute(7));
    written(
        &mut program,
        &executor,
        &mut writes,
        write(3, 20),
        minute(8),
    );
    let _ = executor.finish(WITHIN);
    let slow = records(&kept, "slow_frame_write");
    assert_eq!(slow.len(), 1, "only the write of 150 ms is slow: {slow:?}");
    let digests = records(&kept, "frame_writes");
    assert_eq!(
        digests.first().and_then(|d| d["count"].as_u64()),
        Some(1),
        "minute 7 holds the one write, not the frame that sent nothing: {digests:?}"
    );
    assert_eq!(program.told, ["told:Drawn(2)"], "the core hears of frame 2");
}

// MOUSE-1, MOUSE-2 (S81-7): the write of a frame puts its cells and its elements where the mouse
// and a selection read them. Serial with the tests that write the same frame of the process.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_written_frame_is_the_frame_of_the_mouse() {
    let mut program = TestProgram::default();
    let executor = executor();
    let mut writes = Writes::default();
    let marked = Buffer::with_lines(["S81-7 shown"]);
    writes.built(41, false, (marked.clone(), ()));
    assert_ne!(
        shown().frame.as_ref(),
        Some(&marked),
        "not shown before its write"
    );
    let now = chrono::Utc::now();
    written(&mut program, &executor, &mut writes, write(41, 0), now);
    assert_eq!(shown().frame.as_ref(), Some(&marked));
}

/// A terminal whose write tells `began` that it began, and waits until the test drops `go`.
struct Held(TestBackend, Sender<()>, Receiver<()>);

impl Backend for Held {
    type Error = io::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(&mut self, content: I) -> io::Result<()> {
        let _ = self.1.send(());
        let _ = self.2.recv_timeout(WITHIN * 2);
        self.0.draw(content).map_err(|never| match never {})
    }
    fn hide_cursor(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn show_cursor(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn get_cursor_position(&mut self) -> io::Result<Position> {
        Ok(Position::ORIGIN)
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, _: P) -> io::Result<()> {
        Ok(())
    }
    fn clear(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn clear_region(&mut self, _: ClearType) -> io::Result<()> {
        Ok(())
    }
    fn size(&self) -> io::Result<Size> {
        Ok(Size::new(20, 5))
    }
    fn window_size(&mut self) -> io::Result<WindowSize> {
        Ok(WindowSize {
            columns_rows: Size::new(20, 5),
            pixels: Size::default(),
        })
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// FRAME-8 (S81-6): at the exit the writer ends before the telemetry ends: a slow write that still
// runs is a record, and the end does not wait for it. The write holds until the exit ended, and
// the exit waits 150 ms for it: the write is slow.
#[tokio::test]
async fn a_slow_write_at_the_exit_is_a_record() {
    let mut program = TestProgram::default();
    let (mut executor, kept) = recording();
    let ((began, begins), (go, gate)) = (sync_mpsc::channel(), sync_mpsc::channel());
    let terminal = Terminal::new(Held(TestBackend::new(20, 5), began, gate)).unwrap();
    let mut screen = Screen::new(terminal, io::sink(), frames::Hold::EachFrame);
    draw(&mut screen, &mut program, &executor, Redraw::Messages).expect("a frame");
    begins
        .recv_timeout(WITHIN)
        .expect("the write of the frame begins");
    screen.finish(&mut program, &executor, Duration::from_millis(150));
    drop(go);
    let _ = executor.finish(WITHIN);
    let records = records(&kept, "slow_frame_write");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(
        (records[0]["frame"].as_u64(), records[0]["ended"].as_bool()),
        (Some(1), Some(false)),
        "{records:?}"
    );
    assert!(
        records[0]["micros"]
            .as_u64()
            .is_some_and(|micros| micros >= 150_000),
        "{records:?}"
    );
}

// FRAME-6, FRAME-7 (S81-13): the frame of a draw after messages shows the `Frame` that the same
// draw told: its write names that count, so the actions of its messages end at it.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_frame_shows_the_frame_message_of_its_draw() {
    let mut program = TestProgram::default();
    let executor = executor();
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let mut screen = Screen::new(terminal, io::sink(), frames::Hold::EachFrame);
    for _ in 0..2 {
        draw(&mut screen, &mut program, &executor, Redraw::Messages).expect("a frame");
        let written = time::timeout(WITHIN, screen.reports.recv())
            .await
            .expect("not within WITHIN: the report of the write")
            .expect("a report");
        assert_eq!(
            written.shows,
            program.frames(),
            "the count of the frame messages, this one too"
        );
    }
    assert_eq!(program.frames(), 2);
}

// FRAME-9, FRAME-10 (S81-16): the writes of one minute make one digest of their times: two writes
// in one minute, 20 s apart, are one record with their two times; a write of the next minute is the
// next record. The minute comes from the clock that the loop gives.
#[tokio::test]
async fn the_writes_of_one_minute_are_one_digest_of_their_times() {
    let mut program = TestProgram::default();
    let (mut executor, kept) = recording();
    let mut writes = Writes::default();
    let minute = chrono::DateTime::from_timestamp(1_800_000_000 / 60 * 60 + 10, 0).expect("a time");
    written(&mut program, &executor, &mut writes, write(1, 30), minute);
    let later = minute + chrono::Duration::seconds(20);
    written(&mut program, &executor, &mut writes, write(2, 120), later);
    let next = minute + chrono::Duration::seconds(60);
    written(&mut program, &executor, &mut writes, write(3, 90), next);
    let _ = executor.finish(WITHIN);
    let records = records(&kept, "frame_writes");
    let means = |record: &serde_json::Value| {
        record["centroids"]
            .as_array()
            .map(|cs| {
                cs.iter()
                    .filter_map(|c| c[0].as_f64())
                    .collect::<Vec<f64>>()
            })
            .unwrap_or_default()
    };
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(
        (records[0]["count"].as_u64(), means(&records[0])),
        (Some(2), vec![30_000.0, 120_000.0]),
        "{records:?}"
    );
    assert_eq!(
        (records[1]["count"].as_u64(), means(&records[1])),
        (Some(1), vec![90_000.0]),
        "{records:?}"
    );
}

// The clock of the loop names the time of a message (MSG-3).
const _: fn() -> At = clock::now;
