//! The open of a large document on a real file, through the commands of the runtime, and the wheel
//! over a note in write mode.
use super::super::Driver;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The screen of `a`, 100 by 30, as one string.
fn screen(a: &Driver) -> String {
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    term.draw(|f| drop(crate::core::app::fit::draw(a, f, crate::runtime::clock::now(), &a.decor().lock().unwrap()))).unwrap();
    term.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect()
}

fn key(a: &mut Driver, code: KeyCode) {
    a.send(crate::core::app::Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

/// One notch of the wheel down over the text of the note pane at `at`.
fn wheel_down(a: &mut Driver, at: std::time::Instant) {
    let under = vec![crate::core::app::Under { target: crate::core::app::Target::Region(crate::text::select::Region::Note), x: 5, y: 5, width: 80, height: 28 }];
    a.send_at(crate::core::app::Msg::Pointer(crate::core::app::Pointed { kind: ratatui::crossterm::event::MouseEventKind::ScrollDown, mods: KeyModifiers::NONE, under, moved: (0, 0) }), crate::runtime::clock::at(at));
}

/// A driver of 100 by 30 on the note `grow.md` with the text `text`, in a folder of its own named
/// after `tag`, with the focus on the note; the budget of plain rows is lowered to 64 KiB.
fn on_note(tag: &str, text: &str) -> (Driver, std::path::PathBuf, std::path::PathBuf) {
    let root = crate::test_folder::temp(tag);
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    std::fs::create_dir_all(&notes).unwrap();
    let note = notes.join("grow.md");
    std::fs::write(&note, text).unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: notes.clone(), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 64 << 10;
    a.arrange(|app| app.machine.plain_past = Some(64 << 10));
    a.send(crate::core::app::Msg::Resize { width: 100, height: 30 });
    a.open_file(note.clone());
    a.arrange(|app| app.focus = crate::core::app::Focus::Note);
    (a, root, note)
}

// A6b draft (stage 3a): a file longer than the budget of its windows (lowered to 1 MiB) opens
// from them: no note holds its text, the scan and the reads of the runtime fill the view, End
// shows its last line and Home its first; write mode edits it, and esc saves the edit (A6b
// stage 5b, DOC-32, DOC-31).
#[test]
fn a_large_file_opens_from_its_windows() {
    let root = crate::test_folder::temp("zendo-large-open");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    let path = root.join("big.log");
    let text: String = (0..300_000).map(|n| format!("log line {n:06}\n")).collect();
    std::fs::write(&path, &text).unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 1 << 20;
    a.send(crate::core::app::Msg::Resize { width: 100, height: 30 });
    a.open_file(path.clone());
    a.arrange(|app| app.focus = crate::core::app::Focus::Note);
    assert!(crate::core::app::info::note(&a).is_none() && a.docs.files().body_of(&path).is_none(), "no note holds the text");
    assert!(screen(&a).contains("log line 000000"), "the head shows");
    key(&mut a, KeyCode::End);
    let end = screen(&a);
    assert!(end.contains("log line 299999") && !end.contains("loading"), "the tail shows");
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::Char('i'));
    assert!(crate::core::app::write_large::writes(&a), "write mode is on (DOC-32)");
    key(&mut a, KeyCode::Char('x'));
    assert!(std::fs::read_to_string(&path).unwrap() == text, "the file stays as it is until the save");
    key(&mut a, KeyCode::Esc);
    assert!(std::fs::read_to_string(&path).unwrap() == format!("x{text}"), "the save writes the edit");
    assert!(screen(&a).contains("xlog line 000000") && !a.docs.large().saving());
}

// A6b, A6W-91, FAIL-1: a note that grows past the budget of the windows (lowered to 64 KiB) while
// it is open keeps its mode until it opens again: the screen stays on it in write mode, it stays
// in the notes, and the editor follows the disk as for any change from outside; a key and a save
// then write over the new text, with no conflict and no backup `name~~`.
#[test]
fn a_note_that_grows_past_the_budget_stays_open() {
    let root = crate::test_folder::temp("zendo-large-grow");
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    std::fs::create_dir_all(&notes).unwrap();
    let grow = notes.join("grow.md");
    std::fs::write(notes.join("other.md"), "# Other\n\nsecond\n").unwrap();
    std::fs::write(&grow, "# Grow\n\nfirst\n").unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: notes.clone(), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 64 << 10;
    a.send(crate::core::app::Msg::Resize { width: 100, height: 30 });
    a.open_file(grow.clone());
    a.arrange(|app| app.focus = crate::core::app::Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), crate::core::app::Mode::Write);
    let grown: String = "# Grow\n\nfirst\n".to_string() + &(0..10_000).map(|n| format!("log line {n:06}\n")).collect::<String>();
    std::fs::write(&grow, &grown).unwrap();
    a.look();
    assert_eq!(a.docs.files().current(), Some(&grow), "the screen stays on the note");
    assert!(a.docs.files().notes().iter().any(|note| note.path == grow), "the note stays in the notes");
    assert_eq!(a.docs.writer().mode(), crate::core::app::Mode::Write);
    key(&mut a, KeyCode::Char('Z'));
    a.save();
    let text = std::fs::read_to_string(&grow).unwrap();
    assert!(text.contains('Z') && text.contains("log line 009999"), "the key is saved over the text from outside");
    assert!(!root.join("docs/notes/grow.md~~").exists(), "no backup");
}

