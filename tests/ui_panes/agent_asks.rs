//! Seam 5 of the flows between the subsystems: a question of the agent comes while the user types
//! elsewhere. The question comes from the mock agent (`ask me`), the way of the program.
use crate::common;
use common::{app, draw, key, repo, session_key, typ, until};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, overlays};
use zendo::core::docs::editor;
use zendo::runtime::platform::Driver as App;

const NOTE: &str = "docs/notes/2026-12-23-asks.md";

fn text(a: &App) -> String {
    query::docs(a).writer().editor().text()
}

fn asking(a: &App) -> bool {
    query::agent(a)
        .threads()
        .get(&session_key(0))
        .is_some_and(|t| t.asking().is_some())
}

// ACT-4, ACT-5, OVERLAY-1, OVERLAY-2, OVERLAY-3: a question of the agent comes while the
// user types in write mode; the keys stay in the note, and the status line says that the question
// waits. The help opens over the note and takes `esc`, which closes only the help: write mode is
// active again with its text. The answer from the chat goes to the agent.
#[tokio::test]
async fn a_question_of_the_agent_leaves_the_keys_where_the_user_types() {
    let root = repo("flow-ask-write", &[(NOTE, "# Asks\n\nThe text.\n")]);
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "ask me");
    key(&mut a, KeyCode::Enter);
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(editor::Msg::Cursor {
        row: usize::MAX,
        col: usize::MAX,
    });
    typ(&mut a, " One");
    until(&mut a, "the question of the agent", asking).await;
    typ(&mut a, " two");
    assert_eq!(
        text(&a),
        "# Asks\n\nThe text. One two",
        "the keys go to the note"
    );
    assert!(common::input::empty(&a), "the chat input gets no key");
    assert!(asking(&a), "the question still waits");
    // A chat wide enough for the step of the status line of the turn (ACT-1, S81-62).
    let screen = draw(&mut a, 400, 40).join("\n");
    assert!(screen.contains("waits for your answer"), "{screen}");
    a.on_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::ALT));
    assert!(
        query::overlays(&a).has(overlays::Overlay::Help),
        "the help opens over the note"
    );
    key(&mut a, KeyCode::Esc);
    assert!(!query::overlays(&a).has(overlays::Overlay::Help));
    assert_eq!(
        (query::focus(&a), query::docs(&a).writer().mode()),
        (Focus::Note, Mode::Write),
        "the esc closes the help only"
    );
    typ(&mut a, " three");
    assert!(text(&a).ends_with("One two three"), "{}", text(&a));
    assert!(asking(&a), "the question still waits");
    a.focus_on(Focus::Claude);
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.busy.is_none())
    })
    .await;
    let screen = draw(&mut a, 400, 40).join("\n");
    assert!(
        screen.contains(r#"You answered: {"question_0":"yes"}"#),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}
