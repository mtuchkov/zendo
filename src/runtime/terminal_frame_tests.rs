//! What the end of a draw tells the core.
use super::*;

// VIEW-10, RESP-1: the draw after messages tells the core that it ended; one more frame of an
// animation calls no `update`.
#[test]
fn only_a_draw_after_messages_calls_update() {
    assert!(matches!(Redraw::Messages.told(), Some(Msg::Drawn)));
    assert!(Redraw::Frame.told().is_none());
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
    app.agent.threads_mut().entry(&key).push(crate::core::app::Item::Agent("An answer.".into()), at.instant);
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
    let write = |number, millis| crate::runtime::frames::Written { number, tell: false, took: Duration::from_millis(millis) };
    written(&mut app, &executor, &mut writes, write(1, 20));
    (2..14).for_each(|number| written(&mut app, &executor, &mut writes, write(number, 150)));
    let _ = executor.finish(Duration::from_secs(2));
    let records: Vec<serde_json::Value> = crate::telemetry::read(&dir).into_iter().filter(|line| line["kind"] == "slow_frame_write").collect();
    assert_eq!(records.len(), 10, "{records:?}");
    assert_eq!((records[0]["frame"].as_u64(), records[0]["micros"].as_u64()), (Some(2), Some(150_000)));
    let _ = std::fs::remove_dir_all(&dir);
}
