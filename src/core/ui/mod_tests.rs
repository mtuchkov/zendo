use super::{Line, THEMES, cursor_line, tint_keep, user_lines};
use crate::core::agent::transcript::lay;
use crate::core::shared::ink;
use crate::core::ui::status_keys::group_label;

// CLAUDE-24: the messages of the user and of the agent look different: the user's on a block of
// their own color, the agent's on the panel; inline code stands out from the panel.
#[test]
fn user_and_agent_messages_look_different() {
    let t = THEMES[0];
    let user = user_lines("say hi", &t, 30);
    assert!(
        user.iter()
            .all(|l| l.style.bg == Some(t.sel) && l.width() == 30),
        "{user:?}"
    );
    // The rows of the agent as the program lays and colors them (review W51X-4).
    let agent = ink::lines(&lay::agent_inked("see `README.md` now", 30).0, &t);
    assert!(agent.iter().all(|l| l.style.bg != Some(t.sel)));
    let code = agent
        .iter()
        .flat_map(|l| l.spans.iter())
        .find(|s| s.content.contains("README"))
        .expect("the code span");
    assert_ne!(
        code.style.bg,
        Some(t.panel),
        "inline code on the panel color would not show"
    );
}

// CLAUDE-24, CLAUDE-29: a chip in a message of the user keeps its own color on the block of the
// message, and on the cursor line of the transcript.
#[test]
fn a_chip_in_a_user_message_keeps_its_color() {
    let t = THEMES[0];
    let user = user_lines("why ⟦IF a legal⟧ and ⟦↩ what⟧ now", &t, 40);
    let bg_of = |lines: &[Line<'static>], word: &str| {
        lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .find(|s| s.content.contains(word))
            .and_then(|s| s.style.bg)
    };
    assert_eq!(bg_of(&user, "legal"), Some(t.acc2), "{user:?}");
    assert_eq!(bg_of(&user, "what"), Some(t.add), "a chip of the chat");
    assert_eq!(bg_of(&user, "why"), Some(t.sel), "the text of the message");
    let cursor: Vec<Line<'static>> = user
        .into_iter()
        .map(|l| tint_keep(l, cursor_line(&t), 40))
        .collect();
    assert_eq!(bg_of(&cursor, "legal"), Some(t.acc2), "the cursor line");
    assert_eq!(bg_of(&cursor, "why"), Some(cursor_line(&t)));
}

// CLAUDE-30: a line that the user adds in the chat input stays a line of its own in the transcript.
#[test]
fn a_user_message_keeps_its_lines() {
    let t = THEMES[0];
    let rows: Vec<String> = user_lines("one\ntwo\n\nthree", &t, 30)
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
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
