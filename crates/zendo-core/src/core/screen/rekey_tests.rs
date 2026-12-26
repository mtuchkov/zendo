//! The change of a key alone (COMP-4): each test gives the model and a message, and checks the
//! model and the out-messages.
use super::{
    Api, Choice, Cmd, FloatButton, Instant, Key, KeyFloat, KeySeq, KeyTarget, Keymap, KeysNow,
    Look, Msg, Names, Out, Pane, Rekey, Shown, hints, view,
};
use crate::keys;
use crate::keys::ACTIONS;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Color;
use zendo_test_support::testing;
use zendo_test_support::testing::screen::test_terminal;

/// The active panel of a test: the component only compares it.
type Panel = u8;

fn key(s: &str) -> KeySeq {
    KeySeq::parse(s).expect("a key")
}

/// The key `alt-b` of `toggle_tree`, whose keys are `alt-b` and `ctrl-shift-b`.
fn tree_key() -> KeyTarget {
    KeyTarget {
        pane: Pane::Global,
        action: "toggle_tree",
        key: key("alt-b"),
    }
}

fn names() -> Names {
    Names {
        agent: "Claude".into(),
        cli: "claude".into(),
    }
}

fn api() -> Api {
    Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: Some("low".into()),
        env: Default::default(),
    }
}

/// A model with its config, and the time of its steps.
fn rekey() -> (Rekey<Panel>, Instant) {
    let mut r = Rekey::default();
    let at = testing::now();
    r.update(
        Msg::Config("/tmp/config".into()),
        at,
        &Keymap::defaults(),
        None,
    );
    (r, at)
}

/// A message with the names of the agent, which the parent gives with a key and a click in the
/// float.
fn send(r: &mut Rekey<Panel>, msg: Msg<Panel>, at: Instant) -> Vec<Out> {
    r.update(msg, at, &Keymap::defaults(), Some(&names()))
}

/// Two clicks on the key `target` open the float (REKEY-1).
fn open(r: &mut Rekey<Panel>, target: KeyTarget, at: Instant) {
    send(r, Msg::Click { target, active: 1 }, at);
    let out = send(r, Msg::Click { target, active: 1 }, at);
    assert!(matches!(out[..], [Out::Opened]), "{out:?}");
}

fn press(r: &mut Rekey<Panel>, code: KeyCode, mods: KeyModifiers, at: Instant) -> Vec<Out> {
    send(r, Msg::Key(KeyEvent::new(code, mods)), at)
}

fn esc(r: &mut Rekey<Panel>, at: Instant) -> Vec<Out> {
    press(r, KeyCode::Esc, KeyModifiers::NONE, at)
}

// COMP-4, REKEY-1, REKEY-30: the first click makes the key a button, which goes back to text when
// the active panel changes; a click on the button opens the float.
#[test]
fn a_click_makes_a_button_and_a_second_click_opens_the_float() {
    let (mut r, at) = rekey();
    assert!(
        send(
            &mut r,
            Msg::Click {
                target: tree_key(),
                active: 1
            },
            at
        )
        .is_empty()
    );
    assert_eq!(r.view().button, Some(tree_key()));
    send(&mut r, Msg::Follow(1), at);
    assert_eq!(
        r.view().button,
        Some(tree_key()),
        "the same panel keeps the button"
    );
    send(&mut r, Msg::Follow(2), at);
    assert_eq!(
        r.view().button,
        None,
        "another panel: the button is text again"
    );
    send(
        &mut r,
        Msg::Click {
            target: tree_key(),
            active: 2,
        },
        at,
    );
    send(&mut r, Msg::NoButton, at);
    assert_eq!(
        r.view().button,
        None,
        "a click elsewhere takes the button back"
    );
    send(
        &mut r,
        Msg::Click {
            target: tree_key(),
            active: 2,
        },
        at,
    );
    let out = send(
        &mut r,
        Msg::Click {
            target: tree_key(),
            active: 2,
        },
        at,
    );
    assert!(matches!(out[..], [Out::Opened]), "{out:?}");
    assert_eq!(
        r.view(),
        Shown {
            button: None,
            rows: 8,
            float: Some(tree_key())
        }
    );
    assert_eq!(r.float().map(KeyFloat::target), Some(tree_key()));
}

