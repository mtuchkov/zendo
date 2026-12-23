//! The open of a large document on a real file, through the commands of the runtime.
use crate::core::app;
use crate::core::app::query;
use crate::core::app::{Focus, Mode, fit, info, write_large};
use crate::core::shared::disk::Source;
use crate::runtime::platform::Driver;
use crate::runtime::platform::clock;
use crate::runtime::platform::machine;
use crate::test_folder;
use crate::text::decor::Highlight;
use ratatui::backend::TestBackend;
use ratatui::buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::{fs, io};

/// The screen of `a`, 100 by 30, as one string.
fn screen(a: &Driver) -> String {
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
    term.draw(|f| drop(fit::draw(a, f, clock::now(), &a.decor().lock().unwrap())))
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
    assert!(write_large::writes(&a), "write mode is on (DOC-32)");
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
    assert!(screen(&a).contains("xlog line 000000") && !query::docs(&a).large().saving());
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
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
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
        query::docs(&a)
            .files()
            .notes()
            .iter()
            .any(|note| note.path == grow),
        "the note stays in the notes"
    );
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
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
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
    // Write mode shows plain rows too (DOC-35, A6W-220): the line under the heading, which the
    // cursor is not on, keeps its marks.
    assert_eq!(
        query::docs(&a).writer().editor().row,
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
const _: fn(&super::Context, Source) -> Option<String> = super::read_text;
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
        FileOp::Delete { path: old.clone() },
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
