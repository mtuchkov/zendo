//! Seam 3 of the flows between the subsystems: the agent works on a document, here its title and
//! front matter after write mode (`work_meta`), while the user is back in write mode. The answer
//! comes from the mock agent, the way of the program.
use crate::common;
use common::{draw, key, repo, typ, until};
use ratatui::crossterm::event::KeyCode;
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode};
use zendo::core::docs::editor;
use zendo::runtime::platform::Driver as App;

const DOC: &str = "docs/design.md";

fn text(a: &App) -> String {
    query::docs(a).writer().editor().text()
}

fn disk(root: &Path) -> String {
    fs::read_to_string(root.join(DOC)).unwrap()
}

/// A document outside the notes folder with no title and no front matter, open; an answer of the
/// mock agent waits until the test makes the file of the second value.
fn gated(name: &str) -> (PathBuf, PathBuf, App) {
    let root = repo(name, &[(DOC, "The design.\n")]);
    let go = root.join("go");
    let mut cfg = common::config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_EDIT_UNTIL".into(), go.display().to_string());
    let mut a = App::new(cfg).unwrap();
    // The clock of the driver stands: no autosave writes the unsaved text while the agent works.
    a.freeze();
    a.open_file(root.join(DOC));
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    (root, go, a)
}

/// Write mode at the end of the text.
fn write_at_end(a: &mut App) {
    key(a, KeyCode::Char('i'));
    assert_eq!(query::docs(a).writer().mode(), Mode::Write);
    a.editor(editor::Msg::Cursor {
        row: usize::MAX,
        col: usize::MAX,
    });
}

// NOTE-22, NOTE-23, UNDO-13: the user leaves write mode in a document with no title and no front
// matter, and goes back into write mode; the title and the front matter of the agent come while
// the user types, and the text of the user stays and is saved with them.
#[tokio::test]
async fn the_title_of_the_agent_comes_while_the_user_writes_again() {
    let (root, go, mut a) = gated("flow-meta-write");
    write_at_end(&mut a);
    typ(&mut a, " First.");
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        disk(&root),
        "The design. First.\n",
        "the end of write mode saves"
    );
    write_at_end(&mut a);
    typ(&mut a, " Second.");
    fs::write(&go, "").unwrap();
    until(&mut a, "the title of the agent in the editor", |a| {
        text(a).contains("# Mock title of")
    })
    .await;
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write, "write mode");
    let shown = text(&a);
    assert!(
        shown.starts_with("---\nstatus: draft\n") && shown.contains("\n# Mock title of 1 lines\n"),
        "the front matter and the title: {shown}"
    );
    assert!(
        shown.ends_with("The design. First. Second."),
        "the text of the user stays: {shown}"
    );
    a.save();
    let saved = disk(&root);
    assert!(
        saved.contains("# Mock title of 1 lines")
            && saved.trim_end().ends_with("The design. First. Second."),
        "the save keeps both: {saved}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
