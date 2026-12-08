use super::*;

// CLAUDE-24: the messages of the user and of the agent look different: the user's on a block of
// their own color, the agent's on the panel; inline code stands out from the panel.
#[test]
fn user_and_agent_messages_look_different() {
    let t = THEMES[0];
    let user = user_lines("say hi", &t, 30);
    assert!(user.iter().all(|l| l.style.bg == Some(t.sel) && l.width() == 30), "{user:?}");
    // The rows of the agent as the program lays and colors them (review W51X-4).
    let agent = crate::core::ui::ink::lines(&crate::core::transcript::lay::agent_inked("see `README.md` now", 30).0, &t);
    assert!(agent.iter().all(|l| l.style.bg != Some(t.sel)));
    let code = agent.iter().flat_map(|l| l.spans.iter()).find(|s| s.content.contains("README")).expect("the code span");
    assert_ne!(code.style.bg, Some(t.panel), "inline code on the panel color would not show");
}

// CLAUDE-24, CLAUDE-29: a chip in a message of the user keeps its own color on the block of the
// message, and on the cursor line of the transcript.
#[test]
fn a_chip_in_a_user_message_keeps_its_color() {
    let t = THEMES[0];
    let user = user_lines("why ⟦IF a legal⟧ and ⟦↩ what⟧ now", &t, 40);
    let bg_of = |lines: &[Line<'static>], word: &str| lines.iter().flat_map(|l| l.spans.iter()).find(|s| s.content.contains(word)).and_then(|s| s.style.bg);
    assert_eq!(bg_of(&user, "legal"), Some(t.acc2), "{user:?}");
    assert_eq!(bg_of(&user, "what"), Some(t.add), "a chip of the chat");
    assert_eq!(bg_of(&user, "why"), Some(t.sel), "the text of the message");
    let cursor: Vec<Line<'static>> = user.into_iter().map(|l| tint_keep(l, cursor_line(&t), 40)).collect();
    assert_eq!(bg_of(&cursor, "legal"), Some(t.acc2), "the cursor line");
    assert_eq!(bg_of(&cursor, "why"), Some(cursor_line(&t)));
}

// CLAUDE-30: a line that the user adds in the chat input stays a line of its own in the transcript.
#[test]
fn a_user_message_keeps_its_lines() {
    let t = THEMES[0];
    let rows: Vec<String> = user_lines("one\ntwo\n\nthree", &t, 30).iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.trim_end()).collect();
    assert_eq!(rows, [" › one", "   two", "", "   three"], "{rows:?}");
}

// The status bar names a group of keys at once: `h/j/k/l cursor`, `^⇧h/j/k/l select`.
#[test]
fn a_group_of_keys_has_one_label() {
    assert_eq!(group_label(&["h", "j", "k", "l"]), "h/j/k/l");
    assert_eq!(group_label(&["^⇧h", "^⇧j", "^⇧k", "^⇧l"]), "^⇧h/j/k/l");
    assert_eq!(group_label(&["a", "^b"]), "a/^b");
}

// VIEW-4, ASYNC-4 (S81-72, S81-83): the view calls no renderer: a draw of a large markdown note,
// of a code file and of the delta pane of the note shows the rows that `update` and its commands
// rendered. The counter counts the renderer of markdown, the rows and the highlight of code, and
// the diff; the draw calls none.
#[test]
fn the_view_calls_no_renderer() {
    let root = crate::runtime::test_folder::temp("zendo-view-no-renderer");
    let _ = std::fs::remove_dir_all(&root);
    let note = root.join("docs/notes/2026-11-20-a.md");
    std::fs::create_dir_all(note.parent().unwrap()).unwrap();
    let paragraphs: String = (0..3000).map(|i| format!("paragraph **{i}** with `code`\n\n")).collect();
    std::fs::write(&note, format!("# A\n\n{paragraphs}")).unwrap();
    let code = root.join("main.rs");
    std::fs::write(&code, "fn main() {\n    println!(\"shown\");\n}\n").unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut a = crate::runtime::Driver::new(config).unwrap();
    a.send(crate::core::app::Msg::Resize { width: 100, height: 40 });
    let drawn = |a: &crate::runtime::Driver, what: &str| {
        let before = crate::text::markdown::renders();
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 40)).unwrap();
        term.draw(|f| drop(crate::core::app::fit::draw(a, f, crate::runtime::clock::now(), &a.decor().lock().unwrap()))).unwrap();
        assert_eq!(crate::text::markdown::renders(), before, "the draw of {what} rendered nothing");
        term.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect::<String>()
    };
    // The note has a recap: the model lays its rows, and the head shows them (S81-121).
    let recap = crate::setup::state::Recap { text: "- **done** a recapped thing".into(), of_hash: String::new(), of_text: String::new(), at: chrono::Local::now(), auto: true };
    a.arrange(|app| app.state.files.entry("docs/notes/2026-11-20-a.md".into()).or_default().recap = Some(recap));
    for (file, text) in [(note.clone(), "done a recapped thing"), (note.clone(), "paragraph"), (code, "shown")] {
        a.open_file(file);
        assert!(drawn(&a, text).contains(text), "the file shows: {text}");
    }
    // The delta pane of the note: the diff with git HEAD, where the note is new, comes with a
    // command into the cache of the view, and the draw shows its rows.
    a.open_file(note);
    a.step(crate::core::work::toggle_delta);
    a.send(crate::core::app::Msg::Frame);
    a.send(crate::core::app::Msg::Frame);
    let shown = drawn(&a, "the delta pane");
    assert!(shown.contains("vs git HEAD") && shown.contains("1 + # A"), "the delta pane shows the diff: {shown}");
    let _ = std::fs::remove_dir_all(&root);
}
