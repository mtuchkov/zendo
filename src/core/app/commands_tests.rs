//! The commands of a step, and their order for the runtime.
use super::{Cmd, Commands};
use crate::core::app::{Msg, Own};

fn write(text: &str) -> Cmd {
    Cmd::Write { file: Own::Logs, text: text.into() }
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
    let texts: Vec<String> = cmds.into_vec().into_iter().map(|c| if let Cmd::Write { text, .. } = c { text.made() } else { String::new() }).collect();
    assert_eq!(texts, ["root 1", "root 2", "files", "link", "terms", "music"]);
}

// COMMAND-6: input that waited plays in the same step after the commands that the step made
// before it: they keep their place and their part.
#[test]
fn held_input_goes_after_the_commands_before_it() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    cmds.push(write("root before"));
    cmds.link.push(write("link before"));
    let now = app.now;
    app.held.update(crate::core::app::held::Ask::Hold(now.instant));
    let key = ratatui::crossterm::event::KeyEvent::new(ratatui::crossterm::event::KeyCode::Char('='), ratatui::crossterm::event::KeyModifiers::ALT);
    assert!(matches!(app.held.update(crate::core::app::held::Ask::Input(Box::new(Msg::Key(key)), now)), crate::core::app::held::Told::Nothing), "the key waits for the answer");
    assert!(matches!(app.held.update(crate::core::app::held::Ask::Answered), crate::core::app::held::Told::Play));
    crate::core::app::held::play_held(&mut app, &mut cmds);
    cmds.push(write("later"));
    // The held `alt-=` makes the column wider and saves the state: that is the command of the
    // held input.
    let texts: Vec<String> = cmds
        .into_vec()
        .into_iter()
        .filter_map(|c| match c {
            Cmd::Write { file: Own::Logs, text } => Some(text.made()),
            Cmd::Write { file: Own::State, .. } => Some("held".into()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["root before", "held", "link before", "later"], "in each part the commands made before the held input go first");
}

// ADR 0008, MODEL-2: the text for the clipboard waits in the commands of the step, not in the
// model; the end of the step sends the last one, once.
#[test]
fn the_end_of_the_step_copies_the_last_text() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    cmds.copy("one".into());
    cmds.copy("two".into());
    let copies: Vec<Cmd> = crate::core::app::step::finish(&mut app, cmds).into_iter().filter(|c| matches!(c, Cmd::Copy(_))).collect();
    assert!(matches!(&copies[..], [Cmd::Copy(t)] if t == "two"), "{copies:?}");
    let pasted = crate::core::app::pointer::paste_text(&mut app, &mut Commands::default(), None);
    assert_eq!(pasted.as_deref(), Some("two"), "the pointer keeps the last copy");
}
