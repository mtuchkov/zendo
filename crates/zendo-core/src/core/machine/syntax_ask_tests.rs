use super::{
    Cmd, Duration, Instant, Msg, Out, Path, PathBuf, QUIET, Shown, SyntaxAsk, instructions,
};
use zendo_test_support::testing;

/// The message of a start that asks for the search; the config of the user is `config`.
fn start(config: &str) -> Msg {
    Msg::Start {
        root: "/repo".into(),
        config: config.into(),
        declined: vec!["tf".into()],
        key: "highlight",
    }
}

/// The list of the search, with the file that a change of `[highlight]` goes to.
fn found(exts: &[&str], file: &str) -> Msg {
    Msg::Found {
        exts: exts.iter().map(|e| e.to_string()).collect(),
        file: file.into(),
    }
}

/// A question that shows `exts`, asked at `now`; the config of the user is `config`.
fn asking(exts: &[&str], config: &str, file: &str, now: Instant) -> SyntaxAsk {
    let mut ask = SyntaxAsk::default();
    ask.update(start(config), now);
    ask.update(found(exts, file), now);
    ask.update(Msg::Settle { free: true }, now + QUIET);
    ask
}

// SYNTAX-1, REPO-3, COMP-6: the start asks the runtime for the search in the repository, without
// the extensions that the user declined, and for the file that the setting of the key that the
// parent gives goes to.
#[test]
fn the_start_asks_for_the_search() {
    let mut ask = SyntaxAsk::default();
    let out = ask.update(start("/home/u/.zendo/config.toml"), testing::now());
    assert_eq!(
        out,
        [Out::Do(Cmd::FindUncovered {
            root: "/repo".into(),
            declined: vec!["tf".into()],
            key: "highlight",
            config: "/home/u/.zendo/config.toml".into(),
        })]
    );
}

// TICKET-1, SYNTAX-2: the component takes the list of the search only while the start waits for
// it: a late or second list asks nothing.
#[test]
fn only_the_list_that_the_start_asked_for_counts() {
    let (mut ask, now) = (SyntaxAsk::default(), testing::now());
    ask.update(found(&["proto"], ""), now);
    ask.update(Msg::Settle { free: true }, now);
    assert!(!ask.asking(), "no start asked");
    let mut ask = asking(&["proto"], "", "", now);
    assert!(ask.asking());
    assert_eq!(
        ask.update(Msg::Answer(Some(false)), now),
        [Out::Decline(vec!["proto".into()])]
    );
    ask.update(found(&["tf"], ""), now);
    ask.update(Msg::Settle { free: true }, now + QUIET);
    assert!(!ask.asking(), "a second list asks nothing");
}

// SYNTAX-2, TICKET-1: an empty list asks nothing, and the start waits for no second list.
#[test]
fn an_empty_list_asks_nothing() {
    let (mut ask, now) = (SyntaxAsk::default(), testing::now());
    ask.update(start(""), now);
    ask.update(found(&[], ""), now);
    ask.update(found(&["proto"], ""), now);
    ask.update(Msg::Settle { free: true }, now + QUIET);
    assert!(!ask.asking());
}

// SYNTAX-13: the start counts as the last input; behind another popup the list waits and asks for
// no wake; it shows at the first step with no other popup after the pause.
#[test]
fn behind_another_popup_the_list_waits_with_no_wake() {
    let (mut ask, now) = (SyntaxAsk::default(), testing::now());
    ask.update(start(""), now);
    ask.update(found(&["proto"], ""), now);
    ask.update(Msg::Settle { free: true }, now);
    assert!(!ask.asking(), "the start counts as the last input");
    assert_eq!(ask.due(now, true), Some(now + QUIET));
    assert_eq!(ask.due(now, false), None, "another popup shows: no wake");
    let later = now + QUIET + Duration::from_millis(5);
    assert_eq!(
        ask.due(later, true),
        None,
        "a time that is past asks for no wake"
    );
    ask.update(Msg::Settle { free: false }, later);
    assert!(!ask.asking());
    ask.update(Msg::Settle { free: true }, later);
    assert!(ask.asking(), "the step that frees the screen shows it");
    assert_eq!(ask.due(later, true), None);
}

// SYNTAX-13: a key, a paste or a click starts the pause again.
#[test]
fn an_input_starts_the_pause_again() {
    let (mut ask, now) = (SyntaxAsk::default(), testing::now());
    ask.update(start(""), now);
    ask.update(found(&["proto"], ""), now);
    let typed = now + QUIET;
    ask.update(Msg::Heard, typed);
    ask.update(Msg::Settle { free: true }, typed);
    assert!(!ask.asking(), "the user types: the question waits");
    assert_eq!(ask.due(typed, true), Some(typed + QUIET));
    ask.update(Msg::Settle { free: true }, typed + QUIET);
    assert!(ask.asking());
}

