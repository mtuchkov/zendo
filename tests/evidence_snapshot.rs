//! The snapshots of the screen scenarios: their text, their check and their update (EVID-27,
//! EVID-28, EVID-6 of docs/zendo/visual-evidence.md).

mod evidence;

use evidence::snapshot::{self, Frame};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use std::path::PathBuf;

/// A folder of the test, empty: an interrupted run left nothing in it.
fn folder(name: &str) -> PathBuf {
    let d = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-snap-{name}-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A frame of 12 × 3 cells with colors, modifiers, a wide character and a cursor.
fn sample() -> Frame {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 3));
    buffer.set_string(0, 0, "a │ b", Style::new().fg(Color::Rgb(214, 211, 203)).bg(Color::Rgb(22, 23, 26)));
    buffer.set_string(2, 1, "中文 x", Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED).underline_color(Color::Indexed(9)));
    buffer.set_string(0, 2, "end  ", Style::new().fg(Color::Red).add_modifier(Modifier::REVERSED));
    Frame { buffer, cursor: Some((4, 2)) }
}

#[test]
fn a_snapshot_reads_back_as_it_was_written() {
    let frames = vec![sample(), Frame { cursor: None, ..sample() }];
    let text = snapshot::text(&frames);
    assert_eq!(snapshot::parse(&text).unwrap(), frames, "{text}");
    assert!(text.contains("|  中文 x    |"), "a wide character hides the cell after it:\n{text}");
}

// EVID-27, EVID-28: the frames that the code makes are compared with the snapshot in git; a
// difference fails and names the scenario, unless ZENDO_UPDATE_SNAPSHOTS=1 writes the snapshot.
#[test]
fn a_changed_frame_fails_its_snapshot() {
    let dir = folder("changed");
    let err = evidence::check_in(&dir, "menu", &[sample()], false).unwrap_err();
    assert!(err.contains("menu") && err.contains("no snapshot"), "{err}");
    evidence::check_in(&dir, "menu", &[sample()], true).unwrap();
    evidence::check_in(&dir, "menu", &[sample()], false).unwrap();

    let mut changed = sample();
    changed.buffer[(0, 2)].set_symbol("E");
    let err = evidence::check_in(&dir, "menu", &[changed.clone()], false).unwrap_err();
    assert!(err.contains("the scenario menu") && err.contains("|End  "), "{err}");
    evidence::check_in(&dir, "menu", &[changed.clone()], true).unwrap();
    evidence::check_in(&dir, "menu", &[changed], false).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

// EVID-6: a snapshot that holds a path of the machine fails, also with the update.
#[test]
fn a_machine_path_fails_also_the_update() {
    let dir = folder("machine");
    let mut frame = sample();
    let temp = std::env::temp_dir();
    frame.buffer = Buffer::empty(Rect::new(0, 0, 60, 1));
    frame.buffer.set_string(0, 0, temp.join("x").to_string_lossy(), Style::new());
    let err = evidence::check_in(&dir, "path", &[frame], true).unwrap_err();
    assert!(err.contains("EVID-6"), "{err}");
    assert!(!dir.join("path.frames").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
