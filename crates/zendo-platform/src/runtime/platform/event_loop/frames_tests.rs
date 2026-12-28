//! The frame writer with test terminals, one that blocks its writes.
use super::{
    Arc, Backend, Buffer, Condvar, Duration, Frame, Given, Hold, Instant, Mutex, Position, Slot,
    Terminal, Write, Writer,
};
use ratatui::backend::{ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::layout::{Rect, Size};
use std::io::ErrorKind;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::{io, mem, panic, thread};
use zendo_test_support::testing::waits::{WITHIN, wait_until};

fn frame(number: u64, shows: u64) -> Frame {
    Frame {
        number,
        buffer: Buffer::empty(Rect::new(0, 0, 1, 1)),
        cursor: None,
        shows,
    }
}

#[test]
fn a_new_frame_replaces_the_waiting_one() {
    // FRAME-2, FRAME-3: the slot holds one frame, the newest, which shows all that the frame that
    // it replaced showed (FRAME-7).
    let slot = Slot::default();
    assert!(!slot.put(frame(1, 1)));
    assert!(slot.put(frame(2, 1)));
    slot.put_bytes(b"one");
    slot.put_bytes(b"two");
    let (frame, bytes) = slot.take().expect("the frame");
    assert_eq!(frame.map(|f| (f.number, f.shows)), Some((2, 1)));
    assert_eq!(bytes, b"onetwo", "bytes are never replaced");
    slot.close();
    assert!(slot.take().is_none());
}

/// A terminal of the size of `lines` that holds its writes until the test lets them go, at most
/// twice `WITHIN`, and keeps the first line of each frame that it got.
struct Gated {
    inner: TestBackend,
    gate: Arc<(Mutex<(bool, bool)>, Condvar)>,
    got: Arc<Mutex<Vec<String>>>,
}

impl Backend for Gated {
    type Error = <TestBackend as Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        content: I,
    ) -> Result<(), Self::Error> {
        let (lock, changed) = &*self.gate;
        let mut state = lock.lock().unwrap();
        state.0 = true;
        changed.notify_all();
        drop(
            changed
                .wait_timeout_while(state, WITHIN * 2, |(_, open)| !*open)
                .unwrap(),
        );
        self.inner.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.inner.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.inner.clear_region(clear_type)
    }
    fn size(&self) -> Result<Size, Self::Error> {
        self.inner.size()
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.inner.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        let line: String = (0..self.inner.buffer().area.width)
            .map(|x| self.inner.buffer()[(x, 0)].symbol().to_string())
            .collect();
        self.got.lock().unwrap().push(line);
        self.inner.flush()
    }
}

fn lines(text: &str) -> Buffer {
    Buffer::with_lines([text])
}

#[test]
fn the_writer_writes_only_the_newest_frame() {
    // FRAME-2: the terminal blocks during the write of frame 1; the loop builds the frames 2, 3
    // and 4; when the terminal goes on, it gets frame 4, and never the frames 2 and 3. The loop
    // does not wait for the terminal (FRAME-1).
    let gate = Arc::new((Mutex::new((false, false)), Condvar::new()));
    let got = Arc::new(Mutex::new(Vec::new()));
    let backend = Gated {
        inner: TestBackend::new(2, 1),
        gate: Arc::clone(&gate),
        got: Arc::clone(&got),
    };
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        io::sink(),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send(w.number);
        },
    );
    writer.show(lines("f1"), None, 1);
    let (lock, changed) = &*gate;
    drop(
        changed
            .wait_while(lock.lock().unwrap(), |(blocked, _)| !*blocked)
            .unwrap(),
    );
    // The shows return while the terminal holds frame 1, which the test lets go only after them:
    // the loop does not wait for the terminal.
    for text in ["f2", "f3", "f4"] {
        writer.show(lines(text), None, 2);
    }
    lock.lock().unwrap().1 = true;
    changed.notify_all();
    writer.finish();
    assert_eq!(*got.lock().unwrap(), ["f1", "f4"]);
    assert_eq!(
        told.try_iter().collect::<Vec<_>>(),
        [1, 4],
        "the writer tells the number of each frame that it wrote"
    );
}

