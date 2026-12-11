//! What the end of a draw tells the core.
use super::*;

// RESP-1, FRAME-7, VIEW-10 (S81-2): a write tells the core the newest frame after messages that it
// shows, once; a write of a frame of an animation that shows nothing newer calls no `update`.
#[test]
fn a_write_tells_the_core_once_of_each_newer_frame() {
    let mut writes = Writes::default();
    let told = |writes: &mut Writes, shows| writes.drawn(shows).map(|msg| format!("{msg:?}"));
    assert_eq!(told(&mut writes, 0), None, "no frame after messages yet");
    assert_eq!(told(&mut writes, 1), Some("Drawn { frame: 1 }".into()));
    assert_eq!(told(&mut writes, 1), None, "an animation shows nothing newer");
    assert_eq!(told(&mut writes, 3), Some("Drawn { frame: 3 }".into()));
}

// MOUSE-1, MOUSE-2 (S81-7): the mouse and a selection read the frame that the terminal shows: a
// frame on its way is not shown yet, and a frame that a newer one replaced is never shown.
#[test]
fn the_mouse_reads_the_frame_that_the_terminal_shows() {
    let mut writes = Writes::default();
    let cells = |text: &str| (ratatui::buffer::Buffer::with_lines([text]), Vec::new());
    writes.built(1, false, cells("a"));
    writes.built(2, false, cells("b"));
    writes.built(3, true, cells("c"));
    let shown = |writes: &mut Writes, number| writes.wrote(number).map(|(buffer, _)| text(&buffer));
    assert_eq!(shown(&mut writes, 1), Some("a".into()));
    assert_eq!(writes.on_way.len(), 1, "frame 2 was replaced: only frame 3 is on its way");
    assert_eq!(shown(&mut writes, 3), Some("c".into()));
    assert_eq!(shown(&mut writes, 3), None, "shown once");
}

/// The text of the cells of a frame.
fn text(buf: &ratatui::buffer::Buffer) -> String {
    buf.content().iter().map(ratatui::buffer::Cell::symbol).collect()
}

// MSG-8, VIEW-10 (review W53X-4, W53X-7): before a frame after messages the loop sends `Frame`, and
// the core lays the item that an event of the agent added with no fit; the frame of an animation
// sends no message, so the item has no rows yet and shows empty.
#[tokio::test]
async fn the_frame_after_messages_lays_its_rows_first() {
    let mut app = crate::core::app::new::tests::app();
    let at = clock::now();
    crate::core::app::step::update(&mut app, Msg::Resize { width: 120, height: 40 }, at);
    crate::core::app::step::run(&mut app, crate::core::app::chat::toggle_chat);
    let key = crate::core::app::info::key(&app);
    app.agent.threads_mut().entry_in_test(&key).push(crate::core::app::Item::Agent("An answer.".into()), at.instant);
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Error { key: Some(key), text: "Oops".into() }), at);
    let (results, _answers) = tokio::sync::mpsc::unbounded_channel();
    let executor = Executor::start_with(|_, _| Vec::new(), crate::runtime::perform::Context::default(), results);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).expect("a terminal");
    let (cells, ..) = frame(&mut term, &mut app, &executor, Redraw::Frame).expect("a frame");
    assert!(text(&cells).contains("An answer.") && !text(&cells).contains("Oops"), "a frame of an animation lays nothing");
    let (cells, ..) = frame(&mut term, &mut app, &executor, Redraw::Messages).expect("a frame");
    assert!(text(&cells).contains("Oops"), "the frame after messages shows the new item");
}

