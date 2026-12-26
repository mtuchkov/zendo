use crate::core::ui::status_keys::group_label;

// The status bar names a group of keys at once: `h/j/k/l cursor`, `^⇧h/j/k/l select`.
#[test]
fn a_group_of_keys_has_one_label() {
    assert_eq!(group_label(&["h", "j", "k", "l"]), "h/j/k/l");
    assert_eq!(group_label(&["^⇧h", "^⇧j", "^⇧k", "^⇧l"]), "^⇧h/j/k/l");
    assert_eq!(group_label(&["a", "^b"]), "a/^b");
}
