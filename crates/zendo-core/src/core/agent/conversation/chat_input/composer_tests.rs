//! The composer without an app (ADR 0008).
use super::{AtKey, Attachment, Composer, PathBuf};
use crate::core::shared::agent::Command;
use crate::core::shared::history::{SavedChip, Sent};
use crate::keys;
use crate::keys::{ChatAct, GlobalAct};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::BTreeSet;
use zendo_test_support::testing;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

// ADR 0008, CLAUDE-17: a chip gets a free label, and the arrows and delete take it as one unit.
#[test]
fn a_chip_has_a_free_label_and_is_one_unit() {
    let mut c = Composer::default();
    assert_eq!(
        c.add_chip("note".into(), Some("text one".into()), None, false),
        "⟦note⟧"
    );
    assert_eq!(c.add_chip("note".into(), None, None, false), "⟦note 2⟧");
    assert_eq!(c.input().text(), "⟦note⟧ ⟦note 2⟧ ");
    c.input_mut().left();
    assert!(c.chip_key(ChatAct::Backspace), "the chip before the cursor");
    assert_eq!(c.input().text(), "⟦note⟧  ");
    assert_eq!(c.chips().len(), 1);
    c.clear();
    assert!(c.input().is_empty() && c.chips().is_empty());
}

// ADR 0008, CLAUDE-59, CLAUDE-60, CLAUDE-62: each chip goes at its place, a text as its text in
// marks, a file as its label with the file attached; the transcript keeps `@` and the path of a
// file; a chip that the user deleted from the text gives nothing.
#[test]
fn the_question_takes_the_context_and_the_files_of_its_chips() {
    // A file that is there, as no path of the absent files names it: the file of a red chip does
    // not go (CLAUDE-57).
    let dir = PathBuf::from("/zendo-composer-question");
    let png = dir.join("a.png");
    let mut c = Composer::default();
    c.add_chip("sel".into(), Some("selected text".into()), None, false);
    c.add_chip("img".into(), None, Some(Attachment::Image(png)), false);
    c.add_chip("gone".into(), Some("not sent".into()), None, false);
    let kept = c.input().text().replace("⟦gone⟧ ", "");
    c.input_mut().take();
    c.input_mut().type_str(&format!("{kept}why?"));
    let q = c.take_question(&Default::default());
    assert_eq!(q.text, "⟦selected text⟧ ⟦img⟧ why?");
    assert_eq!(
        q.shown,
        format!(
            "⟦sel\u{2063}selected text⟧ ⟦img\u{2063}@{}⟧ why?",
            dir.join("a.png").display()
        )
    );
    assert!(c.sends_image());
    assert_eq!(c.take_attach().len(), 1);
    assert_eq!(
        c.take_context(),
        None,
        "the text of a chip is in the question"
    );
    assert!(c.input().is_empty() && c.chips().is_empty() && !c.has_context());
}

// ADR 0008, CLAUDE-86: the default question of an action shows in the input as selected text,
// after the chips; it goes as the input shows it, and nothing is added at the send. Words of the
// user stay, and no default question comes then.
#[test]
fn an_action_puts_its_default_question_selected_into_the_input() {
    let mut c = Composer::default();
    c.set_context("the delta".into());
    c.set_default("What changed?".into(), "the changes");
    assert_eq!(c.about(), "the changes");
    assert_eq!(
        (c.input().text(), c.input().selected_text()),
        ("What changed?".into(), Some("What changed?".into())),
        "the question is in the input, selected"
    );
    assert_eq!(c.take_question(&Default::default()).text, "What changed?");
    assert_eq!(c.take_context().as_deref(), Some("the delta"));
    c.add_chip("sel".into(), Some("text".into()), None, false);
    c.set_default("Why?".into(), "the selection");
    assert_eq!(
        (c.input().text(), c.input().selected_text()),
        ("⟦sel⟧ Why?".into(), Some("Why?".into())),
        "the question after the chip"
    );
    c.set_default("What breaks?".into(), "the changes");
    assert_eq!(
        c.input().text(),
        "⟦sel⟧ What breaks?",
        "a new default question takes the place of the one that waits"
    );
    assert_eq!(
        c.take_question(&Default::default()).text,
        "⟦text⟧ What breaks?"
    );
    c.input_mut().type_str("plain");
    c.set_default("What changed?".into(), "the changes");
    assert_eq!(
        (c.input().text(), c.input().selected_text()),
        ("plain".into(), None),
        "the words of the user stay"
    );
    assert_eq!(
        c.take_question(&Default::default()).text,
        "plain",
        "the text as it is"
    );
}

