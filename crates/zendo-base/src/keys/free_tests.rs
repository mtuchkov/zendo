use super::{
    Clash, KeyCode, KeySeq, Keymap, Pane, begins, checked, clash, frequent, related, suggest,
};
use crate::keys::KeyConfig;

fn key(s: &str) -> KeySeq {
    KeySeq::parse(s).expect("a key")
}

/// WIZARD-10, REKEY-3: a key of another action of the pane clashes.
#[test]
fn a_key_of_another_action_of_the_pane_clashes() {
    let map = Keymap::defaults();
    let owner = map
        .owner(Pane::Read, key("j"))
        .expect("j has an action in read");
    assert_eq!(
        clash(&map, Pane::Read, "ask", key("j")),
        Some(Clash::Taken(Pane::Read, owner, key("j")))
    );
}

/// WIZARD-10, REKEY-3: a global key clashes for an action of a pane, and a key of any pane for a
/// global action.
#[test]
fn global_keys_clash_in_every_pane() {
    let map = Keymap::defaults();
    assert_eq!(
        clash(&map, Pane::Read, "ask", key("tab")),
        Some(Clash::Taken(Pane::Global, "next_pane", key("tab")))
    );
    let k = key("alt-shift-h");
    let owner = map
        .owner(Pane::Read, k)
        .expect("alt-shift-h has an action in read");
    assert_eq!(
        clash(&map, Pane::Global, "toggle_tree", k),
        Some(Clash::Taken(Pane::Read, owner, k))
    );
}

/// WIZARD-10: where the user types text, a key without ctrl or alt clashes.
#[test]
fn a_plain_char_clashes_where_the_user_types() {
    let map = Keymap::defaults();
    assert_eq!(
        clash(&map, Pane::Write, "bold", key("x")),
        Some(Clash::Text)
    );
    assert_eq!(clash(&map, Pane::Chat, "send", key("X")), Some(Clash::Text));
    assert_eq!(
        clash(&map, Pane::Global, "toggle_tree", key("x")),
        Some(Clash::Text)
    );
    assert_eq!(clash(&map, Pane::Write, "bold", key("f11")), None);
}

/// REKEY-28: `esc` is no new key.
#[test]
fn esc_is_never_free() {
    let map = Keymap::defaults();
    assert_eq!(clash(&map, Pane::Read, "ask", key("esc")), Some(Clash::Esc));
}

/// REKEY-2: a free key and the key of the action itself do not clash.
#[test]
fn a_free_key_and_the_own_key_do_not_clash() {
    let map = Keymap::defaults();
    assert_eq!(clash(&map, Pane::Global, "toggle_tree", key("alt-t")), None);
    assert_eq!(clash(&map, Pane::Global, "toggle_tree", key("alt-b")), None);
}

/// REKEY-11, WIZARD-10: the rules suggest only free keys, first with the char of the pressed key.
#[test]
fn the_rules_suggest_free_keys_near_the_pressed_key() {
    let map = Keymap::defaults();
    let near = [key("alt-b"), key("tab")];
    let got = suggest(&map, Pane::Global, "toggle_tree", &near, 3);
    assert_eq!(got.len(), 3);
    assert!(
        got.iter()
            .all(|k| clash(&map, Pane::Global, "toggle_tree", *k).is_none()),
        "{got:?}"
    );
    assert_eq!(
        got[0],
        key("alt-B"),
        "the letter of the old key first: {got:?}"
    );
    assert!(
        got.iter().all(|k| k.first.code != KeyCode::Tab),
        "no tab with a modifier: {got:?}"
    );
}

/// REKEY-7: a suggested key goes through the same rules.
#[test]
fn checked_drops_the_keys_that_clash() {
    let map = Keymap::defaults();
    let got = checked(
        &map,
        Pane::Write,
        "bold",
        &["j", "tab", "alt-y", "nonsense", "alt-y"],
    );
    assert_eq!(got, vec![key("alt-y")]);
}

/// REKEY-31, PANES-18: the actions of the hints of the status bar are frequently used.
#[test]
fn the_hint_actions_are_frequent() {
    assert!(frequent(Pane::Global, "toggle_tree"));
    assert!(frequent(Pane::Read, "ask"));
    assert!(!frequent(Pane::Read, "peek_disk"));
}

/// REKEY-16: a key goes to the config as text that parses back to the same key.
#[test]
fn a_key_spec_parses_back() {
    for s in [
        "g d",
        "ctrl-k ctrl-c",
        "j",
        "J",
        "+",
        "alt-b",
        "ctrl-shift-b",
        "ctrl-b",
        "shift-down",
        "alt-shift-left",
        "f6",
        "enter",
        "space",
        "pageup",
        "backspace",
        "alt-]",
        "ctrl-+",
    ] {
        let k = key(s);
        assert_eq!(KeySeq::parse(&k.spec()), Ok(k), "{s} → {}", k.spec());
    }
}

