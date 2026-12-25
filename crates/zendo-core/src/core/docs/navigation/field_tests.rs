//! The keys and the pastes of the one-line fields of the navigation group (TEXT-1, TEXT-3), alone
//! (COMP-4).
use crate::core::docs::navigation::Msg;
use crate::core::shared::field_msg::{FieldAt, FieldMsg};
use std::path::PathBuf;

/// The debug text of a message: `Msg` has no equality.
fn text(msg: &Msg) -> String {
    format!("{msg:?}")
}

// TEXT-3, FILES-11: a paste that comes as the key of the filter of the tree, or of the question
// about a file, goes into its field as a paste; the root gives these constructors the keys that
// the field did not take, so only a paste of a caller reaches this branch.
#[test]
fn a_paste_as_the_key_of_a_field_goes_into_the_field() {
    let paste = || FieldMsg::Paste("ab".into());
    let field = |at| Msg::Field { at, msg: paste() };
    assert_eq!(
        text(&Msg::tree_filter_key(paste(), None)),
        text(&field(FieldAt::Filter))
    );
    assert_eq!(
        text(&Msg::library_prompt(paste(), None, PathBuf::from("/r"))),
        text(&field(FieldAt::Prompt))
    );
}