// CLAUDE-86: a chip that comes over the default question takes its place with no space before it:
// the input shows what goes.
#[test]
fn a_chip_over_the_default_question_takes_its_place() {
    let mut c = Composer::default();
    c.set_default("Why?".into(), "the selection");
    c.add_chip("paste".into(), Some("pasted".into()), None, true);
    assert_eq!(c.input().text(), "⟦paste⟧ ", "alone in the input");
    let mut c = Composer::default();
    c.add_chip("sel".into(), Some("text".into()), None, false);
    c.set_default("Why?".into(), "the selection");
    c.add_chip("paste".into(), Some("pasted".into()), None, true);
    assert_eq!(c.input().text(), "⟦sel⟧ ⟦paste⟧ ", "after the chip");
}

// CLAUDE-61, CLAUDE-87: a label that ends in a backslash, as the start of a selection can, does not
// escape the close mark: the chip stays a chip and its text goes.
#[test]
fn a_label_that_ends_in_a_backslash_keeps_its_chip() {
    let mut c = Composer::default();
    let label = c.add_chip(
        "rewrite this :1:1 dir\\".into(),
        Some("the place".into()),
        None,
        false,
    );
    assert_eq!(label, "⟦rewrite this :1:1 dir⟧");
    assert_eq!(
        c.take_question(&Default::default()).text.trim_end(),
        "⟦the place⟧",
        "the chip brings its text"
    );
}

// CLAUDE-71: text chips sent alone go with no question of zendo, also while a context waits
// (issue #78).
#[test]
fn a_chip_alone_without_a_default_question_sends_only_its_text() {
    let mut c = Composer::default();
    c.add_chip("paste".into(), Some("pasted".into()), None, false);
    assert_eq!(
        c.take_question(&Default::default()).text.trim_end(),
        "⟦pasted⟧",
        "no question of the changes after a pasted text"
    );
    c.set_context("the delta".into());
    c.add_chip("paste".into(), Some("again".into()), None, false);
    assert_eq!(
        c.take_question(&Default::default()).text.trim_end(),
        "⟦again⟧",
        "no question of the changes while a context waits"
    );
}

// ADR 0008, CLAUDE-28: `/` and a part of a name open the commands; tab takes the selected one.
#[test]
fn slash_suggests_the_commands_and_tab_takes_one() {
    let mut c = Composer::default();
    let cmd = |name: &str| Command {
        name: name.into(),
        description: String::new(),
        hint: None,
    };
    c.set_commands(vec![cmd("review"), cmd("compact")]);
    c.input_mut().type_str("/co");
    c.update_slash();
    assert!(c.slash().open);
    assert_eq!(c.slash().hits.len(), 1);
    assert!(slash_key(&mut c, KeyCode::Tab));
    assert_eq!(c.input().text(), "/compact ");
    assert!(!c.slash().open && !slash_key(&mut c, KeyCode::Char('x')));
}

// CLAUDE-28 (issue #103): after a space in the input, `/` suggests the commands of the agent, not
// the ones of zendo, and `tab` puts the command in place of the word, where it is.
#[test]
fn slash_after_a_space_suggests_the_commands_of_the_agent() {
    let mut c = Composer::default();
    let cmd = |name: &str| Command {
        name: name.into(),
        description: String::new(),
        hint: None,
    };
    c.set_commands(vec![cmd("review"), cmd("sidekick")]);
    c.input_mut().type_str("look at it\nthen /si");
    c.update_slash();
    assert!(c.slash().open, "`/` after a space on any line");
    let names: Vec<&str> = c.slash().hits.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["sidekick"],
        "no command of zendo after the start"
    );
    assert!(slash_key(&mut c, KeyCode::Tab));
    assert_eq!(c.input().text(), "look at it\nthen /sidekick ");
    assert!(!c.slash().open);
    c.input_mut().type_str("a/re");
    c.update_slash();
    assert!(!c.slash().open, "`/` inside a word is no command");
}

// CLAUDE-28 (issue #103): after a space, a `/` word that matches no command, such as a path,
// opens no list, so the keys of the input stay with the input.
#[test]
fn a_path_after_a_space_opens_no_list() {
    let mut c = Composer::default();
    let cmd = |name: &str| Command {
        name: name.into(),
        description: String::new(),
        hint: None,
    };
    c.set_commands(vec![cmd("review")]);
    c.input_mut().type_str("see /tmp/x");
    c.update_slash();
    assert!(!c.slash().open, "no command matches `/tmp/x`");
    c.input_mut().type_str(" /");
    c.update_slash();
    assert!(c.slash().open, "`/` alone after a space shows the commands");
}

