//! The command of an open: the core gives the runtime the screen and the margin that the open
//! renders.
use crate::core::app::new::tests;
use crate::core::app::{Cmd, Commands, Msg, files, step};
use crate::core::docs;
use crate::core::docs::library;
use crate::core::times;
use std::path::PathBuf;

// DOC-9, DOC-10: the command of an open carries the margin after the screen, a quarter of the
// screen, so that the runtime renders the screen and the margin with no call into the core.
#[test]
fn the_command_of_an_open_carries_its_margin() {
    let mut app = tests::app();
    step::update(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
        times::now(),
    );
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, PathBuf::from("/r/a.md"));
    let visible = step::finish(&mut app, cmds)
        .into_iter()
        .find_map(|cmd| match cmd {
            Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument { visible, .. })) => {
                Some(visible)
            }
            _ => None,
        });
    let visible = visible.expect("the command of the open");
    assert!(visible.height >= 4, "a screen of rows: {visible:?}");
    assert_eq!(
        visible.margin,
        visible.height / 4,
        "a quarter of the screen: {visible:?}"
    );
}