/// REKEY-29: an empty list in a layer leaves the action without a key.
#[test]
fn an_empty_list_removes_the_keys() {
    let cfg: KeyConfig = toml::from_str("[read]\nask = []\n").expect("toml");
    let (map, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(map.key(Pane::Read, "ask"), None);
}

/// NAV-18, NAV-20, REKEY-3: the layer `code` stands over `read` and `write`: a key of `code`
/// clashes for an action of read mode or write mode, as it would hide it in a code file; a key of
/// write mode or of `selection` clashes for an action of `code`, which write mode keeps; a key of
/// read mode is free for `code`, which hides it on purpose, as `g d` and `K` do.
#[test]
fn the_keys_of_code_clash_with_read_and_write() {
    let map = Keymap::defaults();
    assert_eq!(
        clash(&map, Pane::Read, "ask", key("f12")),
        Some(Clash::Taken(Pane::Code, "definition", key("f12")))
    );
    assert_eq!(
        clash(&map, Pane::Write, "bold", key("f12")),
        Some(Clash::Taken(Pane::Code, "definition", key("f12")))
    );
    let save = map
        .owner(Pane::Write, key("ctrl-b"))
        .expect("ctrl-b has an action in write");
    assert_eq!(
        clash(&map, Pane::Code, "references", key("ctrl-b")),
        Some(Clash::Taken(Pane::Write, save, key("ctrl-b")))
    );
    assert!(
        related(Pane::Code).contains(&Pane::Selected),
        "a key of `selection` comes before the layer in write mode"
    );
    assert!(
        map.owner(Pane::Read, key("J")).is_some(),
        "J selects down in read mode"
    );
    assert_eq!(
        clash(&map, Pane::Code, "references", key("J")),
        None,
        "a key of `code` hides a key of read mode"
    );
    assert_eq!(
        map.owner(Pane::Code, key("K")),
        Some("hover"),
        "K hides select up of read mode (NAV-20)"
    );
}

/// NAV-19, REKEY-3: a key alone clashes with a sequence that starts with it, and a sequence with a
/// key alone that is its first key; the float waits for a second key after the first key of a
/// sequence where the action works.
#[test]
fn a_key_alone_clashes_with_a_sequence_that_starts_with_it() {
    let map = Keymap::defaults();
    let got = clash(&map, Pane::Read, "ask", key("g"));
    assert!(
        matches!(got, Some(Clash::Taken(Pane::Read, _, k)) if k.first == key("g").first && k.is_seq()),
        "{got:?}"
    );
    assert_eq!(
        clash(&map, Pane::Tree, "search", key("g x")),
        Some(Clash::Taken(Pane::Tree, "top", key("g")))
    );
    assert_eq!(
        clash(&map, Pane::Read, "ask", key("g x")),
        None,
        "a new sequence of `g`"
    );
    assert_eq!(
        clash(&map, Pane::Read, "ask", key("g g")),
        Some(Clash::Taken(Pane::Read, "top", key("g g")))
    );
    assert_eq!(
        clash(&map, Pane::Read, "top", key("g")).map(|c| c.text(key("g"))),
        Some("g d: read · follow_link".to_string())
    );
    assert!(begins(&map, Pane::Read, key("g").first) && begins(&map, Pane::Code, key("g").first));
    assert!(!begins(&map, Pane::Tree, key("g").first) && !begins(&map, Pane::Read, key("j").first));
}

/// NAV-38, NAV-19, REKEY-3: the float waits for a second key only where a sequence works, and a sequence
/// where it cannot work, or that starts with a key that types where the user types, clashes.
#[test]
fn a_sequence_clashes_where_it_cannot_work() {
    let map = Keymap::defaults();
    let g = key("g").first;
    assert!(
        !begins(&map, Pane::Global, g)
            && !begins(&map, Pane::List, g)
            && !begins(&map, Pane::Selected, g)
    );
    assert!(begins(&map, Pane::Read, g));
    assert_eq!(
        clash(&map, Pane::List, "down", key("g j")),
        Some(Clash::Sequence(Pane::List))
    );
    assert!(
        clash(&map, Pane::List, "down", key("g j"))
            .unwrap()
            .text(key("g j"))
            .contains("works only in")
    );
    assert_eq!(
        clash(&map, Pane::Write, "bold", key("enter b")),
        Some(Clash::Sequence(Pane::Write))
    );
    assert_eq!(clash(&map, Pane::Write, "bold", key("ctrl-k b")), None);
}

/// NAV-38, NAV-27: in write mode the float takes `g` as one key, though `code` has sequences of `g`:
/// a sequence there needs a first key that types nothing.
#[test]
fn the_float_waits_for_no_second_key_after_a_key_that_types() {
    let map = Keymap::defaults();
    assert!(!begins(&map, Pane::Write, key("g").first));
}