// COMP-4, REKEY-2, REKEY-16: a free key asks the runtime to write the keys of the action; the
// answer gives the keymap to the parent, closes the float and says what changed.
#[test]
fn a_free_key_is_written_and_the_keymap_applies() {
    let (mut r, at) = rekey();
    open(&mut r, tree_key(), at);
    let out = press(&mut r, KeyCode::Char('t'), KeyModifiers::ALT, at);
    let keys = vec![key("alt-t"), key("ctrl-shift-b")];
    let write = Cmd::Write {
        config: "/tmp/config".into(),
        target: tree_key(),
        keys,
        word: "alt-b → alt-t".into(),
    };
    assert!(
        matches!(&out[..], [Out::Do(cmd)] if *cmd == write),
        "{out:?}"
    );
    assert!(r.float().is_some(), "the float waits for the write");
    let now = KeysNow {
        path: "/tmp/keymap.toml".into(),
        keys: Keymap::defaults(),
        problems: vec!["p".into()],
        file: None,
    };
    let mut legacy = Keymap::defaults();
    legacy.legacy = true;
    let result = Ok(Box::new(now));
    let out = r.update(
        Msg::Written {
            word: "alt-b → alt-t".into(),
            result,
        },
        at,
        &legacy,
        None,
    );
    let [
        Out::Keymap {
            keys,
            problems,
            file: None,
        },
        Out::Closed,
        Out::Flash(flash),
    ] = &out[..]
    else {
        panic!("{out:?}")
    };
    assert!(keys.legacy, "the keymap keeps the protocol of the terminal");
    assert_eq!(problems, &["p"]);
    assert_eq!(flash, "alt-b → alt-t, saved in /tmp/keymap.toml");
    assert!(r.float().is_none());
}

// COMP-4, REKEY-27: a failed write keeps the float open with the error.
#[test]
fn a_failed_write_keeps_the_float_with_the_error() {
    let (mut r, at) = rekey();
    open(&mut r, tree_key(), at);
    let out = send(
        &mut r,
        Msg::Written {
            word: "w".into(),
            result: Err("read-only".into()),
        },
        at,
    );
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(r.float().and_then(KeyFloat::message), Some("read-only"));
}

// COMP-4, REKEY-14, NAV-19: `esc` drops the first key of a sequence, and else closes the float
// and changes nothing.
#[test]
fn esc_drops_the_first_key_and_then_closes() {
    let (mut r, at) = rekey();
    let down = KeyTarget {
        pane: Pane::Read,
        action: "down",
        key: key("j"),
    };
    open(&mut r, down, at);
    let out = press(&mut r, KeyCode::Char('g'), KeyModifiers::NONE, at);
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(
        r.float().and_then(KeyFloat::first),
        Some(Key::parse("g").expect("g"))
    );
    assert!(esc(&mut r, at).is_empty(), "esc drops the first key");
    assert!(r.float().is_some_and(|f| f.first().is_none()));
    assert!(matches!(esc(&mut r, at)[..], [Out::Closed]));
    assert!(r.float().is_none());
}

// COMP-4, REKEY-3, REKEY-5, REKEY-11: a clash keeps the old key and shows why with the
// suggestions of the rules, and asks the model; only the answer of the open question replaces
// them, with the checked keys of the model.
#[test]
fn a_clash_asks_the_model_and_takes_only_its_last_answer() {
    let (mut r, at) = rekey();
    send(&mut r, Msg::Api(Some(api())), at);
    open(&mut r, tree_key(), at);
    let out = press(&mut r, KeyCode::Tab, KeyModifiers::NONE, at);
    let [
        Out::Do(Cmd::Ask {
            generation, prompt, ..
        }),
    ] = &out[..]
    else {
        panic!("{out:?}")
    };
    assert!(
        prompt.contains("toggle_tree") && prompt.contains("[global]"),
        "{prompt}"
    );
    let f = r.float().expect("the float stays");
    assert!(
        f.message().is_some_and(|m| m.contains("next_pane")),
        "{:?}",
        f.message()
    );
    assert!(
        !f.suggestions().is_empty() && !f.from_model(),
        "the rules first"
    );
    let old = Some("alt-y".to_string());
    send(
        &mut r,
        Msg::Answer {
            generation: generation - 1,
            text: old,
        },
        at,
    );
    assert!(
        !r.float().is_some_and(KeyFloat::from_model),
        "an older answer goes"
    );
    send(
        &mut r,
        Msg::Answer {
            generation: *generation,
            text: Some("- alt-y\nalt-u".into()),
        },
        at,
    );
    let f = r.float().expect("the float");
    assert!(f.from_model());
    assert_eq!(f.suggestions(), &[key("alt-y"), key("alt-u")]);
}

