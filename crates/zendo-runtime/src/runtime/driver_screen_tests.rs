//! The screen of a core that the driver runs: the view draws what `update` and its commands made.
use super::Driver;
use crate::core::app;
use crate::core::docs::{PlainMsg, WorkPlain};
use crate::core::shared::state::{Recap, State};
use crate::core::ui;
use crate::runtime::platform::clock;
use crate::text::markdown;
use ratatui::backend::TestBackend;
use ratatui::buffer;
use std::fs;
use zendo_test_support::test_folder;

// VIEW-4, ASYNC-4 (S81-72, S81-83): the view calls no renderer: a draw of a large markdown note,
// of a code file and of the delta pane of the note shows the rows that `update` and its commands
// rendered. The counter counts the renderer of markdown, the rows and the highlight of code, and
// the diff; the draw calls none.
#[test]
fn the_view_calls_no_renderer() {
    let root = test_folder::temp("zendo-view-no-renderer");
    let _ = fs::remove_dir_all(&root);
    let note = root.join("docs/notes/2026-11-20-a.md");
    fs::create_dir_all(note.parent().unwrap()).unwrap();
    let paragraphs: String = (0..3000)
        .map(|i| format!("paragraph **{i}** with `code`\n\n"))
        .collect();
    fs::write(&note, format!("# A\n\n{paragraphs}")).unwrap();
    let code = root.join("main.rs");
    fs::write(&code, "fn main() {\n    println!(\"shown\");\n}\n").unwrap();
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
    // The note has a recap in the saved state of the last run, which the start reads: the model
    // lays its rows, and the head shows them (S81-121).
    let recap = Recap {
        text: "- **done** a recapped thing".into(),
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    let mut state = State::unread();
    let file = state.files.entry("docs/notes/2026-11-20-a.md".into());
    file.or_default().recap = Some(recap);
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(
        root.join(".zendo/db.json"),
        serde_json::to_string(&state).unwrap(),
    )
    .unwrap();
    let mut a = Driver::new(config).unwrap();
    a.send(app::Msg::Resize {
        width: 100,
        height: 40,
    });
    for (file, text) in [
        (note.clone(), "done a recapped thing"),
        (note.clone(), "paragraph"),
        (code, "shown"),
    ] {
        a.open_file(file);
        assert!(drawn(&a, text).contains(text), "the file shows: {text}");
    }
    // The delta pane of the note: the diff with git HEAD (WORK-17), where the note is new, comes with a
    // command into the cache of the view, and the draw shows its rows.
    a.open_file(note);
    a.docs_msg(PlainMsg::Work(WorkPlain::Toggle));
    a.send(app::Msg::Frame);
    a.send(app::Msg::Frame);
    let shown = drawn(&a, "the delta pane");
    // WORK-17: the test repository has no base for the worktree: the delta compares with git HEAD.
    assert!(
        shown.contains("vs git HEAD (no worktree base") && shown.contains("1 + # A"),
        "the delta pane shows the diff: {shown}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The cells of one draw of the screen of `a`, as a text; the draw of `what` renders nothing.
fn drawn(a: &Driver, what: &str) -> String {
    let before = markdown::renders();
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 40)).unwrap();
    term.draw(|f| {
        drop(ui::draw_screen(
            f,
            a,
            clock::now(),
            &a.decor().lock().unwrap(),
        ))
    })
    .unwrap();
    assert_eq!(
        markdown::renders(),
        before,
        "the draw of {what} rendered nothing"
    );
    term.backend()
        .buffer()
        .content()
        .iter()
        .map(buffer::Cell::symbol)
        .collect::<String>()
}