// FRAME-5, FRAME-8, BUDGET-7: a write of a frame slower than 100 ms is a record of the telemetry, at
// most ten in a second; a fast write is none.
#[tokio::test]
async fn a_slow_write_of_a_frame_is_a_record() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-slow-frames-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = crate::core::app::new::tests::app();
    let (results, _answers) = tokio::sync::mpsc::unbounded_channel();
    let mut executor = Executor::start_with(|_, _| Vec::new(), crate::runtime::perform::Context::default(), results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&dir, 5));
    let mut writes = Writes::default();
    let write = |number, millis| crate::runtime::frames::Written { number, shows: 0, took: Duration::from_millis(millis) };
    written(&mut app, &executor, &mut writes, write(1, 20), chrono::Utc::now());
    (2..14).for_each(|number| written(&mut app, &executor, &mut writes, write(number, 150), chrono::Utc::now()));
    let _ = executor.finish(Duration::from_secs(2));
    let slow = |line: &serde_json::Value| line["kind"] == "slow_frame_write";
    let records: Vec<serde_json::Value> = crate::telemetry::read_when(&dir, Duration::from_secs(30), |lines| lines.iter().filter(|line| slow(line)).count() >= 10).into_iter().filter(slow).collect();
    assert_eq!(records.len(), 10, "{records:?}");
    assert_eq!((records[0]["frame"].as_u64(), records[0]["micros"].as_u64()), (Some(2), Some(150_000)));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A terminal whose writes take `0.1`.
struct Slow(ratatui::backend::TestBackend, Duration);

impl ratatui::backend::Backend for Slow {
    type Error = std::convert::Infallible;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>>(&mut self, content: I) -> Result<(), Self::Error> {
        std::thread::sleep(self.1);
        self.0.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.0.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.0.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.0.clear()
    }
    fn clear_region(&mut self, clear_type: ratatui::backend::ClearType) -> Result<(), Self::Error> {
        self.0.clear_region(clear_type)
    }
    fn size(&self) -> Result<ratatui::layout::Size, Self::Error> {
        self.0.size()
    }
    fn window_size(&mut self) -> Result<ratatui::backend::WindowSize, Self::Error> {
        self.0.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        self.0.flush()
    }
}

// MOUSE-1, MOUSE-2 (S81-7): the write of a frame puts its cells and its elements where the mouse
// and a selection read them. Serial with the loops of the tests, which write the same frame of the
// process.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_written_frame_is_the_frame_of_the_mouse() {
    let mut app = crate::core::app::new::tests::app();
    let (results, _answers) = tokio::sync::mpsc::unbounded_channel();
    let executor = Executor::start_with(|_, _| Vec::new(), crate::runtime::perform::Context::default(), results);
    let mut writes = Writes::default();
    let marked = ratatui::buffer::Buffer::with_lines(["S81-7 shown"]);
    writes.built(41, false, (marked.clone(), Vec::new()));
    assert_ne!(shown().frame.as_ref(), Some(&marked), "not shown before its write");
    written(&mut app, &executor, &mut writes, crate::runtime::frames::Written { number: 41, shows: 0, took: Duration::ZERO }, chrono::Utc::now());
    assert_eq!(shown().frame.as_ref(), Some(&marked));
}

