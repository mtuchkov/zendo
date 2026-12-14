//! The constructor of the command of the docs group (COMP-5).
use crate::core::app::Cmd;
use crate::core::{docs, editor, find};

// COMP-5: the root wraps the command of a child of the docs group, or the command of the group,
// into its command for the group.
#[test]
fn the_command_of_the_docs_group_is_a_command_of_the_root() {
    assert!(matches!(
        Cmd::docs(editor::Cmd::Spare { bytes: 4 }),
        Cmd::Docs(docs::Cmd::Editor(editor::Cmd::Spare { bytes: 4 }))
    ));
    let titles = docs::Cmd::Find(find::Cmd::Titles { paths: Vec::new() });
    assert!(matches!(
        Cmd::docs(titles),
        Cmd::Docs(docs::Cmd::Find(find::Cmd::Titles { .. }))
    ));
}
