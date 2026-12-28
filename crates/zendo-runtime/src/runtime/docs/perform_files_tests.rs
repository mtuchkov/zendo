//! The open of a large document on a real file, through the commands of the runtime, and the wheel
//! over a note in write mode.
use crate::core::app;
use crate::core::app::query;
use crate::core::app::{Focus, info, testing};
use crate::core::shared::disk::Source;
use crate::core::shared::tree;
use crate::core::ui;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::keys::{MouseButton, MouseEventKind};
use crate::runtime::Driver;
use crate::runtime::platform::clock;
use crate::runtime::terminal::machine;
use crate::text::decor::Highlight;
use crate::text::select::Region;
use ratatui::backend::TestBackend;
use ratatui::buffer;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, io};
use zendo_test_support::test_folder;

/// The screen of `a`, 100 by 30, as one string.
fn screen(a: &Driver) -> String {
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
    term.draw(|f| {
        drop(ui::draw_screen(
            f,
            a,
            clock::now(),
            &a.decor().lock().unwrap(),
        ))
    })
    .unwrap();
    term.backend()
        .buffer()
        .content()
        .iter()
        .map(buffer::Cell::symbol)
        .collect()
}

fn key(a: &mut Driver, code: KeyCode) {
    a.send(app::Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

/// One notch of the wheel down over the text of the note pane at `at`.
fn wheel_down(a: &mut Driver, at: Instant) {
    let under = vec![app::Under {
        target: app::Target::Region(Region::Note),
        x: 5,
        y: 5,
        width: 80,
        height: 28,
    }];
    let pointed = app::Pointed {
        kind: MouseEventKind::ScrollDown,
        mods: KeyModifiers::NONE,
        under,
        moved: (0, 0),
    };
    a.send_at(app::Msg::Pointer(pointed), clock::at(at));
}

/// The notes that the Notes view of the tree lists, after a click on its name in the strip of the
/// tree, as the screen draws them (FILES-69, FILES-73).
fn notes_listed(a: &mut Driver, root: &Path) -> Vec<PathBuf> {
    if !a.screen().visible().contains(&Focus::Tree) {
        a.toggle_tree();
    }
    let under = vec![app::Under {
        target: app::Target::TreeView(tree::View::Notes),
        x: 1,
        y: 0,
        width: 7,
        height: 1,
    }];
    let pointed = app::Pointed {
        kind: MouseEventKind::Down(MouseButton::Left),
        mods: KeyModifiers::NONE,
        under,
        moved: (0, 0),
    };
    a.send(app::Msg::Pointer(pointed));
    let view = query::docs(a).tree_view();
    assert_eq!(view.view, tree::View::Notes, "the Notes view shows");
    let files = view.rows.iter().filter(|row| row.kind == tree::Kind::File);
    files.map(|row| root.join(&row.rel)).collect()
}

/// A driver of 100 by 30 on the note `grow.md` with the text `text`, in a folder of its own named
/// after `tag`, with the focus on the note; the budget of plain rows is lowered to 64 KiB.
fn on_note(tag: &str, text: &str) -> (Driver, PathBuf, PathBuf) {
    let root = test_folder::temp(tag);
    let _ = fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let note = notes.join("grow.md");
    fs::write(&note, text).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: notes.clone(),
        agent: "true".into(),
        agent_env: Default::default(),
        offline: true,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    };
    let small = app::Machine {
        plain_past: Some(64 << 10),
        ..machine()
    };
    let mut a = Driver::on_machine(config, small).unwrap();
    a.context.large = 64 << 10;
    a.send(app::Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(note.clone());
    a.focus_on(Focus::Note);
    (a, root, note)
}

/// The row and the column of the cursor of write mode.
fn cursor(a: &Driver) -> (usize, usize) {
    query::docs(a).edit_cursor()
}

// A6b draft (stage 3a): a file longer than the budget of its windows (lowered to 1 MiB) opens
// from them: no note holds its text, the scan and the reads of the runtime fill the view, End
// shows its last line and Home its first; write mode edits it, and esc saves the edit (A6b
// stage 5b, DOC-32, DOC-31).
#[test]
fn a_large_file_opens_from_its_windows() {
    let root = test_folder::temp("zendo-large-open");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let path = root.join("big.log");
    let text: String = (0..300_000).map(|n| format!("log line {n:06}\n")).collect();
    fs::write(&path, &text).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        agent_env: Default::default(),
        offline: true,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 1 << 20;
    a.send(app::Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(path.clone());
    a.focus_on(Focus::Note);
    assert!(
        info::note_facts(&a).is_none() && query::docs(&a).body_of(&path).is_none(),
        "no note holds the text"
    );
    assert!(screen(&a).contains("log line 000000"), "the head shows");
    key(&mut a, KeyCode::End);
    let end = screen(&a);
    assert!(
        end.contains("log line 299999") && !end.contains("loading"),
        "the tail shows"
    );
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::Char('i'));
    assert!(query::docs(&a).large_writes(), "write mode is on (DOC-32)");
    key(&mut a, KeyCode::Char('x'));
    assert!(
        fs::read_to_string(&path).unwrap() == text,
        "the file stays as it is until the save"
    );
    key(&mut a, KeyCode::Esc);
    assert!(
        fs::read_to_string(&path).unwrap() == format!("x{text}"),
        "the save writes the edit"
    );
    assert!(screen(&a).contains("xlog line 000000") && !query::docs(&a).large_saving());
}

// A6b, A6W-91, FAIL-1: a note that grows past the budget of the windows (lowered to 64 KiB) while
// it is open keeps its mode until it opens again: the screen stays on it in write mode, it stays
// in the notes, and the editor follows the disk as for any change from outside; a key and a save
// then write over the new text, with no conflict and no backup `name~~`.
#[test]
fn a_note_that_grows_past_the_budget_stays_open() {
    let root = test_folder::temp("zendo-large-grow");
    let _ = fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let grow = notes.join("grow.md");
    fs::write(notes.join("other.md"), "# Other\n\nsecond\n").unwrap();
    fs::write(&grow, "# Grow\n\nfirst\n").unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: notes.clone(),
        agent: "true".into(),
        agent_env: Default::default(),
        offline: true,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 64 << 10;
    a.send(app::Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(grow.clone());
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert!(query::docs(&a).writing(), "write mode");
    let grown: String = "# Grow\n\nfirst\n".to_string()
        + &(0..10_000)
            .map(|n| format!("log line {n:06}\n"))
            .collect::<String>();
    fs::write(&grow, &grown).unwrap();
    a.look();
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&grow),
        "the screen stays on the note"
    );
    assert!(
        notes_listed(&mut a, &root).contains(&grow),
        "the note stays in the notes"
    );
    a.focus_on(Focus::Note);
    assert!(query::docs(&a).writing(), "write mode");
    key(&mut a, KeyCode::Char('Z'));
    a.save();
    let text = fs::read_to_string(&grow).unwrap();
    assert!(
        text.contains('Z') && text.contains("log line 009999"),
        "the key is saved over the text from outside"
    );
    assert!(!root.join("docs/notes/grow.md~~").exists(), "no backup");
}

// DOC-35, A6W-121, BUDGET-1: an open note that another program makes larger than the budget of the
// windows (lowered to 64 KiB) stays whole and at its place, and shows as plain rows, with no
// markdown: the reload does no formatting work in the size of the file; write mode and the save
// of a key stay as for any note, with no backup `name~~`.
#[test]
fn an_open_note_past_the_budget_shows_plain_rows() {
    let root = test_folder::temp("zendo-large-plain");
    let _ = fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let grow = notes.join("grow.md");
    fs::write(&grow, "# Grow\n\nfirst **bold** words\n").unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: notes.clone(),
        agent: "true".into(),
        agent_env: Default::default(),
        offline: true,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    };
    // The note shows as plain rows past 64 KiB, in place of the budget of the windows.
    let small = app::Machine {
        plain_past: Some(64 << 10),
        ..machine()
    };
    let mut a = Driver::on_machine(config, small).unwrap();
    a.context.large = 64 << 10;
    a.send(app::Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(grow.clone());
    a.focus_on(Focus::Note);
    assert!(
        !screen(&a).contains("**bold**"),
        "a note within the budget shows its markdown"
    );
    let grown: String = "# Grow\n\nfirst **bold** words\n".to_string()
        + &(0..10_000)
            .map(|n| format!("log line {n:06}\n"))
            .collect::<String>();
    fs::write(&grow, &grown).unwrap();
    a.look();
    let shown = screen(&a);
    assert!(
        shown.contains("**bold**") && shown.contains("# Grow"),
        "plain rows past the budget"
    );
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&grow),
        "the screen stays on the note"
    );
    key(&mut a, KeyCode::Char('i'));
    assert!(query::docs(&a).writing(), "write mode");
    // Write mode shows plain rows too (DOC-35, A6W-220): the line under the heading, which the
    // cursor is not on, keeps its marks.
    assert_eq!(
        query::docs(&a).edit_cursor().0,
        0,
        "the cursor is on the heading"
    );
    assert!(
        screen(&a).contains("first **bold** words"),
        "plain rows in write mode"
    );
    key(&mut a, KeyCode::Char('Z'));
    a.save();
    let text = fs::read_to_string(&grow).unwrap();
    assert!(
        text.contains('Z') && text.contains("log line 009999"),
        "the key is saved"
    );
    assert!(!root.join("docs/notes/grow.md~~").exists(), "no backup");
    let _ = fs::remove_dir_all(&root);
}

