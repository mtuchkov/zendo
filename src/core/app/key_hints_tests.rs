use super::*;

// REKEY-7, NAV-19: a line of the answer of the model is one key; two keys with a space are a
// sequence only where its first key starts a sequence of the pane of the action, else they are two
// keys; a line that does not parse gives its words.
#[test]
fn a_line_of_two_keys_is_a_sequence_only_where_one_can_start() {
    let g = |k: crate::keys::Key| k == crate::keys::Key::parse("g").unwrap();
    assert_eq!(answer_keys("alt-t f7\ng x\n- alt-y\n`f8`, alt-u.", g), ["alt-t", "f7", "g x", "alt-y", "f8", "alt-u"]);
    assert_eq!(answer_keys("1. alt-t", |_| false), ["1", "alt-t"]);
}
