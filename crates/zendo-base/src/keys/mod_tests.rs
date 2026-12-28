use super::{
    ACTIONS, DEFAULT_KEYMAP, Group, Key, KeyCode, KeyConfig, KeyEvent, KeyModifiers, KeySeq,
    Keymap, Pane,
};

fn ev(code: KeyCode, m: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, m)
}

#[test]
fn keys_parse_and_match_events() {
    let k = Keymap::defaults();
    let (no, sh, ctrl, alt) = (
        KeyModifiers::NONE,
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
    );
    let cs = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
    let cases = [
        (Pane::Read, KeyCode::Char('J'), sh, Some("select_down"), ""),
        (Pane::Read, KeyCode::Char('J'), no, Some("select_down"), ""),
        (Pane::Read, KeyCode::Down, sh, Some("select_down"), ""),
        (Pane::Read, KeyCode::Char('+'), sh, Some("add_to_chat"), ""),
        // ctrl-b is bold in write; ctrl-shift-b is the tree in both modes.
        (Pane::Write, KeyCode::Char('b'), ctrl, Some("bold"), ""),
        (Pane::Write, KeyCode::Char('B'), cs, Some("toggle_tree"), ""),
        (Pane::Read, KeyCode::Char('b'), cs, Some("toggle_tree"), ""),
        // ctrl-shift-hjkl select in both modes.
        (Pane::Read, KeyCode::Char('J'), cs, Some("select_down"), ""),
        (Pane::Write, KeyCode::Char('h'), cs, Some("select_left"), ""),
        (Pane::Write, KeyCode::Char('c'), ctrl, Some("copy"), ""),
        (Pane::Tree, KeyCode::Char('q'), ctrl, Some("quit"), ""),
        // ctrl-shift and an arrow selects a char, as ctrl-shift-h j k l; alt-shift and an arrow, a word.
        (Pane::Write, KeyCode::Left, cs, Some("select_left"), ""),
        (Pane::Chat, KeyCode::Enter, alt, Some("send_now"), ""),
        (Pane::Chat, KeyCode::Enter, sh, Some("newline"), ""),
        // TEXT-19, TEXT-22: enter parts the paragraph; ctrl-j and shift-enter go on with it;
        // ctrl-enter opens the link; ctrl-shift-j still selects.
        (Pane::Write, KeyCode::Enter, no, Some("newline"), ""),
        (Pane::Write, KeyCode::Enter, sh, Some("line_end"), ""),
        (Pane::Write, KeyCode::Char('j'), ctrl, Some("line_end"), ""),
        (Pane::Write, KeyCode::Enter, ctrl, Some("open_link"), ""),
        (Pane::Write, KeyCode::Char('J'), cs, Some("select_down"), ""),
        (
            Pane::Write,
            KeyCode::Char('x'),
            no,
            None,
            "a letter in write mode is text",
        ),
    ];
    for (pane, code, m, want, why) in cases {
        assert_eq!(
            k.action(pane, &ev(code, m)),
            want,
            "{pane:?} {code:?} {m:?} {why}"
        );
    }
    for s in [
        "ctrl-b",
        "alt-i",
        "shift-down",
        "ctrl-shift-left",
        "f5",
        "space",
        "J",
        "+",
        "pageup",
    ] {
        assert!(Key::parse(s).is_ok(), "{s}");
    }
    assert_eq!(Key::parse("shift-j").unwrap(), Key::parse("J").unwrap());
    assert!(Key::parse("ctrl-nope").is_err());
}

// A modifier with nothing after it is no key; `ctrl--` is ctrl and `-`; the names of the
// modifiers have any case, and Shift stays with ctrl and a letter.
#[test]
fn a_bare_modifier_a_dash_and_mixed_case_parse() {
    let key = |code, ctrl, alt, shift| Key {
        code,
        ctrl,
        alt,
        shift,
    };
    for bare in ["ctrl-", "alt-", "shift-"] {
        assert!(Key::parse(bare).is_err(), "{bare}");
    }
    let cases = [
        ("ctrl--", key(KeyCode::Char('-'), true, false, false)),
        ("Ctrl-Shift-x", key(KeyCode::Char('x'), true, false, true)),
        ("CTRL-a", key(KeyCode::Char('a'), true, false, false)),
        ("Alt-Shift-B", key(KeyCode::Char('B'), false, true, false)),
    ];
    for (text, want) in cases {
        assert_eq!(Key::parse(text), Ok(want), "{text}");
    }
}