// CLAUDE-28 (issue #103): at the start of the input, `tab` keeps the text after the cursor.
#[test]
fn slash_at_the_start_keeps_the_text_after_it() {
    let mut c = Composer::default();
    c.input_mut().type_str("/si the risks");
    (0..10).for_each(|_| c.input_mut().left());
    c.update_slash();
    assert_eq!(
        c.slash().hits.first().map(|c| c.name.as_str()),
        Some("side")
    );
    assert!(slash_key(&mut c, KeyCode::Tab));
    assert_eq!(c.input().text(), "/side the risks");
}

// ADR 0008: `@` and a part of a name suggest files; enter takes one and removes `@word`.
#[test]
fn at_suggests_files_and_enter_takes_one() {
    // The files of the repository, as `docs::disk::repo_files` of the runtime lists them; the
    // composer takes the list, and the walk of the folder has its tests in `docs/disk_tests.rs`.
    let files = || {
        vec![
            PathBuf::from("docs/plan.md"),
            PathBuf::from("docs/other.md"),
        ]
    };
    let mut c = Composer::default();
    c.input_mut().type_str("see @pla");
    assert!(
        c.update_at(&[]),
        "the model asks for the files of the repository"
    );
    assert_eq!(
        c.at().map(|p| p.hits.clone()),
        Some(Vec::new()),
        "no files yet"
    );
    c.input_mut().type_str("n");
    assert!(!c.update_at(&[]), "asked once");
    c.files_listed(files(), &[]);
    assert_eq!(
        c.at().map(|p| p.hits.clone()),
        Some(vec![PathBuf::from("docs/plan.md")])
    );
    assert_eq!(at_key(&mut c, KeyCode::Char('x')), AtKey::Unused);
    // Each enter takes the suggestion, also `alt-enter`, which sends at once elsewhere.
    let (keys, alt_enter) = (
        keys::Keymap::defaults(),
        KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT),
    );
    assert_eq!(
        c.key_at(&alt_enter, keys.get(&alt_enter), false),
        AtKey::Taken("docs/plan.md".into(), false)
    );
    assert_eq!(c.input().text(), "see ");
    assert!(c.at().is_none());
    c.pick_template();
    assert_eq!(c.input().text(), "see @");
    assert!(
        c.update_at(&["docs/other.md".into()]),
        "the suggestions opened again: the files are read again"
    );
    c.files_listed(files(), &["docs/other.md".into()]);
    assert_eq!(
        c.at().map(|p| (p.templates, p.hits.clone())),
        Some((true, vec![PathBuf::from("docs/other.md")]))
    );
    c.close_picks();
    assert!(c.at().is_none());
}

// ADR 0008: `\` before the cursor makes `enter` a new line.
#[test]
fn a_backslash_before_the_cursor_is_seen() {
    let mut c = Composer::default();
    assert!(!c.ends_with_backslash());
    c.input_mut().type_str("one\\");
    assert!(c.ends_with_backslash());
}

// ADR 0008, TERM-28: `alt-o` again puts the input back and takes the next terminal; another key
// starts with the first terminal again.
#[test]
fn a_second_pick_puts_the_input_back_and_takes_the_next_terminal() {
    let mut c = Composer::default();
    c.input_mut().type_str("see ");
    assert_eq!(c.next_pick(3), 0);
    c.input_mut().type_str("output of 1");
    assert_eq!(c.next_pick(3), 1);
    assert_eq!(
        c.input().text(),
        "see ",
        "the output of the first terminal is gone"
    );
    assert_eq!((c.next_pick(3), c.next_pick(3)), (2, 0));
    c.drop_pick();
    c.input_mut().type_str("more");
    assert_eq!(c.next_pick(3), 0);
    assert_eq!(c.input().text(), "see more");
}

fn sent(text: &str, chips: Vec<SavedChip>) -> Sent {
    Sent {
        text: text.into(),
        at: testing::clock().1,
        chips,
        merged: None,
    }
}

fn history() -> Vec<Sent> {
    vec![
        sent("first", vec![]),
        sent("two\nlines", vec![]),
        sent("last", vec![]),
    ]
}

