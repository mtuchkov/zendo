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
    let (cells, _) = frame(&mut term, &mut app, &executor, Redraw::Frame).expect("a frame");
    assert!(text(&cells).contains("An answer.") && !text(&cells).contains("Oops"), "a frame of an animation lays nothing");
    let (cells, _) = frame(&mut term, &mut app, &executor, Redraw::Messages).expect("a frame");
    assert!(text(&cells).contains("Oops"), "the frame after messages shows the new item");
}