// DOC-35, A6W-121, BUDGET-1: an open note that another program makes larger than the budget of the
// windows (lowered to 64 KiB) stays whole and at its place, and shows as plain rows, with no
// markdown: the reload does no formatting work in the size of the file; write mode and the save
// of a key stay as for any note, with no backup `name~~`.
#[test]
fn an_open_note_past_the_budget_shows_plain_rows() {
    let root = crate::test_folder::temp("zendo-large-plain");
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    std::fs::create_dir_all(&notes).unwrap();
    let grow = notes.join("grow.md");
    std::fs::write(&grow, "# Grow\n\nfirst **bold** words\n").unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: notes.clone(), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 64 << 10;
    a.arrange(|app| app.machine.plain_past = Some(64 << 10));
    a.send(crate::core::app::Msg::Resize { width: 100, height: 30 });
    a.open_file(grow.clone());
    a.arrange(|app| app.focus = crate::core::app::Focus::Note);
    assert!(!screen(&a).contains("**bold**"), "a note within the budget shows its markdown");
    let grown: String = "# Grow\n\nfirst **bold** words\n".to_string() + &(0..10_000).map(|n| format!("log line {n:06}\n")).collect::<String>();
    std::fs::write(&grow, &grown).unwrap();
    a.look();
    let shown = screen(&a);
    assert!(shown.contains("**bold**") && shown.contains("# Grow"), "plain rows past the budget");
    assert_eq!(a.docs.files().current(), Some(&grow), "the screen stays on the note");
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), crate::core::app::Mode::Write);
    // Write mode shows plain rows too (DOC-35, A6W-220): the line under the heading, which the
    // cursor is not on, keeps its marks.
    assert_eq!(a.docs.writer().editor().row, 0, "the cursor is on the heading");
    assert!(screen(&a).contains("first **bold** words"), "plain rows in write mode");
    key(&mut a, KeyCode::Char('Z'));
    a.save();
    let text = std::fs::read_to_string(&grow).unwrap();
    assert!(text.contains('Z') && text.contains("log line 009999"), "the key is saved");
    assert!(!root.join("docs/notes/grow.md~~").exists(), "no backup");
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-14, BUDGET-1 (#87): the wheel over the note pane in write mode moves the cursor by the rows
// that the screen shows, as the key down does: a link in a list shows as its label, not as the
// rows of its source.
#[test]
fn the_wheel_in_write_mode_moves_by_the_rows_of_the_screen() {
    let text = format!("# T\n\n- a\n- [l](http://example.com/{})\n- b\n- c\n- d\n- e\n", "p".repeat(400));
    let at_a = |tag: &str| {
        let (mut a, root, _) = on_note(tag, &text);
        key(&mut a, KeyCode::Char('i'));
        while a.docs.writer().editor().row < 2 {
            key(&mut a, KeyCode::Down);
        }
        (a, root)
    };
    let ((mut by_wheel, wheel_root), (mut by_keys, keys_root)) = (at_a("zendo-wheel-rows"), at_a("zendo-wheel-keys"));
    wheel_down(&mut by_wheel, std::time::Instant::now());
    (0..3).for_each(|_| key(&mut by_keys, KeyCode::Down));
    let at = |a: &Driver| (a.docs.writer().editor().row, a.docs.writer().editor().col);
    assert_eq!(at(&by_keys), (5, 0), "three rows down from `a`: the link, `b` and `c`");
    assert_eq!(at(&by_wheel), at(&by_keys), "a notch of the wheel moves three rows of the screen");
    let _ = (std::fs::remove_dir_all(&wheel_root), std::fs::remove_dir_all(&keys_root));
}

// DOC-35, PANES-14, BUDGET-1 (#87): in write mode, the wheel over a note that grew past the budget
// of the windows (lowered to 64 KiB) into one long line moves the cursor down the rows of that
// line, and write mode makes the spans of the rows of the screens around the view and the cursor,
// not of each row of the line: the same work in a line ten times as long.
#[test]
fn the_wheel_over_a_grown_line_does_the_work_of_the_screen() {
    let work = |words: usize| {
        let (mut a, root, note) = on_note(&format!("zendo-wheel-grown-{words}"), "# Grow\n\nfirst\n");
        key(&mut a, KeyCode::Char('i'));
        std::fs::write(&note, format!("# Grow\n\nfirst\n{}\n", "x ".repeat(words))).unwrap();
        a.look();
        // Notches 100 ms apart: each moves three rows, not one as in a fast run (PANES-20).
        let start = std::time::Instant::now();
        (1..=4).for_each(|k| wheel_down(&mut a, start + std::time::Duration::from_millis(100 * k)));
        let spans = crate::core::app::fit::written(&a, crate::core::app::Pass::Front).shown.spans.len();
        let at = (a.docs.writer().editor().row, a.docs.writer().editor().col);
        let _ = std::fs::remove_dir_all(&root);
        (at, spans)
    };
    let (short, long) = (work(40_000), work(400_000));
    assert!(short.0.0 == 3 && short.0.1 > 0, "the cursor is in the long line: {short:?}");
    assert!(short.1 < 200, "the spans of the screens around the view: {short:?}");
    assert_eq!(short, long, "the same work in a line ten times as long");
}
