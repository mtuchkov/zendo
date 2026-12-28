//! The commands of a step, and their order for the runtime.
use super::{Cmd, Commands};
use crate::core::app::new::tests;
use crate::core::app::{App, Msg, Own, held, pointer, step};
use crate::core::screen::copies;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};

fn write(text: &str) -> Cmd {
    Cmd::Write {
        file: Own::Logs,
        text: text.into(),
    }
}

// MODEL-2: the commands of a step go to the runtime in the order of their parts: the root, the
// library, the link, the terminals, the music; in each part, in the order in which they came. A
// prompt does not go before the write of a note that the same step saves. No requirement states
// this order yet (S12-11).
#[test]
fn the_commands_keep_the_order_of_their_parts() {
    let mut cmds = Commands::default();
    cmds.music.push(write("music"));
    cmds.terms.push(write("terms"));
    cmds.link.push(write("link"));
    cmds.files.push(write("files"));
    cmds.push(write("root 1"));
    cmds.push(write("root 2"));
    let texts: Vec<String> = cmds
        .into_vec()
        .into_iter()
        .map(|c| {
            if let Cmd::Write { text, .. } = c {
                text.made()
            } else {
                String::new()
            }
        })
        .collect();
    assert_eq!(
        texts,
        ["root 1", "root 2", "files", "link", "terms", "music"]
    );
}

// COMMAND-6: input that waited plays in the same step after the commands that the step made
// before it: they keep their place and their part.
#[test]
fn held_input_goes_after_the_commands_before_it() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    cmds.push(write("root before"));
    cmds.link.push(write("link before"));
    let now = app.now;
    app.held.update(held::Ask::Hold(now.instant));
    let key = KeyEvent::new(KeyCode::Char('b'), KeyModifiers::ALT);
    assert!(
        matches!(
            app.held
                .update(held::Ask::Input(Box::new(Msg::Key(key)), now)),
            held::Told::Nothing
        ),
        "the key waits for the answer"
    );
    assert!(matches!(
        app.held.update(held::Ask::Answered),
        held::Told::Play
    ));
    held::play_held(&mut app, &mut cmds);
    cmds.push(write("later"));
    // The held `alt-b` opens the file tree and saves the state: that is the command of the held
    // input (the width keys write nothing, KEEP-1).
    let texts: Vec<String> = cmds
        .into_vec()
        .into_iter()
        .filter_map(|c| match c {
            Cmd::Write {
                file: Own::Logs,
                text,
            } => Some(text.made()),
            Cmd::Write {
                file: Own::State, ..
            } => Some("held".into()),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        ["root before", "held", "link before", "later"],
        "in each part the commands made before the held input go first"
    );
}

// ADR 0008, MODEL-2: the text for the clipboard waits in the commands of the step, not in the
// model; the end of the step sends the last one, once.
#[test]
fn the_end_of_the_step_copies_the_last_text() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    cmds.copy("one".into());
    cmds.copy("two".into());
    let copies: Vec<Cmd> = step::finish(&mut app, cmds)
        .into_iter()
        .filter(|c| matches!(c, Cmd::Copies(_)))
        .collect();
    assert!(
        matches!(&copies[..], [Cmd::Copies(copies::Cmd::Copy(t))] if t == "two"),
        "{copies:?}"
    );
    let pasted = pointer::paste_text(&mut app, &mut Commands::default(), None);
    assert_eq!(
        pasted.as_deref(),
        Some("two"),
        "the pointer keeps the last copy"
    );
}

// FAIL-1, COMMAND-8, PANES-13: a copy that no tool of the system took waits behind the words of
// the copy, which stay in sight; a copy after the failure says what it said before it.
#[test]
fn a_copy_that_no_tool_took_waits_behind_the_words_of_the_copy() {
    use crate::core::screen::status::{self, FLASH};
    use std::time::Duration;
    let mut app = tests::app();
    let at = app.now;
    let said = |app: &App| app.status.view().said.unwrap_or_default();
    let mut cmds = Commands::default();
    cmds.copy("word".into());
    step::finish(&mut app, cmds);
    assert_eq!(said(&app), "copied 4 characters");
    let failed = copies::Msg::Failed {
        tools: vec!["xsel".into()],
    };
    step::update(&mut app, Msg::Copies(failed), at);
    assert_eq!(
        said(&app),
        "copied 4 characters",
        "the failure hides the words of the copy not"
    );
    let later = at.instant + FLASH + Duration::from_millis(1);
    app.status.update(status::Msg::Tick, later);
    let text = "the copy went only to the terminal: no clipboard tool took it; install one of xsel";
    assert_eq!(said(&app), text, "the failure shows after them");
    let mut cmds = Commands::default();
    cmds.copy("again".into());
    step::finish(&mut app, cmds);
    assert_eq!(said(&app), "copied 5 characters");
}