#[test]
fn the_config_changes_keys_and_reports_problems() {
    let cfg: KeyConfig = toml::from_str(
        r#"
            [read]
            add_to_chat = "m"
            select_down = ["ctrl-j", "nonsense-key"]
            fly = "f"
            [nowhere]
            x = "x"
            "#,
    )
    .unwrap();
    let (k, problems) = Keymap::new(None, &cfg);
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('m'), KeyModifiers::NONE)),
        Some("add_to_chat")
    );
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('+'), KeyModifiers::NONE)),
        None,
        "the custom keys replace the defaults"
    );
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('j'), KeyModifiers::CONTROL)),
        Some("select_down")
    );
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert_eq!(k.label(Pane::Read, "down"), "j · ↓");
}

// NOTE-17, NOTE-18, NOTE-25, PANES: the ctrl-shift keys work in read mode and in write mode.
#[test]
fn ctrl_shift_keys_work_in_both_modes() {
    let k = Keymap::defaults();
    let cs = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
    for pane in [Pane::Read, Pane::Write] {
        assert_eq!(
            k.action(pane, &ev(KeyCode::Left, cs)),
            Some("select_left"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Down, cs)),
            Some("select_down"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('L'), cs)),
            Some("select_right"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('S'), cs)),
            Some("say"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('A'), cs)),
            Some("add_to_chat"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('C'), cs)),
            Some("chat"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('+'), cs)),
            None,
            "the terminal zooms: {pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('='), cs)),
            None,
            "the terminal zooms: {pane:?}"
        );
    }
    assert_eq!(
        k.action(
            Pane::Write,
            &ev(KeyCode::Left, KeyModifiers::ALT | KeyModifiers::SHIFT)
        ),
        Some("select_word_left")
    );
    assert_eq!(
        k.first(Pane::Read, "add_to_chat"),
        "alt-a",
        "the key of every terminal comes first"
    );
    assert_eq!(
        k.action(Pane::Write, &ev(KeyCode::Char('k'), KeyModifiers::CONTROL)),
        None,
        "ctrl-k does not open the chat"
    );
}

// PANES-17: the default keys come from the keymap file that zendo ships: every action is in it, and
// nothing else.
#[test]
fn the_default_keymap_file_names_every_action() {
    let file: KeyConfig = toml::from_str(DEFAULT_KEYMAP).expect("the default keymap parses");
    for a in ACTIONS {
        let keys = file
            .get(a.pane.name())
            .and_then(|m| m.get(a.name))
            .unwrap_or_else(|| panic!("{}.{} is not in the keymap file", a.pane.name(), a.name));
        assert!(
            !keys.list().is_empty(),
            "{}.{} has no key",
            a.pane.name(),
            a.name
        );
    }
    let (_, problems) = Keymap::new(Some(&file), &KeyConfig::new());
    assert!(problems.is_empty(), "{problems:?}");
}

// PANES-23: a keymap file of the user changes the defaults, and `[keys]` of the config changes the file.
#[test]
fn a_user_keymap_file_then_the_config_change_keys() {
    let file: KeyConfig = toml::from_str("[read]\ndown = [\"n\"]\nup = [\"p\"]\n").unwrap();
    let cfg: KeyConfig = toml::from_str("[read]\nup = \"u\"\n").unwrap();
    let (k, problems) = Keymap::new(Some(&file), &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('n'), KeyModifiers::NONE)),
        Some("down")
    );
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('u'), KeyModifiers::NONE)),
        Some("up")
    );
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('p'), KeyModifiers::NONE)),
        None,
        "the config wins over the file"
    );
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('l'), KeyModifiers::NONE)),
        Some("right"),
        "the rest keeps the defaults"
    );
}

