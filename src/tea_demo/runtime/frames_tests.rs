use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::{Frame, Screen, Slot, Writer};
use crate::tea_demo::runtime::telemetry::Telemetry;

#[test]
fn a_new_frame_replaces_the_waiting_one() {
    // FRAME-2, FRAME-3: the slot holds one frame, the newest.
    let slot = Slot::default();
    let frame = |number| Frame {
        number,
        buffer: Buffer::empty(Rect::new(0, 0, 1, 1)),
    };
    assert!(!slot.put(frame(1)));
    assert!(slot.put(frame(2)));
    assert_eq!(slot.take().map(|f| f.number), Some(2));
    slot.close();
    assert!(slot.take().is_none());
}

#[test]
fn the_writer_draws_the_frame() {
    // FRAME-1, FRAME-4: the thread of the writer puts the frame on the terminal.
    let terminal = Terminal::new(TestBackend::new(4, 2)).unwrap();
    let mut writer = Writer::spawn(terminal, Telemetry::off());
    writer.show(Buffer::with_lines(["abcd", "efgh"]));
    let terminal = writer.finish().expect("the writer ends");
    terminal.backend().assert_buffer_lines(["abcd", "efgh"]);
}