// HISTORY-5, HISTORY-6: `up` goes back through the history, `down` comes forward, and after the
// newest message the draft of the user comes back.
#[test]
fn up_and_down_go_through_the_history_and_bring_the_draft_back() {
    let mut c = Composer::default();
    c.input_mut().type_str("my draft");
    let h = history();
    assert!(c.recall_back(&h));
    assert_eq!(c.input().text(), "last");
    assert!(c.recall_back(&h));
    assert_eq!(c.input().text(), "two\nlines");
    assert_eq!(
        (c.input().row, c.input().col),
        (0, 0),
        "the cursor is on the first row: the next up goes back"
    );
    assert!(c.recall_back(&h));
    assert_eq!(c.input().text(), "first");
    assert!(!c.recall_back(&h), "nothing before the oldest");
    assert_eq!(c.input().text(), "first");
    assert!(c.recall_forward(&h));
    assert_eq!(c.input().text(), "two\nlines");
    assert_eq!(
        c.input().row,
        1,
        "the cursor is on the last row: the next down goes forward"
    );
    assert!(c.recall_forward(&h));
    assert!(c.recall_forward(&h));
    assert_eq!(c.input().text(), "my draft", "the draft comes back");
    assert!(
        !c.recall_forward(&h),
        "down without a recall is a plain down"
    );
}

// HISTORY-5: an empty history changes nothing, and a sent message ends the recall.
#[test]
fn a_send_ends_the_recall() {
    let mut c = Composer::default();
    assert!(!c.recall_back(&[]));
    let h = history();
    c.recall_back(&h);
    c.take_message();
    assert!(
        !c.recall_forward(&h),
        "after a send, down does not go through the history"
    );
    assert!(c.recall_back(&h));
    assert_eq!(
        c.input().text(),
        "last",
        "a new recall starts at the newest message"
    );
}

// HISTORY-7, HISTORY-5, HISTORY-6, CLAUDE-59: a message from the history brings its text chips
// back as chips: one unit for the keys, and their text goes at their places in the question. The
// draft gets its own chips back.
#[test]
fn a_recalled_message_brings_its_text_chips_back() {
    let mut c = Composer::default();
    c.paste_chip("draft text\nof two lines");
    let label = "⟦fn main · 3 lines⟧";
    let h = vec![sent(
        &format!("why {label}"),
        vec![SavedChip {
            label: label.into(),
            text: "fn main() {}".into(),
        }],
    )];
    assert!(c.recall_back(&h));
    assert_eq!(c.chips().len(), 1);
    assert_eq!(c.chips()[0].label, label);
    c.input_mut().move_to_end();
    assert!(c.chip_key(ChatAct::Left), "the recalled chip is one unit");
    assert!(c.recall_forward(&h));
    assert_eq!(c.chips().len(), 1);
    assert!(
        c.chips()[0].label.starts_with("⟦draft text"),
        "the draft has its own chip again"
    );
    assert!(c.recall_back(&h));
    assert_eq!(
        c.take_question(&Default::default()).text,
        "why ⟦fn main() {}⟧"
    );
    assert_eq!(c.take_context(), None);
}

// HISTORY-7: the history keeps the text chips of a message and their labels; the labels of file
// and image chips leave the text.
#[test]
fn the_history_entry_keeps_text_chips_and_drops_file_chips() {
    let mut c = Composer::default();
    c.input_mut().type_str("see ");
    let text = c.add_chip("sel".into(), Some("selected".into()), None, false);
    let file = c.add_chip(
        "file".into(),
        None,
        Some(Attachment::File("/tmp/a.md".into())),
        false,
    );
    c.input_mut().type_str("now");
    let (t, chips) = c.history_entry();
    assert_eq!(t, format!("see {text}  now"));
    assert!(!t.contains(&file));
    assert_eq!(
        chips,
        [SavedChip {
            label: text,
            text: "selected".into()
        }]
    );
}

/// A key for the suggestions of `/`, with its actions in the default keymap.
fn slash_key(c: &mut Composer, code: KeyCode) -> bool {
    let (keys, k) = (keys::Keymap::defaults(), key(code));
    c.key_slash(&k, keys.get(&k), keys.get(&k) == Some(GlobalAct::NextPane))
}

/// A key for the suggestions of `@`, with its actions in the default keymap.
fn at_key(c: &mut Composer, code: KeyCode) -> AtKey {
    let (keys, k) = (keys::Keymap::defaults(), key(code));
    c.key_at(&k, keys.get(&k), keys.get(&k) == Some(GlobalAct::NextPane))
}

// VIEW-1, TEXT-1, CLAUDE-57: the view of the composer gives the box of its input: the rows around
// the cursor in a width and a height, their whole lines, and the place of the cursor in the box.
#[test]
fn the_view_gives_the_box_of_the_input() {
    let mut c = Composer::default();
    c.input_mut().type_str("one\ntwo three four");
    let v = c.view(6, 2, &BTreeSet::new());
    assert_eq!(v.rows.len(), 2, "two rows of the box");
    assert_eq!(v.lines[&1], "two three four", "the whole line");
    assert_eq!(v.cursor.0, 1, "the cursor on the last row of the box");
    assert!(v.gone.is_empty() && v.hot.is_none());
}
