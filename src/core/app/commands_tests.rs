//! The commands of a step, and their order for the runtime.
use super::*;
use crate::app::{App, Msg, Own};

fn write(text: &str) -> Cmd {
    Cmd::Write { file: Own::Logs, text: text.into() }
}

// COMMAND-6: the commands of a step go to the runtime in the order of their parts: the root, the
// library, the link, the terminals, the music; in each part, in the order in which they came. A
// prompt does not go before the write of a note that the same step saves.
#[test]
fn the_commands_keep_the_order_of_their_parts() {
    let mut cmds = Commands::default();
    cmds.music.push(write("music"));
    cmds.terms.push(write("terms"));
    cmds.link.push(write("link"));
    cmds.files.push(write("files"));
    cmds.push(write("root 1"));
    cmds.push(write("root 2"));
    let texts: Vec<String> = cmds.into_vec().into_iter().map(|c| if let Cmd::Write { text, .. } = c { text } else { String::new() }).collect();
    assert_eq!(texts, ["root 1", "root 2", "files", "link", "terms", "music"]);
}

// COMMAND-6: input that waited plays in the same step after the commands that the step made
// before it: they keep their place and their part.
#[test]
fn held_input_goes_after_the_commands_before_it() {
    let mut app = App::default();
    let mut cmds = Commands::default();
    cmds.link.push(write("before"));
    let now = app.now;
    app.held.hold(now.instant);
    let key = ratatui::crossterm::event::KeyEvent::new(ratatui::crossterm::event::KeyCode::Char('x'), ratatui::crossterm::event::KeyModifiers::NONE);
    assert!(app.held.back(Msg::Key(key), now).is_none(), "the key waits for the answer");
    assert!(app.held.answered());
    crate::app::held::play_held(&mut app, &mut cmds);
    cmds.push(write("later"));
    let texts: Vec<String> = cmds.into_vec().into_iter().filter_map(|c| if let Cmd::Write { text, .. } = c { Some(text) } else { None }).collect();
    assert_eq!(texts, ["before", "later"], "the command of the link made before the held input goes before the later ones");
}