// NOTE-17: alt-shift and h or l (or an arrow) selects a word, in read mode, write mode and the chat.
#[test]
fn alt_shift_hl_select_words_everywhere() {
    let k = Keymap::defaults();
    let a = KeyModifiers::ALT | KeyModifiers::SHIFT;
    for pane in [Pane::Read, Pane::Write, Pane::Chat] {
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('H'), a)),
            Some("select_word_left"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('L'), a)),
            Some("select_word_right"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Right, a)),
            Some("select_word_right"),
            "{pane:?}"
        );
    }
    for pane in [Pane::Read, Pane::Write] {
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('J'), a)),
            Some("select_down"),
            "{pane:?}"
        );
        assert_eq!(
            k.action(pane, &ev(KeyCode::Char('K'), a)),
            Some("select_up"),
            "{pane:?}"
        );
    }
}

// PANES-24: two actions of one pane with one key are a problem; the default keymap has none.
#[test]
fn a_key_of_two_actions_is_a_problem() {
    let cfg: KeyConfig = toml::from_str("[read]\ncopy = \"m\"\nask = \"m\"\n").unwrap();
    let (_, problems) = Keymap::new(None, &cfg);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("ask") && p.contains("copy") && p.contains("also the key of")),
        "{problems:?}"
    );
    let file: KeyConfig =
        toml::from_str("[write]\ncut = [\"ctrl-s\"]\nbold = [\"ctrl-s\"]\n").unwrap();
    let (_, problems) = Keymap::new(Some(&file), &KeyConfig::new());
    assert!(
        problems.iter().any(|p| p.contains("^s is also the key of")),
        "{problems:?}"
    );
    assert!(
        Keymap::new(None, &KeyConfig::new()).1.is_empty(),
        "the defaults have no conflict"
    );
}

// PANES-25, NOTE-17: without the kitty keyboard protocol ctrl-shift-h j k l come as ctrl-h j k l, and select.
#[test]
fn without_the_kitty_protocol_ctrl_hjkl_select() {
    let mut k = Keymap::defaults();
    k.legacy = true;
    for pane in [Pane::Read, Pane::Write] {
        for (c, act) in [
            ('h', "select_left"),
            ('j', "select_down"),
            ('k', "select_up"),
            ('l', "select_right"),
        ]
        .into_iter()
        .filter(|(c, _)| pane == Pane::Read || *c != 'j')
        {
            assert_eq!(
                k.action(pane, &ev(KeyCode::Char(c), KeyModifiers::CONTROL)),
                Some(act),
                "{pane:?} ^{c}"
            );
        }
    }
    assert_eq!(
        k.action(Pane::Write, &ev(KeyCode::Char('b'), KeyModifiers::CONTROL)),
        Some("bold"),
        "a key of its own wins"
    );
    // TEXT-22: in write mode ctrl-j is `line_end`, its own key; shift-down still selects.
    assert_eq!(
        k.action(Pane::Write, &ev(KeyCode::Char('j'), KeyModifiers::CONTROL)),
        Some("line_end"),
        "a key of its own wins"
    );
    assert_eq!(
        k.action(Pane::Write, &ev(KeyCode::Down, KeyModifiers::SHIFT)),
        Some("select_down")
    );
    assert_eq!(
        k.action(Pane::Write, &ev(KeyCode::Char('s'), KeyModifiers::CONTROL)),
        Some("say"),
        "ctrl-shift-s, as no save key is in the way"
    );
}