#[test]
fn the_writer_draws_the_frame_and_the_bytes_of_the_loop() {
    // FRAME-1, FRAME-4, FRAME-6: the thread of the writer puts the frame and its cursor on the
    // terminal, then the bytes of the loop; a frame of another size is skipped.
    let (bytes_in, bytes_out) = mpsc::channel::<Vec<u8>>();
    struct Out(mpsc::Sender<Vec<u8>>);
    impl Write for Out {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            drop(self.0.send(bytes.to_vec()));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(TestBackend::new(4, 2)).unwrap(),
        Out(bytes_in),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send(w);
        },
    );
    writer.show(
        Buffer::with_lines(["abcd", "efgh"]),
        Some(Position::new(1, 1)),
        1,
    );
    let first = told.recv_timeout(WITHIN).expect("the first frame");
    assert_eq!((first.number, first.shows), (1, 1));
    writer.bytes().write_all(b"\x07").unwrap();
    writer.show(Buffer::with_lines(["xy"]), None, 1);
    assert_eq!(
        bytes_out
            .recv_timeout(WITHIN)
            .expect("the bytes of the loop"),
        b"\x07"
    );
    assert!(!writer.gone());
    writer.finish();
}

#[test]
fn a_terminal_given_back_gets_no_frame() {
    // FAIL-8: once the terminal goes back, as at a panic of the loop, the writer writes nothing
    // more: no frame lands on the screen of the shell.
    let given = Given::default();
    let got = Arc::new(Mutex::new(Vec::new()));
    let gate = Arc::new((Mutex::new((false, true)), Condvar::new()));
    let backend = Gated {
        inner: TestBackend::new(2, 1),
        gate,
        got: Arc::clone(&got),
    };
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        io::sink(),
        (Arc::clone(&given), Hold::EachFrame),
        |_| {},
    );
    writer.show(lines("f1"), None, 1);
    wait_until("the terminal gets frame 1", || {
        !got.lock().unwrap().is_empty()
    });
    drop(given.give_back(Duration::from_secs(1)));
    writer.show(lines("f2"), None, 2);
    writer.finish();
    assert_eq!(*got.lock().unwrap(), ["f1"]);
}

#[test]
fn a_panic_does_not_wait_for_a_terminal_that_blocks() {
    // FAIL-8: the loop panics while the terminal holds a write; the end of the writer at the
    // panic does not wait for the terminal, so the restore and the exit go on.
    let gate = Arc::new((Mutex::new((false, false)), Condvar::new()));
    let backend = Gated {
        inner: TestBackend::new(2, 1),
        gate: Arc::clone(&gate),
        got: Arc::default(),
    };
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        io::sink(),
        (Given::default(), Hold::EachFrame),
        |_| {},
    );
    writer.show(lines("f1"), None, 1);
    let (lock, changed) = &*gate;
    drop(
        changed
            .wait_while(lock.lock().unwrap(), |(blocked, _)| !*blocked)
            .unwrap(),
    );
    let (ended, end) = mpsc::channel();
    thread::spawn(move || {
        let _ = panic::catch_unwind(AssertUnwindSafe(move || {
            let _writer = writer;
            panic!("a panic of the loop");
        }));
        let _ = ended.send(());
    });
    let waited = end.recv_timeout(WITHIN);
    lock.lock().unwrap().1 = true;
    changed.notify_all();
    assert!(
        waited.is_ok(),
        "the end of the writer at a panic waits for nothing"
    );
}

/// What a terminal of the test got: for each flush, the cells drawn since the last one, the first
/// line and the cursor; and the order of the frames and the bytes.
#[derive(Default)]
struct Got {
    flushes: Vec<(usize, String, Option<Position>)>,
    order: Vec<&'static str>,
}

/// A terminal of 4 by 2 that keeps what it got.
struct Recorder {
    inner: TestBackend,
    drawn: usize,
    got: Arc<Mutex<Got>>,
}

impl Backend for Recorder {
    type Error = <TestBackend as Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        content: I,
    ) -> Result<(), Self::Error> {
        let cells: Vec<(u16, u16, &Cell)> = content.collect();
        self.drawn += cells.len();
        self.inner.draw(cells.into_iter())
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.got.lock().unwrap().order.push("show");
        self.inner.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.inner.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.inner.clear_region(clear_type)
    }
    fn size(&self) -> Result<Size, Self::Error> {
        self.inner.size()
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.inner.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        let line: String = (0..4)
            .map(|x| self.inner.buffer()[(x, 0)].symbol().to_string())
            .collect();
        let cursor = self
            .inner
            .cursor_visible()
            .then(|| self.inner.cursor_position());
        let mut got = self.got.lock().unwrap();
        got.flushes.push((mem::take(&mut self.drawn), line, cursor));
        got.order.push("frame");
        self.inner.flush()
    }
}

/// The bytes between frames, in the order of what the terminal got.
struct Order(Arc<Mutex<Got>>);