// ADR 0043, COMP-6: a read and a highlight are commands of the root; they answer with the data of
// its message, which the arm of `perform` builds: the text of the read, and the number of runs
// that filled the cache with something new.
const _: fn(&super::Context, Source) -> Option<String> = super::super::perform_reads::read_text;
const _: fn(&super::Context, Highlight) -> usize = super::super::perform_view::highlight;

// FAIL-9 (ADR 0044): while zendo ends by a panic, the delete, the move, the new file and the new
// folder of the tree change nothing: each answers the error of the stop.
#[test]
fn no_file_operation_starts_once_zendo_ends_by_a_panic() {
    use crate::core::app::{FileOp, Refusal};
    let dir = test_folder::temp("zendo-file-op-stopped");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let (old, locks) = (dir.join("a.md"), dir.join("locks"));
    fs::write(&old, "kept").unwrap();
    let ops = [
        FileOp::Delete {
            path: old.clone(),
            trash: None,
        },
        FileOp::Move {
            old: old.clone(),
            target: dir.join("b.md"),
            done: None,
        },
        FileOp::Make {
            path: dir.join("c.md"),
            title: None,
            template: None,
        },
        FileOp::MakeFolder {
            path: dir.join("d"),
        },
    ];
    for op in &ops {
        let stopped = Err(io::Error::other("no write starts"));
        let refused = super::file_op_when(stopped, &locks, op);
        assert!(
            matches!(&refused, Err(Refusal::Failed(why)) if why == "no write starts"),
            "{op:?}: {refused:?}"
        );
    }
    let names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(names, ["a.md"], "an operation changed the folder");
    assert_eq!(fs::read_to_string(&old).unwrap(), "kept");
    assert!(
        super::file_op_when(Ok(()), &locks, &ops[0]).is_ok(),
        "with no stop the delete runs"
    );
    let _ = fs::remove_dir_all(dir);
}