// COMP-4, REKEY-13: with no API the rules suggest keys, and no question goes.
#[test]
fn a_clash_without_an_api_asks_nothing() {
    let (mut r, at) = rekey();
    open(&mut r, tree_key(), at);
    assert!(press(&mut r, KeyCode::Tab, KeyModifiers::NONE, at).is_empty());
    assert!(r.float().is_some_and(|f| !f.suggestions().is_empty()));
}

// COMP-4, REKEY-12, REKEY-25, REKEY-29, REKEY-31: `[add]` puts the key first, a suggested key is a
// key to take, `[remove]` writes the keys without the key, but not the last key of a frequent
// action.
#[test]
fn the_buttons_of_the_float_change_the_keys() {
    let (mut r, at) = rekey();
    open(&mut r, tree_key(), at);
    send(&mut r, Msg::Press(FloatButton::Choice(Choice::Add)), at);
    let out = send(
        &mut r,
        Msg::Press(FloatButton::Suggestion(key("alt-t"))),
        at,
    );
    let added = vec![key("alt-t"), key("alt-b"), key("ctrl-shift-b")];
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Write { keys, word, .. })] if *keys == added && word == "toggle_tree: alt-t added"),
        "{out:?}"
    );
    let out = send(&mut r, Msg::Press(FloatButton::Remove), at);
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Write { keys, .. })] if *keys == [key("ctrl-shift-b")]),
        "{out:?}"
    );
    // A frequent action with one key keeps it.
    let map = Keymap::defaults();
    let one = ACTIONS
        .iter()
        .find(|a| keys::frequent(a.pane, a.name) && map.keys_of(a.pane, a.name).len() == 1);
    let one = one.expect("a frequent action with one key");
    let last = KeyTarget {
        pane: one.pane,
        action: one.name,
        key: map.keys_of(one.pane, one.name)[0],
    };
    open(&mut r, last, at);
    assert!(send(&mut r, Msg::Press(FloatButton::Remove), at).is_empty());
    assert!(
        r.float()
            .and_then(KeyFloat::message)
            .is_some_and(|m| m.contains("is the last key of"))
    );
}

// COMP-4, VIEW-1, REKEY-11, REKEY-26: the float draws the action and its keys, and the rows that
// the parent lays for it are the rows that it draws; its buttons are places for the mouse.
#[test]
fn the_float_draws_its_rows_and_buttons() {
    let (mut r, at) = rekey();
    open(&mut r, tree_key(), at);
    press(&mut r, KeyCode::Tab, KeyModifiers::NONE, at);
    let look = Look {
        fg: Color::White,
        bg: Color::Black,
        dim: Color::Gray,
        acc: Color::Cyan,
        acc2: Color::Yellow,
        del: Color::Red,
        panel: Color::Black,
    };
    let f = r.float().expect("the float");
    let target = f.target();
    let of_action = Keymap::defaults().keys_of(target.pane, target.action);
    let (lines, _) = view::lines(f, &look, &of_action, "help", false);
    assert_eq!(
        usize::from(r.view().rows),
        lines.len(),
        "the view gives the rows that the float draws"
    );
    let mut terminal = test_terminal(80, 20);
    let area = Rect {
        x: 0,
        y: 0,
        width: 80,
        height: 20,
    };
    let mut buttons = Vec::new();
    let frame = terminal
        .draw(|f| buttons = r.draw(f, area, &look, &of_action, &names(), at))
        .expect("a draw");
    let text: String = frame.buffer.content().iter().map(|c| c.symbol()).collect();
    assert!(
        text.contains("toggle_tree") && text.contains("the hints and the help show the first key"),
        "{text}"
    );
    assert!(
        buttons.iter().any(|(_, b)| *b == FloatButton::Remove),
        "{buttons:?}"
    );
    assert!(
        buttons
            .iter()
            .any(|(_, b)| matches!(b, FloatButton::Suggestion(_))),
        "{buttons:?}"
    );
}

// REKEY-7, NAV-19: a line of the answer of the model is one key; two keys with a space are a
// sequence only where its first key starts a sequence of the pane of the action, else they are two
// keys; a line that does not parse gives its words.
#[test]
fn a_line_of_two_keys_is_a_sequence_only_where_one_can_start() {
    let g = |k: Key| k == Key::parse("g").expect("g");
    let keys = hints::answer_keys("alt-t f7\ng x\n- alt-y\n`f8`, alt-u.", g);
    assert_eq!(keys, ["alt-t", "f7", "g x", "alt-y", "f8", "alt-u"]);
    assert_eq!(hints::answer_keys("1. alt-t", |_| false), ["1", "alt-t"]);
}
