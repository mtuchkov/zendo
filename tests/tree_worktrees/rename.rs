//! A rename of a document that is open: what the document has follows it to the new name.

use crate::common;

use common::{app, key, repo, typ};
use ratatui::crossterm::event::KeyCode;
use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::time::Instant;
use zendo::core::app::{Focus, Mode, files};
use zendo::core::{app as core_app, docs, fonts, library, writes};
use zendo::runtime::{Driver as App, perform as runtime_perform};

const A: &str = "docs/notes/2026-11-20-a.md";
const Z: &str = "docs/notes/2026-11-20-z.md";

/// The rename of the file tree: the question, the new name, `enter`.
fn rename(a: &mut App, rel: &str, name: &str) {
    a.files(library::Msg::FileAct {
        rel: Some(rel.into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
    for _ in 0..60 {
        key(a, KeyCode::Backspace);
    }
    typ(a, name);
    key(a, KeyCode::Enter);
    a.tick();
}

fn notes(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join("docs/notes"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// FILES-13: a rename while the editor holds the document: the editor follows the
// file, and the next save goes to the file under its new name. No second file comes.
#[tokio::test]
async fn a_rename_while_the_editor_holds_the_document() {
    let root = repo("rename-open", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    a.focus_on(Focus::Note);
    a.step(|app, cmds| files::start_write(app, cmds, false));
    typ(&mut a, "one ");
    a.save();
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    rename(&mut a, A, "2026-11-20-z.md");
    a.focus_on(Focus::Note);
    typ(&mut a, "two ");
    a.save();
    a.tick();
    assert_eq!(
        notes(&root),
        ["2026-11-20-z.md"],
        "one file, under the new name"
    );
    assert!(fs::read_to_string(root.join(Z)).unwrap().contains("two"));
    let _ = fs::remove_dir_all(&root);
}

// FILES-7, NOTE-35: the visit of a document that is renamed while it is open counts for the
// document under its new name; the old name has no facts.
#[tokio::test]
async fn the_visit_of_a_renamed_document_goes_with_it() {
    let root = repo("rename-visit", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    a.focus_on(Focus::Note);
    a.step(|app, cmds| files::start_write(app, cmds, false));
    typ(&mut a, "edit ");
    a.step(files::finish_write);
    a.tick();
    rename(&mut a, A, "2026-11-20-z.md");
    a.look();
    a.tick();
    // The user goes on with another document: the visit ends.
    a.open_file(root.join("no-such-file.md"));
    a.tick();
    assert!(
        !a.state.files.contains_key(A),
        "no facts under the name that is free"
    );
    let facts = a
        .state
        .files
        .get(Z)
        .expect("the facts of the visit under the new name");
    assert!(
        facts.edits >= 1
            && facts
                .seen
                .as_ref()
                .is_some_and(|seen| seen.text.contains("edit")),
        "the edit and the text of the visit"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-13: the runtime does the move and the writes in order on one thread, and the answer of
// the move comes later. An autosave that the core asks for between the move and its answer goes
// to the new name: one file, under the new name.
#[tokio::test]
async fn an_autosave_between_the_move_and_its_answer_goes_to_the_new_name() {
    use ratatui::crossterm::event::{KeyEvent, KeyModifiers};
    use std::time::Duration;
    use zendo::core::app::{Cmd, Msg};
    use zendo::runtime::{
        clock,
        perform::{Context, perform},
    };
    let root = repo("rename-race", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    a.focus_on(Focus::Note);
    a.step(|app, cmds| files::start_write(app, cmds, false));
    typ(&mut a, "one ");
    a.save();
    a.tick();
    typ(&mut a, "two ");
    let start = Instant::now();
    let at = |ms: u64| clock::at(start + Duration::from_millis(ms));
    a.files(library::Msg::FileAct {
        rel: Some(A.into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
    a.commands_of(Msg::Tick, at(0));
    let press = |code| Msg::Key(KeyEvent::new(code, KeyModifiers::NONE));
    let mut commands: Vec<Cmd> = (0..60)
        .flat_map(|_| a.commands_of(press(KeyCode::Backspace), at(1)))
        .collect();
    commands.extend(
        "2026-11-20-z.md"
            .chars()
            .flat_map(|c| a.commands_of(press(KeyCode::Char(c)), at(1))),
    );
    commands.extend(a.commands_of(press(KeyCode::Enter), at(1)));
    let context = Context::new(root.clone());
    // The ordered thread does the move; its answer waits.
    let answers: Vec<Msg> = commands
        .into_iter()
        .filter(|c| matches!(c, Cmd::File(_)))
        .flat_map(|c| perform(c, &context))
        .collect();
    assert!(!answers.is_empty(), "the rename asked for a move");
    // The autosave comes first.
    let saves: Vec<Cmd> = a
        .commands_of(Msg::Tick, at(3000))
        .into_iter()
        .filter(|c| matches!(c, Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { .. }))))
        .collect();
    assert!(!saves.is_empty(), "the autosave");
    let written: Vec<Msg> = saves
        .into_iter()
        .flat_map(|c| perform(c, &context))
        .collect();
    written
        .into_iter()
        .chain(answers)
        .for_each(|msg| drop(a.commands_of(msg, at(3001))));
    let mut notes: Vec<String> = fs::read_dir(root.join("docs/notes"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    notes.sort();
    let text = fs::read_to_string(root.join(Z)).unwrap_or_default();
    let _ = fs::remove_dir_all(&root);
    assert_eq!(notes, ["2026-11-20-z.md"], "one file, under the new name");
    assert!(
        text.contains("one two"),
        "the new name has the text: {text}"
    );
}

// FILES-13: a rename onto a name that a file has is refused: the editor and the open document
// stay on the old name, and the next save goes there. The other file is as it was.
#[tokio::test]
async fn a_refused_rename_leaves_the_editor_on_the_old_name() {
    let root = repo(
        "rename-refused",
        &[(A, "# A\n\nfirst\n"), (Z, "# Z\n\nother\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    a.step(|app, cmds| files::start_write(app, cmds, false));
    typ(&mut a, "one ");
    a.save();
    rename(&mut a, A, "2026-11-20-z.md");
    assert_eq!(
        (a.docs.writer().path(), a.docs.library_view().current),
        (Some(&root.join(A)), Some(&root.join(A))),
        "the editor and the document stay"
    );
    a.focus_on(Focus::Note);
    typ(&mut a, "two ");
    a.save();
    a.tick();
    assert!(
        fs::read_to_string(root.join(A))
            .unwrap()
            .contains("one two")
    );
    assert_eq!(
        fs::read_to_string(root.join(Z)).unwrap(),
        "# Z\n\nother\n",
        "the other file is as it was"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Each command at once, and the messages of their results, until none is left.
fn settle_core(
    a: &mut App,
    first: Vec<core_app::Msg>,
    context: &runtime_perform::Context,
    at: core_app::At,
) {
    let mut inbox: VecDeque<core_app::Msg> = first.into();
    while let Some(msg) = inbox.pop_front() {
        let more = a.commands_of(msg, at);
        inbox.extend(performed(more, context));
    }
}

/// The answers of the commands that reach `perform` in the program: the loop writes the escapes,
/// the bell and the read of the screen to its terminal, and the executor takes a cancel, before
/// `perform`, which refuses them (issue #186).
fn performed(
    commands: Vec<core_app::Cmd>,
    context: &runtime_perform::Context,
) -> Vec<core_app::Msg> {
    use zendo::core::app::Cmd;
    let before = |c: &Cmd| {
        matches!(
            c,
            Cmd::Cancel(..)
                | Cmd::Fonts(fonts::Cmd::Escape(_))
                | Cmd::Attention(_)
                | Cmd::Pointer(_)
        )
    };
    commands
        .into_iter()
        .filter(|c| !before(c))
        .flat_map(|c| runtime_perform::perform(c, context))
        .collect()
}

// FILES-13, WRITE-3: a rename onto a name that a file has, and an autosave between the request
// of the move and its refusal: the text of the editor is saved in the old file, and the other
// file keeps its text.
#[tokio::test]
async fn an_autosave_before_a_refused_rename_keeps_the_text() {
    use ratatui::crossterm::event::{KeyEvent, KeyModifiers};
    use std::time::Duration;
    use zendo::core::app::{Cmd, Msg};
    use zendo::runtime::{
        clock,
        perform::{Context, perform},
    };
    let root = repo(
        "rename-refused-race",
        &[(A, "# A\n\nfirst\n"), (Z, "# Z\n\nother\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    a.step(|app, cmds| files::start_write(app, cmds, false));
    typ(&mut a, "one ");
    a.save();
    a.tick();
    typ(&mut a, "two ");
    let start = Instant::now();
    let at = |ms: u64| clock::at(start + Duration::from_millis(ms));
    let context = Context::new(root.clone());
    a.files(library::Msg::FileAct {
        rel: Some(A.into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
    a.commands_of(Msg::Tick, at(0));
    let press = |code| Msg::Key(KeyEvent::new(code, KeyModifiers::NONE));
    let mut commands: Vec<Cmd> = (0..60)
        .flat_map(|_| a.commands_of(press(KeyCode::Backspace), at(1)))
        .collect();
    commands.extend(
        "2026-11-20-z.md"
            .chars()
            .flat_map(|c| a.commands_of(press(KeyCode::Char(c)), at(1))),
    );
    commands.extend(a.commands_of(press(KeyCode::Enter), at(1)));
    // The refusal of the move waits; the autosave comes first, and runs after the move.
    let mut answers: Vec<Msg> = commands
        .into_iter()
        .filter(|c| matches!(c, Cmd::File(_)))
        .flat_map(|c| perform(c, &context))
        .collect();
    answers.extend(performed(a.commands_of(Msg::Tick, at(3000)), &context));
    settle_core(&mut a, answers, &context, at(3001));
    settle_core(&mut a, vec![press(KeyCode::Esc)], &context, at(3002));
    let (text_a, text_z) = (
        fs::read_to_string(root.join(A)).unwrap_or_default(),
        fs::read_to_string(root.join(Z)).unwrap_or_default(),
    );
    let _ = fs::remove_dir_all(&root);
    assert_eq!(text_z, "# Z\n\nother\n", "the other file keeps its text");
    assert!(
        text_a.contains("one two"),
        "the text of the editor is saved in the old file: {text_a:?}"
    );
}
