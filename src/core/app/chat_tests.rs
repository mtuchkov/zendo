use super::{input, take_attach, take_message, take_text};
use crate::agent::Attachment;
use crate::core::app::new::tests;
use crate::core::app::{Commands, ComposerMsg};
use std::path::PathBuf;

// CLAUDE-59, CLAUDE-60: the root takes what leaves the chat input as the value that its caller
// needs: the files that wait for the question, the message for Claude Code with its chips, and the text.
#[test]
fn the_root_takes_what_leaves_the_chat_input() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let file = Attachment::File(PathBuf::from("/r/notes/b.md"));
    let chip = ComposerMsg::AddChip {
        base: "b.md".into(),
        context: None,
        attach: Some(file.clone()),
        at_end: false,
    };
    input(&mut app, &mut cmds, ComposerMsg::TypeStr("why ".into()));
    input(&mut app, &mut cmds, chip);
    input(
        &mut app,
        &mut cmds,
        ComposerMsg::GiveAttach(vec![file.clone()]),
    );
    assert_eq!(take_attach(&mut app, &mut cmds), [file]);
    let (text, chips) = take_message(&mut app, &mut cmds, 0).expect("the message leaves");
    assert!(text.starts_with("why "), "{text}");
    assert_eq!(chips.len(), 1, "{chips:?}");
    input(&mut app, &mut cmds, ComposerMsg::TypeStr("again".into()));
    assert_eq!(take_text(&mut app, &mut cmds), "again");
}