// PANES-32: ctrl-c is copy, not quit: no pane quits on ctrl-c.
#[test]
fn ctrl_c_does_not_quit() {
    let k = Keymap::defaults();
    for pane in Pane::ALL {
        assert_ne!(
            k.action(pane, &ev(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some("quit"),
            "{pane:?}"
        );
    }
    assert!(
        !k.label(Pane::Global, "quit").contains("^c"),
        "{}",
        k.label(Pane::Global, "quit")
    );
}

// PANES-30: the keymap file shows the actions of each pane in groups, in the order of the help: a
// `# <group>` line, then the actions of that group.
#[test]
fn the_keymap_file_groups_the_actions_as_the_help_does() {
    let mut pane = "";
    let mut group: Option<Group> = None;
    let mut in_file = Vec::new();
    for line in DEFAULT_KEYMAP.lines().map(str::trim) {
        if let Some(p) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            (pane, group) = (p, None);
        } else if let Some(g) = line
            .strip_prefix("# ")
            .and_then(|l| Group::ALL.into_iter().find(|g| g.name() == l))
        {
            group = Some(g);
        } else if let Some((name, _)) = line.split_once(" = ").filter(|_| !line.starts_with('#')) {
            in_file.push((pane.to_string(), group.map(Group::name), name.to_string()));
        }
    }
    let actions: Vec<_> = ACTIONS
        .iter()
        .map(|a| {
            (
                a.pane.name().to_string(),
                Some(a.group.name()),
                a.name.to_string(),
            )
        })
        .collect();
    assert_eq!(in_file, actions);
}

// PANES-30: the actions of one group of a pane come one after the other, so that each group has one heading.
#[test]
fn each_group_of_a_pane_has_one_place() {
    for pane in Pane::ALL {
        let mut groups: Vec<Group> = ACTIONS
            .iter()
            .filter(|a| a.pane == pane)
            .map(|a| a.group)
            .collect();
        groups.dedup();
        let mut once = groups.clone();
        once.sort();
        once.dedup();
        assert_eq!(groups.len(), once.len(), "{pane:?}: {groups:?}");
    }
}

// SESSIONS-23: the agent sessions count from 0. A keymap of the user from before, with `session_1`
// to `session_5` and no `session_0`, gets a problem that says so; `session_5` is no action now.
#[test]
fn the_old_session_numbers_get_a_problem() {
    let old: KeyConfig =
        toml::from_str("[global]\nsession_1 = \"f6\"\nsession_5 = \"f10\"\n").unwrap();
    let (_, problems) = Keymap::new(None, &old);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("count from 0") && p.contains("session_0")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("session_5") && p.contains("session_4")),
        "{problems:?}"
    );
    let new: KeyConfig =
        toml::from_str("[global]\nsession_0 = \"f6\"\nsession_1 = \"f7\"\n").unwrap();
    let (_, problems) = Keymap::new(None, &new);
    assert!(problems.is_empty(), "{problems:?}");
}

// NAV-9: `F12` is the default key of `code.definition`, and no other action of `code` or of the
// panes under it has it.
#[test]
fn f12_opens_the_definition() {
    let k = Keymap::defaults();
    let f12 = ev(KeyCode::F(12), KeyModifiers::NONE);
    assert_eq!(k.action(Pane::Code, &f12), Some("definition"));
    for pane in [Pane::Read, Pane::Write, Pane::Global] {
        assert_eq!(k.action(pane, &f12), None, "{pane:?}");
    }
}

// NAV-19, NAV-39: a key of the keymap can be a sequence of two keys with a space; a key alone and
// a sequence that starts with it in one pane are a problem, and the key of the user wins over the
// sequences of the defaults.
#[test]
fn a_key_can_be_a_sequence_of_two_keys() {
    let g = Key::parse("g").unwrap();
    assert_eq!(
        KeySeq::parse("g d").map(|s| s.spec()),
        Ok("g d".to_string())
    );
    assert_eq!(
        KeySeq::parse("ctrl-k  ctrl-c").map(|s| s.label()),
        Ok("^k ^c".to_string())
    );
    assert!(KeySeq::parse("g d x").is_err(), "two keys at most");
    let cfg: KeyConfig = toml::from_str("[tree]\ntop = [\"g g\"]\nbottom = [\"g\"]\n").unwrap();
    let (_, problems) = Keymap::new(None, &cfg);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("start with the same key")),
        "{problems:?}"
    );
    let cfg: KeyConfig = toml::from_str("[read]\ntop = [\"g\"]\n").unwrap();
    let (k, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('g'), KeyModifiers::NONE)),
        Some("top")
    );
    assert!(
        !k.begins(Pane::Read, g) && k.follows(Pane::Read, g).is_empty(),
        "the `g` of the user takes the place of `g d` and `g g`"
    );
    let d = Keymap::defaults();
    assert_eq!(
        d.action(Pane::Read, &ev(KeyCode::Char('g'), KeyModifiers::NONE)),
        None,
        "`g` alone starts a sequence"
    );
    let names: Vec<(String, &str)> = d
        .follows(Pane::Read, g)
        .into_iter()
        .map(|(k, n)| (k.label(), n))
        .collect();
    assert_eq!(
        names,
        [("g".to_string(), "top"), ("d".to_string(), "follow_link")],
        "the keys that can follow, in the order of the help"
    );
}

