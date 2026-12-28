//! Seam 1 of the flows between the subsystems: the user asks the agent about the text in front of
//! them with "say it here", and the answer of the mock agent comes back into the note.
use crate::common;
use crate::common::docs_mode;
use crate::common::drags::{self, DRAGS};
use common::{draw, key, key_of, repo, select_open_document, typ, until};
use std::fs;
use std::path::Path;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Mode};
use zendo::core::docs;
use zendo::keys::Pane;
use zendo::keys::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

const NOTE: &str = "docs/notes/2026-12-23-say.md";

/// The texts of the prompts that zendo sent to the agent, from the agent log of the repository.
fn prompts(root: &Path) -> Vec<String> {
    let log = fs::read_to_string(root.join(".zendo/agent.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| l.split_once(" Stdin "))
        .filter_map(|(_, json)| serde_json::from_str::<serde_json::Value>(json).ok())
        .filter(|m| m["method"] == "session/prompt")
        .map(|m| {
            m["params"]["prompt"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|b| b["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect()
}

// NOTE-26, NOTE-27, CLAUDE-26, ASK-1, WRITE-11: say it here with a selection in write mode: the
// chip of the chat input names the line, the agent gets the selection with the paragraphs around
// it and the file of the selected tool `open document`, its edit is allowed at once and comes
// into write mode with no question, and the arrow goes at the end of the answer.
#[tokio::test]
async fn say_with_a_selection_sends_the_text_around_and_takes_the_edit() {
    let root = repo(
        "flow-say-selection",
        &[(
            NOTE,
            "# Say\n\nThe first paragraph.\n\n- one\n\nThe last paragraph.\n",
        )],
    );
    let mut a = common::app(&root);
    a.open_file(root.join(NOTE));
    // The mock agent edits the file of the tool `open document` (CLAUDE-26).
    a.open_panel();
    select_open_document(&mut a);
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    a.editor(docs::Msg::editor_cursor(2, 4));
    let right = key_of(&a, Pane::Write, "select_right");
    (0..5).for_each(|_| a.on_key(right));
    let say = key_of(&a, Pane::Write, "say");
    a.on_key(say);
    assert_eq!(common::input::text(&a), "⟦rewrite this :3⟧ ");
    assert!(query::docs(&a).say_mark().is_some(), "the arrow shows");
    a.focus_on(Focus::Claude);
    typ(&mut a, "make it short");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the answer", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
    let asked = prompts(&root).pop().expect("the prompt of the say");
    assert!(
        asked.contains(&format!(
            "selected this text in {NOTE}, about lines 3–3:\n> first\n"
        )) && asked.contains("\n> The first paragraph.\n")
            && asked.contains("\n> - one")
            && asked.contains(&format!("Note file: {}", root.join(NOTE).display()))
            && asked.ends_with("make it short"),
        "the selection, the text around it and the file: {asked}"
    );
    until(&mut a, "the edit of the agent in write mode", |a| {
        query::docs(a).edit_text().contains("- WHEN the mock agent")
    })
    .await;
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    assert!(query::docs(&a).say_mark().is_none(), "the arrow goes");
    assert!(!query::docs(&a).asks_external(), "no question");
    let screen = draw(&mut a, 160, 40).join("\n");
    assert!(
        !screen.contains("two versions") && !screen.contains("waits for your answer"),
        "no question on the screen: {screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-5: in read mode, `ask` right after a drag of the mouse over two rows of a paragraph sends
// the text of the drag, not the whole paragraph under the cursor.
#[tokio::test]
async fn ask_after_a_drag_sends_the_drag() {
    let words = "Alpha one is here and it goes on for a while. Bravo two is here and it goes on \
        for a while. Charlie three is here and it goes on for a while. Delta four is here and it \
        goes on for a while.";
    let root = repo("flow-ask-drag", &[(NOTE, &format!("# Ask\n\n{words}\n"))]);
    let mut a = common::app(&root);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    let screen = draw(&mut a, 50, 30);
    let y = screen.iter().position(|r| r.contains("Bravo two")).unwrap();
    let col = |row: &str, part: &str| row[..row.find(part).unwrap()].chars().count();
    let x = col(&screen[y], "two");
    let to = screen[y + 1].trim_end().chars().count() - 1;
    assert!(screen[y + 1].contains("Charlie"), "{screen:#?}");
    let mut mouse = |kind, x: usize, y: usize| {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        });
    };
    mouse(MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(MouseEventKind::Drag(MouseButton::Left), to, y + 1);
    mouse(MouseEventKind::Up(MouseButton::Left), to, y + 1);
    draw(&mut a, 50, 30);
    a.on_key(key_of(&a, Pane::Read, "ask"));
    a.focus_on(Focus::Claude);
    typ(&mut a, "check it");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the answer", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
    let asked = prompts(&root).pop().expect("the prompt of the ask");
    assert!(
        asked.contains(":\n> two is here") && asked.contains("Charlie"),
        "the drag: {asked}"
    );
    assert!(
        !["Alpha", "Bravo", "Delta"]
            .iter()
            .any(|w| asked.contains(w)),
        "only the drag: {asked}"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-5: in read mode, `ask` right after a drag of the mouse that starts and ends inside a row
// sends exactly the text of the drag, the chars of the press and of the release in it.
#[tokio::test]
async fn ask_sends_the_exact_text_of_a_drag() {
    for (i, d) in DRAGS.iter().enumerate() {
        let note = format!("# Ask\n\n{}\n", drags::WORDS);
        let root = repo(&format!("flow-ask-exact-{i}"), &[(NOTE, &note)]);
        let mut a = common::app(&root);
        a.open_file(root.join(NOTE));
        a.focus_on(Focus::Note);
        drags::drag(&mut a, d);
        a.on_key(key_of(&a, Pane::Read, "ask"));
        a.focus_on(Focus::Claude);
        typ(&mut a, "check it");
        key(&mut a, KeyCode::Enter);
        until(&mut a, "the end of the answer", |a| {
            query::agent(a)
                .threads()
                .get(CHAT_KEY)
                .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
        })
        .await;
        let asked = prompts(&root).pop().expect("the prompt of the ask");
        let sent = drags::quoted(&asked, "Selected text from");
        assert_eq!(sent, d.text, "{}: {asked}", d.name);
        let _ = fs::remove_dir_all(&root);
    }
}