impl Write for Order {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().order.push("bytes");
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_terminal_gets_the_cells_and_the_cursor_of_each_frame() {
    // FRAME-1, FRAME-4 (S81-3): the terminal gets the cells and the cursor of the frame, then the
    // bytes of the loop; a frame of another size leaves it as it was, and the writer does not
    // report it (FRAME-7, S81-4); an equal frame sends no cell, only the difference.
    let got = Arc::new(Mutex::new(Got::default()));
    let backend = Recorder {
        inner: TestBackend::new(4, 2),
        drawn: 0,
        got: Arc::clone(&got),
    };
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        Order(Arc::clone(&got)),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send(w.number);
        },
    );
    let wait = |number: u64| assert_eq!(told.recv_timeout(WITHIN).ok(), Some(number));
    writer.show(
        Buffer::with_lines(["abcd", "efgh"]),
        Some(Position::new(1, 1)),
        1,
    );
    writer.bytes().write_all(b"\x07").unwrap();
    wait(1);
    // S81-4: the frame of another size is skipped, and it is not reported as written.
    writer.show(Buffer::with_lines(["xy"]), None, 2);
    wait_until("the writer takes the frame of another size", || {
        writer.slot.lock().frame.is_none()
    });
    let (_, replaced) = writer.show(
        Buffer::with_lines(["abcd", "efgh"]),
        Some(Position::new(1, 1)),
        2,
    );
    assert!(
        !replaced,
        "the writer took the frame of another size before the next one"
    );
    wait(3);
    writer.finish();
    let got = got.lock().unwrap();
    assert_eq!(
        got.flushes.first(),
        Some(&(8, "abcd".to_string(), Some(Position::new(1, 1)))),
        "the cells and the cursor of the frame"
    );
    assert_eq!(
        got.flushes.len(),
        2,
        "the frame of another size is not written: {:?}",
        got.flushes
    );
    assert_eq!(
        got.flushes[1].0, 0,
        "an equal frame sends no cell: {:?}",
        got.flushes
    );
    let order: Vec<&str> = got
        .order
        .iter()
        .copied()
        .filter(|call| *call != "show")
        .collect();
    assert_eq!(
        order[..2],
        ["frame", "bytes"],
        "the bytes come after the frame"
    );
}

#[test]
fn an_equal_frame_sends_nothing_to_the_terminal() {
    // FRAME-4, FRAME-6 (issue #152): a frame with the cells and the cursor of the frame that the
    // terminal shows, as each move of the mouse that changes nothing builds, sends nothing to the
    // terminal: no cell, no cursor, no flush; the writer still tells its number. A new place of the
    // cursor, and a frame after bytes of the loop, which can move the cursor, go to the terminal.
    let got = Arc::new(Mutex::new(Got::default()));
    let backend = Recorder {
        inner: TestBackend::new(4, 2),
        drawn: 0,
        got: Arc::clone(&got),
    };
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        Order(Arc::clone(&got)),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send((w.number, w.took.is_some()));
        },
    );
    // The number of each frame that the writer tells, and whether the terminal got it.
    let wait = |number: u64, sent: bool| {
        assert_eq!(told.recv_timeout(WITHIN).ok(), Some((number, sent)));
    };
    let cells = || Buffer::with_lines(["abcd", "efgh"]);
    writer.show(cells(), Some(Position::new(1, 1)), 1);
    wait(1, true);
    writer.show(cells(), Some(Position::new(1, 1)), 2);
    wait(2, false);
    writer.show(cells(), Some(Position::new(2, 1)), 3);
    wait(3, true);
    writer.bytes().write_all(b"\x07").unwrap();
    wait_until("the terminal gets the bytes of the loop", || {
        got.lock().unwrap().order.contains(&"bytes")
    });
    writer.show(cells(), Some(Position::new(2, 1)), 4);
    wait(4, true);
    writer.finish();
    let got = got.lock().unwrap();
    let cursors: Vec<Option<Position>> = got.flushes.iter().map(|f| f.2).collect();
    assert_eq!(
        cursors,
        [
            Some(Position::new(1, 1)),
            Some(Position::new(2, 1)),
            Some(Position::new(2, 1))
        ],
        "the equal frame 2 is not written; the new cursor of frame 3 and frame 4 after the bytes are: {:?}",
        got.flushes
    );
}

/// A terminal whose writes fail with an error of the kind `kind`; it counts the writes that it
/// got.
struct Fails {
    inner: TestBackend,
    kind: ErrorKind,
    tried: Arc<AtomicUsize>,
}