// NAV-20, HIST-5, NAV-9, JUMP-6: the default keys of `code` and of the history; `K` is the hover in
// `code` and stays select up in `read`, and no other action of the panes under `code` has the new
// keys.
#[test]
fn the_default_keys_of_code_and_of_the_history() {
    let k = Keymap::defaults();
    let seq = |s: &str| KeySeq::parse(s).unwrap();
    for (key, name) in [
        ("g d", "definition"),
        ("f12", "definition"),
        ("g y", "type_definition"),
        ("g i", "implementations"),
        ("g r", "references"),
        ("K", "hover"),
    ] {
        assert_eq!(k.owner(Pane::Code, seq(key)), Some(name), "{key}");
    }
    for (key, name) in [
        ("g g", "top"),
        ("g d", "follow_link"),
        ("alt-left", "jump_back"),
        ("ctrl-o", "jump_back"),
        ("alt-right", "jump_forward"),
    ] {
        assert_eq!(k.owner(Pane::Read, seq(key)), Some(name), "{key}");
    }
    assert_eq!(k.first(Pane::Read, "jump_back"), "alt-←");
    assert_eq!(
        k.action(Pane::Read, &ev(KeyCode::Char('K'), KeyModifiers::NONE)),
        Some("select_up")
    );
    assert_eq!(
        k.action(Pane::Code, &ev(KeyCode::Char('K'), KeyModifiers::NONE)),
        Some("hover")
    );
    // ctrl-o hands the chat over to Claude Code only in the chat; alt-left and alt-right move a word
    // only where the user writes.
    assert_eq!(
        k.action(Pane::Chat, &ev(KeyCode::Char('o'), KeyModifiers::CONTROL)),
        Some("handoff")
    );
    assert_eq!(k.owner(Pane::Global, seq("ctrl-o")), None);
    assert_eq!(
        k.action(Pane::Write, &ev(KeyCode::Left, KeyModifiers::ALT)),
        Some("word_left")
    );
    assert_eq!(k.owner(Pane::Global, seq("alt-right")), None);
    assert_eq!(
        k.action(
            Pane::Transcript,
            &ev(KeyCode::Char('g'), KeyModifiers::NONE)
        ),
        Some("top"),
        "the panes with no sequence keep `g`"
    );
}

// PANES-25, NAV-19: without the kitty keyboard protocol the second key of a sequence with ctrl and
// shift comes without shift, and still ends the sequence.
#[test]
fn a_sequence_works_without_the_kitty_protocol() {
    let cfg: KeyConfig = toml::from_str("[read]\nask = [\"ctrl-k ctrl-shift-a\"]\n").unwrap();
    let (mut k, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    k.legacy = true;
    let first = Key::parse("ctrl-k").unwrap();
    assert!(k.starts(Pane::Read, &ev(KeyCode::Char('k'), KeyModifiers::CONTROL)));
    assert_eq!(
        k.then(
            Pane::Read,
            first,
            &ev(KeyCode::Char('a'), KeyModifiers::CONTROL)
        ),
        Some("ask")
    );
}

// NAV-39, NAV-18, NAV-19: a keymap from before with `g` alone for `read.top` takes the place of the
// sequences of the defaults that start with `g`, also those of `code` over read mode; the help and
// the hints list no dead key. Where both keys are of the user, `code` hides the key in a code file,
// and that is a problem.
#[test]
fn a_key_alone_of_the_user_wins_over_the_sequences_of_the_defaults() {
    let seq = |s: &str| KeySeq::parse(s).unwrap();
    let old: KeyConfig = toml::from_str("[read]\ntop = [\"g\", \"home\"]\n").unwrap();
    let (k, problems) = Keymap::new(Some(&old), &KeyConfig::new());
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        k.owner(Pane::Code, seq("g d")),
        None,
        "`g d` of code would hide `g` in a code file"
    );
    assert_eq!(
        k.keys_of(Pane::Code, "definition"),
        [seq("f12")],
        "no dead key in the help"
    );
    assert!(
        k.keys_of(Pane::Read, "follow_link").is_empty()
            && k.label(Pane::Read, "follow_link").is_empty()
    );
    assert!(!k.begins(Pane::Code, seq("g").first));
    let both: KeyConfig =
        toml::from_str("[read]\ntop = \"g\"\n[code]\ndefinition = \"g d\"\n").unwrap();
    let (k, problems) = Keymap::new(None, &both);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("[read] top") && p.contains("g d of code.definition")),
        "{problems:?}"
    );
    assert_eq!(k.owner(Pane::Code, seq("g d")), Some("definition"));
}

