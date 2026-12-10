//! The file tree of the library without an app (COMP-4).
use super::*;

// COMP-4, FILES-73: a view that the user picks, or the next one, is the name that the
// state keeps; a key that only moves in the tree is used, another one goes back to the parent.
#[test]
fn the_tree_changes_by_its_messages() {
    let mut f = Files::default();
    assert!(matches!(&f.tree_update(Msg::PickView(View::Notes))[..], [Out::View(name)] if *name == View::Notes.name()));
    assert!(matches!(&f.tree_update(Msg::NextView(Instant::now()))[..], [Out::View(name)] if *name != View::Notes.name()));
    assert!(f.tree_update(Msg::Key(crate::keys::TreeAct::Down)).is_empty(), "a move in the tree");
    assert!(matches!(&f.tree_update(Msg::Key(crate::keys::TreeAct::Close))[..], [Out::Unused]));
    assert!(matches!(&f.tree_update(Msg::Activate)[..], [Out::Picked(Picked::Nothing)]), "no row");
}

// COMP-4, FILES-11: the name filter of the tree opens with its key and closes by its message.
#[test]
fn the_name_filter_closes_by_its_message() {
    let mut f = Files::default();
    f.tree_update(Msg::Key(crate::keys::TreeAct::Search));
    assert!(f.filtering());
    f.tree_update(Msg::CloseFilter);
    assert!(!f.filtering());
}
