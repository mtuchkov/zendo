//! The frame writer with test terminals, one that blocks its writes.
use super::*;
use ratatui::backend::{ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::layout::{Rect, Size};
use std::sync::mpsc;

fn frame(number: u64, tell: bool) -> Frame {
    Frame { number, buffer: Buffer::empty(Rect::new(0, 0, 1, 1)), cursor: None, tell }
}

#[test]
fn a_new_frame_replaces_the_waiting_one() {
    // FRAME-2, FRAME-3: the slot holds one frame, the newest; it tells the loop when a frame that
    // it replaced would have (FRAME-7).
    let slot = Slot::default();
    assert!(!slot.put(frame(1, true)));
    assert!(slot.put(frame(2, false)));
    slot.put_bytes(b"one");
    slot.put_bytes(b"two");
    let (frame, bytes) = slot.take().expect("the frame");
    assert_eq!(frame.map(|f| (f.number, f.tell)), Some((2, true)));
    assert_eq!(bytes, b"onetwo", "bytes are never replaced");
    slot.close();
    assert!(slot.take().is_none());
}

/// A terminal of the size of `lines` that holds its first write until the test lets it go, and
/// keeps the first line of each frame that it got.
struct Gated {
    inner: TestBackend,
    gate: Arc<(Mutex<(bool, bool)>, Condvar)>,
    got: Arc<Mutex<Vec<String>>>,
}

impl Backend for Gated {
    type Error = <TestBackend as Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(&mut self, content: I) -> Result<(), Self::Error> {
        let (lock, changed) = &*self.gate;
        let mut state = lock.lock().unwrap();
        state.0 = true;
        changed.notify_all();
        drop(changed.wait_while(state, |(_, open)| !*open).unwrap());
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
        let line: String = (0..self.inner.buffer().area.width).map(|x| self.inner.buffer()[(x, 0)].symbol().to_string()).collect();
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
    let backend = Gated { inner: TestBackend::new(2, 1), gate: Arc::clone(&gate), got: Arc::clone(&got) };
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(Terminal::new(backend).unwrap(), std::io::sink(), move |w| { let _ = tell.send(w.number); });
    writer.show(lines("f1"), None, false);
    let (lock, changed) = &*gate;
    drop(changed.wait_while(lock.lock().unwrap(), |(blocked, _)| !*blocked).unwrap());
    let started = Instant::now();
    for text in ["f2", "f3", "f4"] {
        writer.show(lines(text), None, true);
    }
    assert!(started.elapsed() < Duration::from_millis(100), "the loop does not wait for the terminal");
    lock.lock().unwrap().1 = true;
    changed.notify_all();
    writer.finish();
    assert_eq!(*got.lock().unwrap(), ["f1", "f4"]);
    assert_eq!(told.try_iter().collect::<Vec<_>>(), [1, 4], "the writer tells the number of each frame that it wrote");
}

#[test]
fn the_writer_draws_the_frame_and_the_bytes_of_the_loop() {
    // FRAME-1, FRAME-4, FRAME-6: the thread of the writer puts the frame and its cursor on the
    // terminal, then the bytes of the loop; a frame of another size is skipped.
    let (bytes_in, bytes_out) = mpsc::channel::<Vec<u8>>();
    struct Out(mpsc::Sender<Vec<u8>>);
    impl Write for Out {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            drop(self.0.send(bytes.to_vec()));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let (tell, told) = mpsc::channel();
    let mut writer = Writer::spawn(Terminal::new(TestBackend::new(4, 2)).unwrap(), Out(bytes_in), move |w| { let _ = tell.send(w); });
    writer.show(Buffer::with_lines(["abcd", "efgh"]), Some(Position::new(1, 1)), true);
    let first = told.recv_timeout(Duration::from_secs(5)).expect("the first frame");
    assert_eq!((first.number, first.tell), (1, true));
    writer.bytes().write_all(b"\x07").unwrap();
    writer.show(Buffer::with_lines(["xy"]), None, false);
    assert_eq!(bytes_out.recv_timeout(Duration::from_secs(5)).unwrap(), b"\x07");
    assert!(!writer.gone());
    writer.finish();
}