// NAV-38, NAV-19: a sequence works in the panes of the screen and in `code`; in `[global]`, `[selection]`
// and the boxes over the screen it is a problem, and no key.
#[test]
fn a_sequence_where_it_cannot_work_is_a_problem() {
    let cfg: KeyConfig = toml::from_str(
        "[global]\nhelp = [\"g h\", \"f1\"]\n[list]\ndown = \"g j\"\n[tree]\nsearch = \"g s\"\n",
    )
    .unwrap();
    let (k, problems) = Keymap::new(None, &cfg);
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(
        problems
            .iter()
            .all(|p| p.contains("a sequence of two keys works only in read, write, chat")),
        "{problems:?}"
    );
    assert_eq!(
        k.keys_of(Pane::Global, "help"),
        [KeySeq::parse("f1").unwrap()]
    );
    assert_eq!(
        k.owner(Pane::Tree, KeySeq::parse("g s").unwrap()),
        Some("search")
    );
}

// NAV-38, NAV-27: where the user types, write mode and the chat, a sequence needs a first key that
// types nothing; else each typed `g` would wait, and the keymap reports it.
#[test]
fn a_sequence_where_the_user_types_starts_with_a_key_that_types_nothing() {
    let cfg: KeyConfig = toml::from_str("[write]\nbold = [\"g b\", \"ctrl-b\"]\nitalic = \"ctrl-k i\"\n[chat]\nclear = \"enter x\"\nnew_thread = \"g d\"\n").unwrap();
    let (k, problems) = Keymap::new(None, &cfg);
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(
        problems.iter().all(|p| p.contains("types text")),
        "{problems:?}"
    );
    assert_eq!(
        k.keys_of(Pane::Write, "bold"),
        [KeySeq::parse("ctrl-b").unwrap()]
    );
    assert_eq!(
        k.owner(Pane::Write, KeySeq::parse("ctrl-k i").unwrap()),
        Some("italic")
    );
    assert!(!k.starts(Pane::Write, &ev(KeyCode::Char('g'), KeyModifiers::NONE)));
    assert!(
        !k.starts(Pane::Chat, &ev(KeyCode::Char('g'), KeyModifiers::NONE)),
        "a typed `g` in the chat does not wait"
    );
}

// NAV-32, NAV-37: the default keys of the searches of code, and `alt-d` for `[deps]` of the find
// panel, beside `alt-r` for `[.*]`.
#[test]
fn the_default_keys_of_the_searches_of_code() {
    let k = Keymap::defaults();
    let seq = |s: &str| KeySeq::parse(s).unwrap();
    for (key, name) in [("g c", "callers"), ("g C", "callees"), ("g s", "symbols")] {
        assert_eq!(k.owner(Pane::Code, seq(key)), Some(name), "{key}");
    }
    assert_eq!(
        k.action(Pane::List, &ev(KeyCode::Char('d'), KeyModifiers::ALT)),
        Some("deps")
    );
}
