//! The sequences of keys as a component (COMP-4): a model and its messages, and what each key is.
use super::{Key, KeyCode, KeyEvent, KeySeq, Keymap, Msg, Pane, Seq, Shown};
use crate::keys::KeyConfig;
use crate::keys::KeyModifiers;

fn press(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}

/// A key that reaches the sequences of `seqs` in `pane`: what it is.
fn key(
    seqs: &mut KeySeq,
    keys: &Keymap,
    pane: Pane,
    served: bool,
    takes: bool,
    k: KeyEvent,
) -> Seq {
    assert_eq!(seqs.update(Msg::Came, keys), Seq::None);
    seqs.update(
        Msg::Key {
            pane,
            served,
            takes,
            key: k,
        },
        keys,
    )
}

/// The keys `keys` one after the other in `pane`, the layer `code` over it or not: what each is.
fn run(keys: &Keymap, pane: Pane, code: bool, list: &[KeyEvent]) -> Vec<Seq> {
    let mut seqs = KeySeq::default();
    list.iter()
        .map(|k| key(&mut seqs, keys, pane, code, code, *k))
        .collect()
}

// NAV-19: the acceptance test `a_key_that_ends_no_sequence_does_nothing`: with the default keys of
// the pane `code`, `g` and `x` run no action, and the next `g d` runs `code.definition`.
#[test]
fn a_key_that_ends_no_sequence_does_nothing() {
    let keys = Keymap::defaults();
    let got = run(
        &keys,
        Pane::Read,
        true,
        &[press('g'), press('x'), press('g'), press('d')],
    );
    assert_eq!(
        got,
        [
            Seq::Waits,
            Seq::Dropped,
            Seq::Waits,
            Seq::Act(Pane::Code, "definition")
        ]
    );
}

// NAV-19: `esc` drops the sequence and does nothing else; a key alone goes on as before.
#[test]
fn esc_drops_the_sequence() {
    let keys = Keymap::defaults();
    let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(
        run(&keys, Pane::Read, false, &[press('g'), esc, press('j')]),
        [Seq::Waits, Seq::Dropped, Seq::None]
    );
}

// NAV-18, NAV-19, HIST-5: in a code file whose server is on the keys of `code` come first, and the
// others of read mode stay; elsewhere `g d` opens the link and `g g` goes to the top.
#[test]
fn the_layer_code_comes_first_in_a_sequence() {
    let keys = Keymap::defaults();
    let seq =
        |code: bool, second: char| run(&keys, Pane::Read, code, &[press('g'), press(second)])[1];
    assert_eq!(seq(true, 'd'), Seq::Act(Pane::Code, "definition"));
    assert_eq!(seq(true, 'y'), Seq::Act(Pane::Code, "type_definition"));
    assert_eq!(seq(true, 'i'), Seq::Act(Pane::Code, "implementations"));
    assert_eq!(seq(true, 'r'), Seq::Act(Pane::Code, "references"));
    assert_eq!(seq(true, 'g'), Seq::Act(Pane::Read, "top"));
    assert_eq!(seq(false, 'd'), Seq::Act(Pane::Read, "follow_link"));
    assert_eq!(seq(false, 'g'), Seq::Act(Pane::Read, "top"));
    assert_eq!(
        seq(false, 'y'),
        Seq::Dropped,
        "the keys of `code` count only where the server is on"
    );
}

// NAV-19: a key alone of a layer before the pane wins over a sequence of the pane that starts with
// it; a sequence that waits in another pane drops, and the key goes on there.
#[test]
fn a_key_alone_of_the_layer_wins_and_a_sequence_stays_in_its_pane() {
    let cfg: KeyConfig = toml::from_str("[code]\nreferences = [\"g\"]\n").unwrap();
    let (keys, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        run(&keys, Pane::Read, true, &[press('g')]),
        [Seq::None],
        "`g` of `code` alone"
    );
    let mut seqs = KeySeq::default();
    assert_eq!(
        key(&mut seqs, &keys, Pane::Read, false, false, press('g')),
        Seq::Waits
    );
    assert_eq!(
        key(&mut seqs, &keys, Pane::Tree, false, false, press('j')),
        Seq::None
    );
    assert_eq!(seqs, KeySeq::default(), "no sequence waits");
}

// NAV-27: in write mode a key that types starts no sequence: `g` and `d` are text, also in a code
// file whose server is on, where the layer `code` does not take a key that types.
#[test]
fn in_write_mode_a_key_that_types_starts_no_sequence() {
    let keys = Keymap::defaults();
    assert_eq!(
        run(&keys, Pane::Write, false, &[press('g'), press('d')]),
        [Seq::None, Seq::None]
    );
}