impl Backend for Fails {
    type Error = io::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        _content: I,
    ) -> io::Result<()> {
        self.tried.fetch_add(1, Ordering::SeqCst);
        Err(self.kind.into())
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
    fn set_cursor_position<P: Into<Position>>(&mut self, _position: P) -> io::Result<()> {
        Ok(())
    }
    fn clear(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn clear_region(&mut self, _clear_type: ClearType) -> io::Result<()> {
        Ok(())
    }
    fn size(&self) -> io::Result<Size> {
        self.inner.size().map_err(|never| match never {})
    }
    fn window_size(&mut self) -> io::Result<WindowSize> {
        self.inner.window_size().map_err(|never| match never {})
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The writer of a terminal whose writes fail with `kind`, after its first frame, the numbers of
/// the frames that it reported, and the count of the writes that the terminal got.
fn failing(kind: ErrorKind) -> (Writer, mpsc::Receiver<u64>, Arc<AtomicUsize>) {
    let (tell, told) = mpsc::channel();
    let tried = Arc::default();
    let terminal = Terminal::new(Fails {
        inner: TestBackend::new(2, 1),
        kind,
        tried: Arc::clone(&tried),
    })
    .unwrap();
    let mut writer = Writer::spawn(
        terminal,
        io::sink(),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send(w.number);
        },
    );
    writer.show(lines("f1"), None, 1);
    (writer, told, tried)
}

#[test]
fn a_terminal_that_fails_ends_the_writer() {
    // S81-5: an error of the terminal, such as a closed pipe, ends the writer: the loop finds it
    // gone and takes the way out; an interrupted write is no failure: the next frame tries again.
    let (broken, told, _) = failing(ErrorKind::BrokenPipe);
    wait_until("a closed terminal ends the writer", || broken.gone());
    assert!(
        told.try_recv().is_err(),
        "a frame that failed is not written"
    );
    let (mut interrupted, told, tried) = failing(ErrorKind::Interrupted);
    wait_until("the terminal gets the write of frame 1", || {
        tried.load(Ordering::SeqCst) >= 1
    });
    interrupted.show(lines("f2"), None, 2);
    wait_until("the writer tries again with frame 2", || {
        tried.load(Ordering::SeqCst) >= 2
    });
    assert!(
        !interrupted.gone(),
        "an interrupted write does not end the writer"
    );
    assert!(
        told.try_recv().is_err(),
        "a frame that was interrupted is not written"
    );
}

#[test]
fn the_end_of_the_writer_names_the_write_that_still_runs() {
    // FRAME-8 (S81-6): at the exit the writer ends within its time: it writes the frame that
    // waits, or names the write that still runs and how long it ran, and the end of the program
    // does not wait for it.
    let gate = Arc::new((Mutex::new((false, false)), Condvar::new()));
    let backend = Gated {
        inner: TestBackend::new(2, 1),
        gate: Arc::clone(&gate),
        got: Arc::default(),
    };
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        io::sink(),
        (Given::default(), Hold::EachFrame),
        |_| {},
    );
    writer.show(lines("f1"), None, 1);
    let (lock, changed) = &*gate;
    drop(
        changed
            .wait_while(lock.lock().unwrap(), |(blocked, _)| !*blocked)
            .unwrap(),
    );
    let (ended, end) = mpsc::channel();
    thread::spawn(move || {
        let running = writer.finish_within(Duration::from_millis(50));
        drop(writer);
        let _ = ended.send(running);
    });
    let running = end.recv_timeout(WITHIN);
    lock.lock().unwrap().1 = true;
    changed.notify_all();
    let running = running.expect("the end does not wait for the terminal");
    // The write began before the end, which waited 50 ms for it: it ran at least that long.
    assert!(
        running.is_some_and(|(number, took)| number == 1 && took >= Duration::from_millis(50)),
        "{running:?}"
    );
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(TestBackend::new(2, 1)).unwrap(),
        io::sink(),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send(w.number);
        },
    );
    writer.show(lines("f1"), None, 1);
    assert_eq!(writer.finish_within(WITHIN), None, "no write runs");
    assert_eq!(
        told.try_iter().collect::<Vec<_>>(),
        [1],
        "the frame that waited is written"
    );
}

/// The calls that a terminal of 4 by 2 got from a writer that wrote one frame with a hidden
/// cursor and then ended, after the terminal went back to the shell when `back`.
fn ended(back: bool) -> Vec<&'static str> {
    let given = Given::default();
    let got = Arc::new(Mutex::new(Got::default()));
    let backend = Recorder {
        inner: TestBackend::new(4, 2),
        drawn: 0,
        got: Arc::clone(&got),
    };
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        io::sink(),
        (Arc::clone(&given), Hold::EachFrame),
        move |w| {
            let _ = tell.send(w.number);
        },
    );
    writer.show(Buffer::with_lines(["abcd", "efgh"]), None, 1);
    assert_eq!(told.recv_timeout(WITHIN).ok(), Some(1));
    if back {
        drop(given.give_back(Duration::from_secs(1)));
    }
    writer.finish();
    mem::take(&mut got.lock().unwrap().order)
}