// PANES-14, BUDGET-1 (#87): the wheel over the note pane in write mode moves the cursor by the rows
// that the screen shows, as the key down does: a link in a list shows as its label, not as the
// rows of its source.
#[test]
fn the_wheel_in_write_mode_moves_by_the_rows_of_the_screen() {
    let text = format!(
        "# T\n\n- a\n- [l](http://example.com/{})\n- b\n- c\n- d\n- e\n",
        "p".repeat(400)
    );
    let at_a = |tag: &str| {
        let (mut a, root, _) = on_note(tag, &text);
        key(&mut a, KeyCode::Char('i'));
        while cursor(&a).0 < 2 {
            key(&mut a, KeyCode::Down);
        }
        (a, root)
    };
    let (mut by_wheel, wheel_root) = at_a("zendo-wheel-rows");
    let (mut by_keys, keys_root) = at_a("zendo-wheel-keys");
    wheel_down(&mut by_wheel, Instant::now());
    (0..3).for_each(|_| key(&mut by_keys, KeyCode::Down));
    assert_eq!(
        cursor(&by_keys),
        (5, 0),
        "three rows down from `a`: the link, `b` and `c`"
    );
    assert_eq!(
        cursor(&by_wheel),
        cursor(&by_keys),
        "a notch of the wheel moves three rows of the screen"
    );
    let _ = (
        fs::remove_dir_all(&wheel_root),
        fs::remove_dir_all(&keys_root),
    );
}