// NAV-39, NAV-18: with `g` alone for `read.top` from a keymap of the user, `g` is the top also in a
// code file: no sequence of `code` waits for it.
#[test]
fn a_key_alone_of_the_user_in_read_mode_works_in_a_code_file() {
    let cfg: KeyConfig = toml::from_str("[read]\ntop = [\"g\", \"home\"]\n").unwrap();
    let (keys, _) = Keymap::new(Some(&cfg), &KeyConfig::new());
    assert_eq!(run(&keys, Pane::Read, true, &[press('g')]), [Seq::None]);
    assert_eq!(keys.local(Pane::Read, &press('g')), Some("top"));
}

// NAV-18, NAV-19: the layer `code` is the one of the second key: a sequence that started in a code
// file and ends in a document without a server runs the action of read mode.
#[test]
fn the_layer_code_is_the_one_of_the_second_key() {
    let keys = Keymap::defaults();
    let mut seqs = KeySeq::default();
    assert_eq!(
        key(&mut seqs, &keys, Pane::Read, true, true, press('g')),
        Seq::Waits
    );
    assert_eq!(
        key(&mut seqs, &keys, Pane::Read, false, false, press('d')),
        Seq::Act(Pane::Read, "follow_link")
    );
}

// NAV-27, NAV-19: in write mode a sequence of `code` whose first key types nothing runs, also when
// its second key alone would type: the layer took the sequence at its first key.
#[test]
fn a_sequence_of_code_that_starts_with_a_key_that_types_nothing_runs_in_write_mode() {
    let cfg: KeyConfig = toml::from_str("[code]\ndefinition = \"ctrl-k d\"\n").unwrap();
    let (keys, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    let mut seqs = KeySeq::default();
    let ctrl_k = KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL);
    assert_eq!(
        key(&mut seqs, &keys, Pane::Write, true, true, ctrl_k),
        Seq::Waits
    );
    assert_eq!(
        key(&mut seqs, &keys, Pane::Write, true, false, press('d')),
        Seq::Act(Pane::Code, "definition")
    );
}

// NAV-19: a key that does not reach the sequences, as a key that an overlay or the hover takes,
// drops the sequence that waits; so does the mouse. The next key starts again.
#[test]
fn a_key_that_does_not_reach_the_sequences_drops_the_one_that_waits() {
    let keys = Keymap::defaults();
    let mut seqs = KeySeq::default();
    assert_eq!(
        key(&mut seqs, &keys, Pane::Read, false, false, press('g')),
        Seq::Waits
    );
    assert_eq!(
        seqs.update(Msg::Came, &keys),
        Seq::None,
        "a key that an overlay takes"
    );
    assert_eq!(
        key(&mut seqs, &keys, Pane::Read, false, false, press('g')),
        Seq::Waits,
        "`g` starts again, not `g g`"
    );
    assert_eq!(seqs.update(Msg::Drop, &keys), Seq::None);
    assert_eq!(seqs, KeySeq::default(), "the mouse drops it");
}

// NAV-19: while the first key of a sequence waits, the view gives it with the keys that can
// follow, the keys of `code` first where the layer stands over the pane; in another pane nothing.
// The status bar draws it (VIEW-1).
#[test]
fn the_view_gives_the_first_key_and_the_keys_that_can_follow() {
    let keys = Keymap::defaults();
    let mut seqs = KeySeq::default();
    assert_eq!(
        seqs.view(&keys, Pane::Read, true),
        Shown { waits: None },
        "no sequence waits"
    );
    assert_eq!(
        key(&mut seqs, &keys, Pane::Read, true, true, press('g')),
        Seq::Waits
    );
    let (first, then) = seqs
        .view(&keys, Pane::Read, true)
        .waits
        .expect("the sequence that waits");
    assert_eq!(first, Key::from_event(&press('g')));
    let names: Vec<&str> = then.iter().map(|(_, name)| *name).collect();
    let at = |name: &str| names.iter().position(|n| *n == name);
    assert!(
        at("definition").is_some() && at("definition") < at("top"),
        "the keys of `code` first, then those of read mode: {names:?}"
    );
    assert!(
        !seqs
            .view(&keys, Pane::Read, false)
            .waits
            .unwrap()
            .1
            .iter()
            .any(|(_, name)| *name == "definition"),
        "no layer, no keys of `code`"
    );
    assert_eq!(
        seqs.view(&keys, Pane::Tree, true),
        Shown { waits: None },
        "another pane"
    );
}

// NAV-19, NOTE-18: the second key of a sequence came while the sequence waited in its pane, and
// the root can tell it before the key ends the sequence; the first key came while none waited.
#[test]
fn the_second_key_came_while_the_sequence_waited() {
    let keys = Keymap::defaults();
    let mut seqs = KeySeq::default();
    seqs.update(Msg::Came, &keys);
    assert!(!seqs.waited_in(Pane::Read), "the first key");
    let first = Msg::Key {
        pane: Pane::Read,
        served: false,
        takes: false,
        key: press('g'),
    };
    assert_eq!(seqs.update(first, &keys), Seq::Waits);
    seqs.update(Msg::Came, &keys);
    assert!(seqs.waited_in(Pane::Read), "the second key");
    assert!(!seqs.waited_in(Pane::Tree), "another pane");
}