// FRAME-8 (S81-6): at the exit the writer ends before the telemetry ends: a slow write that still
// runs is a record, and the end does not wait for it.
#[tokio::test]
async fn a_slow_write_at_the_exit_is_a_record() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-exit-frames-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = crate::core::app::new::tests::app();
    crate::core::app::step::update(&mut app, Msg::Resize { width: 40, height: 10 }, clock::now());
    let (results, _answers) = tokio::sync::mpsc::unbounded_channel();
    let mut executor = Executor::start_with(|_, _| Vec::new(), crate::runtime::perform::Context::default(), results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&dir, 5));
    let mut screen = Screen::new(Terminal::new(Slow(TestBackend::new(40, 10), Duration::from_secs(2))).unwrap(), std::io::sink(), crate::runtime::frames::Hold::EachFrame);
    draw(&mut screen, &mut app, &executor, Redraw::Messages).expect("a frame");
    std::thread::sleep(Duration::from_millis(150));
    let start = Instant::now();
    screen.finish(&mut app, &executor, Duration::from_millis(50));
    assert!(start.elapsed() < Duration::from_secs(1), "the exit does not wait for the terminal: {:?}", start.elapsed());
    let _ = executor.finish(Duration::from_secs(2));
    let slow = |line: &serde_json::Value| line["kind"] == "slow_frame_write";
    let records: Vec<serde_json::Value> = crate::telemetry::read_when(&dir, Duration::from_secs(30), |lines| lines.iter().any(slow)).into_iter().filter(slow).collect();
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!((records[0]["frame"].as_u64(), records[0]["ended"].as_bool()), (Some(1), Some(false)), "{records:?}");
    assert!(records[0]["micros"].as_u64().is_some_and(|micros| micros >= 150_000), "{records:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

// FRAME-6, FRAME-7 (S81-13): the frame of a draw after messages shows the `Msg::Frame` that the
// same draw sent: its write names that count, so the actions of its messages end at it.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_frame_shows_the_frame_message_of_its_draw() {
    let mut app = crate::core::app::new::tests::app();
    crate::core::app::step::update(&mut app, Msg::Resize { width: 40, height: 10 }, clock::now());
    let (results, _answers) = tokio::sync::mpsc::unbounded_channel();
    let executor = Executor::start_with(|_, _| Vec::new(), crate::runtime::perform::Context::default(), results);
    let mut screen = Screen::new(Terminal::new(TestBackend::new(40, 10)).unwrap(), std::io::sink(), crate::runtime::frames::Hold::EachFrame);
    for _ in 0..2 {
        draw(&mut screen, &mut app, &executor, Redraw::Messages).expect("a frame");
        let written = tokio::time::timeout(Duration::from_secs(5), screen.reports.recv()).await.expect("the write").expect("a report");
        assert_eq!(written.shows, crate::core::app::count::frames(&app), "the count of the frame messages, this one too");
    }
    assert_eq!(crate::core::app::count::frames(&app), 2);
}

// FRAME-9, FRAME-10 (S81-16): the writes of one minute make one digest of their times: two writes
// in one minute, 20 s apart, are one record with their two times; a write of the next minute is the
// next record. The minute comes from the clock that the loop gives.
#[tokio::test]
async fn the_writes_of_one_minute_are_one_digest_of_their_times() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-frame-minutes-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = crate::core::app::new::tests::app();
    let (results, _answers) = tokio::sync::mpsc::unbounded_channel();
    let mut executor = Executor::start_with(|_, _| Vec::new(), crate::runtime::perform::Context::default(), results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&dir, 6));
    let mut writes = Writes::default();
    let write = |number, millis| crate::runtime::frames::Written { number, shows: 0, took: Duration::from_millis(millis) };
    let minute = chrono::DateTime::from_timestamp(1_800_000_000 / 60 * 60 + 10, 0).expect("a time");
    written(&mut app, &executor, &mut writes, write(1, 30), minute);
    written(&mut app, &executor, &mut writes, write(2, 120), minute + chrono::Duration::seconds(20));
    written(&mut app, &executor, &mut writes, write(3, 90), minute + chrono::Duration::seconds(60));
    let _ = executor.finish(Duration::from_secs(2));
    let digest = |line: &serde_json::Value| line["kind"] == "frame_writes";
    let records: Vec<serde_json::Value> = crate::telemetry::read_when(&dir, Duration::from_secs(30), |lines| lines.iter().filter(|line| digest(line)).count() >= 2).into_iter().filter(digest).collect();
    let means = |record: &serde_json::Value| record["centroids"].as_array().map(|cs| cs.iter().filter_map(|c| c[0].as_f64()).collect::<Vec<f64>>()).unwrap_or_default();
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!((records[0]["count"].as_u64(), means(&records[0])), (Some(2), vec![30_000.0, 120_000.0]), "{records:?}");
    assert_eq!((records[1]["count"].as_u64(), means(&records[1])), (Some(1), vec![90_000.0]), "{records:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
