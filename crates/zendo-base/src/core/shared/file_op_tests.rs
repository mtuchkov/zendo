//! The plain data of the file actions of the tree.
use super::TreeAct;

// FILES-37, FILES-126: the popup before an action in a worktree view names the action: `D` on a
// folder is a delete, not a move.
#[test]
fn each_file_action_has_its_name() {
    let act = |what| TreeAct::File(Some("docs".into()), what);
    assert_eq!(act('d').name(), "delete");
    assert_eq!(act('D').name(), "delete");
    assert_eq!(act('r').name(), "rename");
    assert_eq!(act('m').name(), "move");
}