// DOC-35, PANES-14, BUDGET-1 (#87): in write mode, the wheel over a note that grew past the budget
// of the windows (lowered to 64 KiB) into one long line moves the cursor down the rows of that
// line, and write mode makes the spans of the rows of the screens around the view and the cursor,
// not of each row of the line: the same work in a line ten times as long.
#[test]
fn the_wheel_over_a_grown_line_does_the_work_of_the_screen() {
    let work = |words: usize| {
        let tag = format!("zendo-wheel-grown-{words}");
        let (mut a, root, note) = on_note(&tag, "# Grow\n\nfirst\n");
        key(&mut a, KeyCode::Char('i'));
        fs::write(&note, format!("# Grow\n\nfirst\n{}\n", "x ".repeat(words))).unwrap();
        a.look();
        // Notches 100 ms apart: each moves three rows, not one as in a fast run (PANES-20).
        let start = Instant::now();
        (1..=4).for_each(|k| wheel_down(&mut a, start + Duration::from_millis(100 * k)));
        let spans = testing::written(&a, app::Pass::Front).rows.spans.len();
        let at = cursor(&a);
        let _ = fs::remove_dir_all(&root);
        (at, spans)
    };
    let (short, long) = (work(40_000), work(400_000));
    assert!(
        short.0.0 == 3 && short.0.1 > 0,
        "the cursor is in the long line: {short:?}"
    );
    assert!(
        short.1 < 200,
        "the spans of the screens around the view: {short:?}"
    );
    assert_eq!(short, long, "the same work in a line ten times as long");
}

// PANES-14, NOTE-32, BUDGET-1 (#87): the spans of write mode are one run of rows only within a
// screen of the cursor. On a screen of fewer rows than a notch of the wheel moves, a notch lands
// where as many key presses land, not at the end of the kept rows.
#[test]
fn a_notch_on_a_screen_lower_than_a_notch_lands_where_the_keys_land() {
    let items: String = (0..200).map(|n| format!("- item {n:03}\n")).collect();
    let text = format!("# T\n\n{items}");
    let small = |tag: &str| {
        let (mut a, root, _) = on_note(tag, &text);
        a.send(app::Msg::Resize {
            width: 100,
            height: 6,
        });
        key(&mut a, KeyCode::Char('i'));
        (0..20).for_each(|_| key(&mut a, KeyCode::Down));
        (a, root)
    };
    let (mut by_wheel, wheel_root) = small("zendo-notch-low-wheel");
    let (mut by_keys, keys_root) = small("zendo-notch-low-keys");
    let rows = usize::from(testing::written(&by_wheel, app::Pass::Front).col.height);
    assert!(rows < 3, "the screen has fewer rows than a notch: {rows}");
    wheel_down(&mut by_wheel, Instant::now());
    (0..3).for_each(|_| key(&mut by_keys, KeyCode::Down));
    assert_eq!(
        cursor(&by_wheel),
        cursor(&by_keys),
        "a notch moves three rows"
    );
    let _ = (
        fs::remove_dir_all(&wheel_root),
        fs::remove_dir_all(&keys_root),
    );
}
