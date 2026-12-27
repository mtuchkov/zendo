//! The snapshots of the screen scenarios: their text, their check and their update (EVID-27,
//! EVID-28, EVID-6 of docs/zendo/visual-evidence.md).

use crate::evidence;

use evidence::snapshot::{self, Frame};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use zendo_test_support::test_folder;

/// A folder of the test, empty: an interrupted run left nothing in it.
fn folder(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-snap-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// A frame of 12 × 3 cells with colors, modifiers, a wide character and a cursor.
fn sample() -> Frame {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 3));
    buffer.set_string(
        0,
        0,
        "a │ b",
        Style::new()
            .fg(Color::Rgb(214, 211, 203))
            .bg(Color::Rgb(22, 23, 26)),
    );
    buffer.set_string(
        2,
        1,
        "中文 x",
        Style::new()
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
            .underline_color(Color::Indexed(9)),
    );
    buffer.set_string(
        0,
        2,
        "end  ",
        Style::new().fg(Color::Red).add_modifier(Modifier::REVERSED),
    );
    Frame {
        buffer,
        cursor: Some((4, 2)),
    }
}

// EVID-27, EVID-28: the text of a snapshot reads back as the frames that it holds, with wide
// characters, styles and the cursor, so a picture of it shows the frame.
#[test]
fn a_snapshot_reads_back_as_it_was_written() {
    let frames = vec![
        sample(),
        Frame {
            cursor: None,
            ..sample()
        },
    ];
    let text = snapshot::text(&frames);
    assert_eq!(snapshot::parse(&text).unwrap(), frames, "{text}");
    assert!(
        text.contains("|  中文 x    |"),
        "a wide character hides the cell after it:\n{text}"
    );
}

/// The check of the snapshot `menu` in the folder of `ZENDO_SNAPSHOT_TEST_DIR`, in a child process
/// of `a_changed_frame_fails_its_snapshot`: it reads `ZENDO_UPDATE_SNAPSHOTS` as each scenario does,
/// and a test may not set a variable of its own process.
#[test]
#[ignore = "a_changed_frame_fails_its_snapshot runs it in a child process"]
fn the_snapshot_of_a_child() {
    let dir =
        PathBuf::from(env::var("ZENDO_SNAPSHOT_TEST_DIR").expect("the folder of the parent test"));
    let mut frame = sample();
    if env::var("ZENDO_SNAPSHOT_TEST_CHANGED").is_ok() {
        frame.buffer[(0, 2)].set_symbol("E");
    }
    if let Err(e) = evidence::check_in(&dir, "menu", &[frame], evidence::updating()) {
        panic!("{e}");
    }
}

/// Run `the_snapshot_of_a_child` on `dir`, with a changed cell and with the update when asked: its
/// success and its output.
fn child(dir: &Path, changed: bool, update: bool) -> (bool, String) {
    let mut c = process::Command::new(env::current_exe().unwrap());
    c.args([
        "--ignored",
        "--exact",
        "evidence_snapshot::the_snapshot_of_a_child",
        "--nocapture",
    ])
    .env("ZENDO_SNAPSHOT_TEST_DIR", dir);
    c.env_remove("ZENDO_UPDATE_SNAPSHOTS")
        .env_remove("ZENDO_SNAPSHOT_TEST_CHANGED");
    if changed {
        c.env("ZENDO_SNAPSHOT_TEST_CHANGED", "1");
    }
    if update {
        c.env("ZENDO_UPDATE_SNAPSHOTS", "1");
    }
    let out = c.output().unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

// EVID-27, EVID-28: the frames that the code makes are compared with the snapshot in git; a
// difference fails and names the scenario, unless ZENDO_UPDATE_SNAPSHOTS=1 in the environment
// writes the snapshot. Each run is a child process with its own environment.
#[test]
fn a_changed_frame_fails_its_snapshot() {
    let dir = folder("changed");
    let (ok, out) = child(&dir, false, false);
    assert!(
        !ok && out.contains("menu") && out.contains("no snapshot"),
        "{out}"
    );
    assert!(child(&dir, false, true).0 && dir.join("menu.frames").exists());
    assert!(child(&dir, false, false).0);

    let (ok, out) = child(&dir, true, false);
    assert!(
        !ok && out.contains("the scenario menu") && out.contains("|End  "),
        "{out}"
    );
    assert!(child(&dir, true, true).0);
    assert!(child(&dir, true, false).0);
    let _ = fs::remove_dir_all(&dir);
}

// EVID-6: a snapshot that holds a path of the machine fails, also with the update.
#[test]
fn a_machine_path_fails_also_the_update() {
    let dir = folder("machine");
    let mut frame = sample();
    let temp = env::temp_dir();
    frame.buffer = Buffer::empty(Rect::new(0, 0, 60, 1));
    frame
        .buffer
        .set_string(0, 0, temp.join("x").to_string_lossy(), Style::new());
    let err = evidence::check_in(&dir, "path", &[frame], true).unwrap_err();
    assert!(err.contains("EVID-6"), "{err}");
    assert!(!dir.join("path.frames").exists());
    let _ = fs::remove_dir_all(&dir);
}