// SYNTAX-3, SYNTAX-15: yes asks the agent; esc closes the popup with no answer.
#[test]
fn yes_asks_the_agent_and_esc_gives_no_answer() {
    let now = testing::now();
    let mut ask = asking(&["proto"], "/home/u/.zendo/config.toml", "", now);
    let out = ask.update(Msg::Answer(Some(true)), now);
    assert!(
        matches!(&out[..], [Out::AskAgent { shown, .. }] if shown == "Find syntax colors for `.proto`"),
        "{out:?}"
    );
    assert!(!ask.asking());
    let mut ask = asking(&["proto"], "", "", now);
    assert_eq!(ask.update(Msg::Answer(None), now), []);
    assert!(!ask.asking());
    assert_eq!(
        ask.update(Msg::Answer(Some(true)), now),
        [],
        "no popup: no answer"
    );
}

// SYNTAX-3, SYNTAX-4, REPO-3: the instructions of a yes name the plugin folder beside the config
// of the user, and the file of the search that a decline goes to; the config while the search
// named none.
#[test]
fn a_yes_gives_the_instructions_with_the_file_of_the_search() {
    let now = testing::now();
    let config = "/home/u/.zendo/config.toml";
    for (file, named) in [
        (
            "/home/u/.zendo/config.overrides.toml",
            "/home/u/.zendo/config.overrides.toml",
        ),
        ("", config),
    ] {
        let mut ask = asking(&["proto"], config, file, now);
        let out = ask.update(Msg::Answer(Some(true)), now);
        let [Out::AskAgent { text, .. }] = &out[..] else {
            panic!("{out:?}")
        };
        assert_eq!(
            *text,
            instructions(&["proto".into()], Path::new(config), Some(Path::new(named)))
        );
        assert!(text.contains("/home/u/.zendo/syntaxes"), "{text}");
    }
}

// SYNTAX-2, SYNTAX-14: the view shows the question that names the extensions, at most six and
// the number of the others; no question while none shows.
#[test]
fn the_view_names_the_extensions_of_the_question() {
    let now = testing::now();
    assert_eq!(SyntaxAsk::default().view(), Shown { question: None });
    let ask = asking(&["proto", "tf"], "", "", now);
    assert_eq!(
        ask.view().question.as_deref(),
        Some("No syntax colors for `.proto`, `.tf`. Ask the agent to find them?")
    );
    let ask = asking(&["a", "b", "c", "d", "e", "f", "g", "h"], "", "", now);
    let question = ask.view().question.unwrap_or_default();
    assert!(question.contains("`.f` and 2 more"), "{question}");
}

// SYNTAX-6, SYNTAX-7, SYNTAX-8: the instructions name each step: the syntaxes that a syntax refers
// to, the check with doctor, the syntax that the agent writes from the files of the repository,
// the question with guesses, and the extension that the user declines.
#[test]
fn the_syntax_instructions_name_each_step() {
    let text = instructions(
        &["proto".into()],
        Path::new("/home/u/.zendo/config.toml"),
        None,
    );
    for part in [
        "`.proto`",
        "/home/u/.zendo/syntaxes",
        "each syntax that it refers to",
        "zendo doctor",
        "Remove a file that does not load",
        "read the files of the repository with that extension",
        "write the syntax yourself",
        "Name your guesses",
        "declined",
        "/home/u/.zendo/config.toml",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(!text.contains("{{"), "each placeholder is filled");
    // SYNTAX-4, REPO-3: the instructions name the file that a decline in zendo goes to, here the
    // overrides file under a repository file that sets `[highlight]`, and no other file.
    let text = instructions(
        &["proto".into()],
        Path::new("/home/u/.zendo/config.toml"),
        Some(Path::new("/home/u/.zendo/config.overrides.toml")),
    );
    assert!(
        text.contains("`[highlight]` of /home/u/.zendo/config.overrides.toml"),
        "{text}"
    );
    assert!(
        !text.contains("config.toml") && !text.contains("profiles"),
        "{text}"
    );
}

// SYNTAX-5, COMP-6: a change of the plugin folder asks the runtime for a load of that folder; the
// end of the load changes nothing in the model.
#[test]
fn a_change_of_the_plugin_folder_asks_for_a_load() {
    let (mut ask, now) = (SyntaxAsk::default(), testing::now());
    let dir = PathBuf::from("/home/u/.zendo/syntaxes");
    assert_eq!(
        ask.update(Msg::Changed { dir: dir.clone() }, now),
        [Out::Do(Cmd::Load { dir })]
    );
    assert_eq!(ask.update(Msg::Loaded, now), []);
    assert!(!ask.asking());
}