#[test]
fn the_end_of_a_writer_whose_terminal_went_back_writes_nothing() {
    // FAIL-8 (S81-9): the end of the terminal shows a hidden cursor; once the terminal went back
    // to the shell, the end of the writer writes nothing, and the way back shows the cursor.
    assert_eq!(
        ended(false).last(),
        Some(&"show"),
        "the end of the terminal shows the cursor"
    );
    assert!(!ended(true).contains(&"show"), "nothing after the way back");
}

/// The start of each write of a terminal and the end of its flush, once the flush came.
type Spans = Arc<Mutex<Vec<(Instant, Option<Instant>)>>>;

/// A terminal whose write takes `wait`, with the times of its calls: each `size`, which the writer
/// asks before it starts a write, and the span of each write, from the start of `draw` to the end
/// of `flush`. The start of each write is told on `entered`.
struct Timed {
    inner: TestBackend,
    wait: Duration,
    sizes: Arc<Mutex<Vec<Instant>>>,
    spans: Spans,
    entered: mpsc::Sender<()>,
}

impl Backend for Timed {
    type Error = <TestBackend as Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        content: I,
    ) -> Result<(), Self::Error> {
        self.spans.lock().unwrap().push((Instant::now(), None));
        let _ = self.entered.send(());
        thread::sleep(self.wait);
        self.inner.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.inner.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.inner.clear_region(clear_type)
    }
    fn size(&self) -> Result<Size, Self::Error> {
        self.sizes.lock().unwrap().push(Instant::now());
        self.inner.size()
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.inner.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        let flushed = self.inner.flush();
        if let Some(span) = self.spans.lock().unwrap().last_mut() {
            span.1 = Some(Instant::now());
        }
        flushed
    }
}

#[test]
fn the_time_of_a_write_is_the_write_itself() {
    // FRAME-5, FRAME-9: the time of a write runs from before the terminal gets the frame to after
    // its flush. It holds neither the wait of the frame in the slot (frame 2 waits while frame 1
    // is written) nor the time since the write before (frame 3 comes after a pause). The bounds
    // are times of the same write, so a loaded machine moves them together.
    let (sizes, spans) = (
        Arc::new(Mutex::new(Vec::new())),
        Arc::new(Mutex::new(Vec::new())),
    );
    let (entered, enters) = mpsc::channel();
    let backend = Timed {
        inner: TestBackend::new(2, 1),
        wait: Duration::from_millis(30),
        sizes: Arc::clone(&sizes),
        spans: Arc::clone(&spans),
        entered,
    };
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(
        Terminal::new(backend).unwrap(),
        io::sink(),
        (Given::default(), Hold::EachFrame),
        move |w| {
            let _ = tell.send((w, Instant::now()));
        },
    );
    let wait = Duration::from_secs(30);
    let shown = Instant::now();
    writer.show(lines("f1"), None, 1);
    enters
        .recv_timeout(wait)
        .expect("the write of frame 1 starts");
    writer.show(lines("f2"), None, 2);
    let mut written = vec![
        told.recv_timeout(wait).expect("frame 1"),
        told.recv_timeout(wait).expect("frame 2"),
    ];
    thread::sleep(Duration::from_millis(50));
    writer.show(lines("f3"), None, 3);
    written.push(told.recv_timeout(wait).expect("frame 3"));
    writer.finish();
    assert_eq!(
        written.iter().map(|(w, _)| w.number).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    let (sizes, spans) = (sizes.lock().unwrap(), spans.lock().unwrap());
    let mut after = shown;
    for (k, (w, told)) in written.iter().enumerate() {
        // The first `size` after the write before is the one that the writer asks before it starts.
        let asked = *sizes
            .iter()
            .find(|size| **size >= after)
            .expect("the writer asks the size");
        let (entered, flushed) = spans[k];
        let flushed = flushed.expect("the write ends with a flush");
        let took = w
            .took
            .expect("each frame differs: the terminal gets each one");
        assert!(
            took <= told.duration_since(asked),
            "frame {}: {:?} is longer than the write, {:?}",
            w.number,
            took,
            told.duration_since(asked)
        );
        assert!(
            took >= flushed.duration_since(entered),
            "frame {}: {:?} is shorter than the terminal took, {:?}",
            w.number,
            took,
            flushed.duration_since(entered)
        );
        after = *told;
    }
}
