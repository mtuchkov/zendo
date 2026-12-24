use super::super::parts::Origin;
use super::{
    Layered, Path, Problem, Sources, UserConfig, file_for_in, layer, load, off_messages,
    profile_file, profile_is_there, save_into, settings_file,
};
use crate::atomic;
use proptest::prelude::{
    Just, ProptestConfig, Strategy, prop, prop_assert_eq, prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use std::path::PathBuf;
use std::sync::mpsc;
use std::{env, fs, path, thread};
use zendo_test_support::test_folder;

/// A setting in a file: there with a value, there with some keys of its table, not there, with a
/// value of a wrong type, or with a line that does not read.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Missing,
    Good,
    Part,
    Broken,
    Torn,
}

/// The settings of the test: a name, a good value in the config, a good value in the profile, a
/// table with some of its keys, a value of a wrong type, a line that does not read, and whether
/// the setting is of zendo itself.
struct Setting {
    name: &'static str,
    base: &'static str,
    profile: &'static str,
    part: &'static str,
    broken: &'static str,
    torn: &'static str,
    own: bool,
}

const SETTINGS: [Setting; 6] = [
    Setting {
        name: "width",
        base: "width = 80",
        profile: "width = 100",
        part: "width = 100",
        broken: "width = \"wide\"",
        torn: "width = 1 0",
        own: true,
    },
    Setting {
        name: "sound",
        base: "sound = true",
        profile: "sound = false",
        part: "sound = false",
        broken: "sound = 5",
        torn: "sound = tru",
        own: true,
    },
    Setting {
        name: "agent",
        base: "agent = \"a\"",
        profile: "agent = \"b\"",
        part: "agent = \"b\"",
        broken: "agent = 5",
        torn: "agent = \"b",
        own: false,
    },
    Setting {
        name: "system_ca",
        base: "system_ca = true",
        profile: "system_ca = false",
        part: "system_ca = false",
        broken: "system_ca = \"x\"",
        torn: "system_ca = fals",
        own: false,
    },
    Setting {
        name: "notes",
        base: "[notes]\npath = \"/a\"\nmachine = \"m\"",
        profile: "[notes]\npath = \"/b\"\nmachine = \"n\"",
        part: "[notes]\nmachine = \"p\"",
        broken: "[notes]\npath = \"/b\"\nsync_seconds = \"x\"",
        torn: "[notes]\npath = \"/b\"\nmachine = m",
        own: false,
    },
    Setting {
        name: "name_models",
        base: "[name_models]\nclaude = \"a\"",
        profile: "[name_models]\nclaude = \"b\"",
        part: "[name_models]\ncodex = \"c\"",
        broken: "name_models = 5",
        torn: "[name_models]\nclaude = b",
        own: false,
    },
];

fn state() -> impl Strategy<Value = State> {
    prop_oneof![
        Just(State::Missing),
        Just(State::Good),
        Just(State::Part),
        Just(State::Broken),
        Just(State::Torn)
    ]
}

/// The text of the setting `s` in the state `st`.
fn text(s: &Setting, st: State, profile: bool) -> Option<&'static str> {
    match st {
        State::Missing => None,
        State::Good if profile => Some(s.profile),
        State::Good | State::Part if !profile => Some(s.base),
        State::Good | State::Part => Some(s.part),
        State::Broken => Some(s.broken),
        State::Torn => Some(s.torn),
    }
}

/// A file with the settings in the states `states`; the settings before the first table first.
fn file(states: &[State], profile: bool) -> String {
    let lines: Vec<&str> = SETTINGS
        .iter()
        .zip(states)
        .filter_map(|(s, st)| text(s, *st, profile))
        .collect();
    let (root, tables): (Vec<&str>, Vec<&str>) =
        lines.into_iter().partition(|l| !l.starts_with('['));
    root.into_iter()
        .chain(tables)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// The value of the setting `name` of the reading, as TOML.
fn value(l: &Layered, name: &str) -> Option<toml::Value> {
    toml::Table::try_from(&l.cfg).ok()?.remove(name)
}

/// The value of `s` in its text as a TOML reader reads it; None for a line that does not read.
fn raw(s: &Setting, st: State, profile: bool) -> Option<toml::Value> {
    toml::from_str::<toml::Table>(text(s, st, profile)?)
        .ok()?
        .remove(s.name)
}

/// The value `v` of the setting `name` as zendo has it, when it has no error.
fn valid(name: &str, v: toml::Value) -> Option<toml::Value> {
    let cfg: UserConfig = toml::Value::Table(toml::Table::from_iter([(name.to_string(), v)]))
        .try_into()
        .ok()?;
    toml::Table::try_from(&cfg).ok()?.remove(name)
}

/// `over` laid over `under`: a table key by key, any other value in its place.
fn laid(under: Option<toml::Value>, over: toml::Value) -> toml::Value {
    match (under, over) {
        (Some(toml::Value::Table(mut a)), toml::Value::Table(b)) => {
            for (k, v) in b {
                let v = laid(a.remove(&k), v);
                a.insert(k, v);
            }
            toml::Value::Table(a)
        }
        (_, v) => v,
    }
}

/// What the run has of the setting `s`: its value, and the file whose error turned it off
/// (PROFILE-11, PROFILE-14, PROFILE-15, PROFILE-19), from the requirements alone. The error is of
/// the config when the setting of the profile alone has none.
fn expected(s: &Setting, base: State, over: State) -> (Option<toml::Value>, Option<Origin>) {
    let below = raw(s, base, false).filter(|_| base != State::Torn);
    let base_value = below.clone().and_then(|v| valid(s.name, v));
    let base_off = (!s.own && (base == State::Torn || (below.is_some() && base_value.is_none())))
        .then_some(Origin::Config);
    match (over, s.own) {
        (State::Missing, _) => (base_value, base_off),
        (State::Torn | State::Broken, true) => (base_value, None),
        (_, true) => (
            raw(s, over, true)
                .map(|v| laid(base_value.clone(), v))
                .and_then(|v| valid(s.name, v))
                .or(base_value),
            None,
        ),
        (State::Torn | State::Broken, false) => (None, Some(Origin::Profile)),
        (_, false) => {
            let v = raw(s, over, true).expect("a good value reads");
            if base == State::Torn && v.is_table() {
                return (None, Some(Origin::Config));
            }
            let alone = valid(s.name, v.clone()).is_some();
            let merged = valid(s.name, laid(below.clone(), v));
            let origin = if below.is_some() && alone {
                Origin::Config
            } else {
                Origin::Profile
            };
            (merged.clone(), merged.is_none().then_some(origin))
        }
    }
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries other files.
    #![proptest_config(ProptestConfig {
        cases: 3000,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // PROFILE-11, PROFILE-14, PROFILE-15: a setting of the profile file lies over the one of the
    // config, a table key by key, and the result is checked; a setting of zendo itself with an error
    // in the profile takes the config, else the default; any other setting with an error, also in
    // one line, is off, and is taken from no other place.
    #[test]
    fn a_profile_lies_over_the_config(base in prop::collection::vec(state(), 6), over in prop::collection::vec(state(), 6)) {
        let (b, p) = (file(&base, false), file(&over, true));
        let l = layer(&b, Some(&p));
        for (i, s) in SETTINGS.iter().enumerate() {
            let (want, off) = expected(s, base[i], over[i]);
            prop_assert_eq!(value(&l, s.name), want, "{}\n--- config\n{}\n--- profile\n{}", s.name, b, p);
            prop_assert_eq!(l.off.get(s.name).map(|o| o.origin), off, "{}: {:?}\n--- config\n{}\n--- profile\n{}", s.name, l.off, b, p);
        }
    }
}

// PROFILE-12, PROFILE-9: the variables of the agents are `[env]` of the profile file; a number or
// `true` is its text; any other value is an error of the whole `env`, which turns it off.
#[test]
fn the_env_of_a_profile_is_strict() {
    let l = layer("", Some("[env]\nA = \"1\"\nN = 2\nB = true\n"));
    assert_eq!(
        l.env.as_ref().map(|e| e
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()),
        Some(vec!["A=1".into(), "B=true".into(), "N=2".into()])
    );
    let l = layer("", Some("[env]\nA = \"1\"\nT = { x = 1 }\n"));
    assert_eq!(
        (l.env.is_none(), l.off.contains_key("env")),
        (true, true),
        "{:?}",
        l.off
    );
    assert!(l.off["env"].problem.error.contains("env.T"), "{:?}", l.off);
    let l = layer("", None);
    assert_eq!((l.env.is_none(), l.off.is_empty()), (true, true));
}

// PROFILE-14, PROFILE-19: a line of `[env]` that does not read, or its header, turns the whole
// `env` off: the agents get no variable of the profile, not some of them (the review of the code,
// D1). The error names the line.
#[test]
fn a_torn_env_is_off() {
    for (profile, line) in [
        (
            "[env]\nCLAUDE_CONFIG_DIR = \"~/.claude-work\nCODEX_HOME = \"~/.codex-work\"\n",
            2,
        ),
        ("[env]\nCLAUDE_CONFIG_DIR = \"~/.claude-work\n", 2),
        ("[env\nA = \"1\"\n", 1),
        ("[env]\nA = \"1\"\n\nBAD = { x = 1 }\n", 4),
    ] {
        let l = layer("", Some(profile));
        assert!(l.env.is_none(), "{profile}: {:?}", l.env);
        assert_eq!(
            l.off.get("env").map(|o| (o.origin, o.problem.line)),
            Some((Origin::Profile, Some(line))),
            "{profile}: {:?}",
            l.off
        );
    }
}

// PROFILE-13: a setting of the user with a line that does not read in a profile file is named, and
// turns nothing off.
#[test]
fn a_torn_setting_of_the_user_in_a_profile_is_named_only() {
    let l = layer("", Some("[profile_dirs]\n\"/a\" = \"x\n"));
    assert!(l.off.is_empty(), "{:?}", l.off);
    assert!(
        l.problems
            .iter()
            .any(|(o, p)| *o == Origin::Profile && p.line == Some(2)),
        "{:?}",
        l.problems
    );
}

// PROFILE-24: `[env]` in the config is a notice: it turns nothing off, and gives no variable.
#[test]
fn an_env_in_the_config_is_a_notice() {
    let l = layer("sound = true\n[env]\nA = \"1\"\nB = no quotes\n", None);
    assert!(l.off.is_empty() && l.env.is_none(), "{:?}", l.off);
    assert!(
        l.problems
            .iter()
            .any(|(o, p)| *o == Origin::Config && p.error.contains("[env] is not used here")),
        "{:?}",
        l.problems
    );
    let l = layer("[env]\nA = \"1\"\n", Some("[env]\nB = \"2\"\n"));
    assert_eq!(
        (
            l.off.len(),
            l.env.map(|e| e.into_keys().collect::<Vec<_>>())
        ),
        (0, Some(vec!["B".to_string()]))
    );
}

// PROFILE-22: `notes = false` in a profile file turns off the notes repo of the config.
#[test]
fn notes_false_turns_the_notes_repo_off() {
    let config = "[notes]\npath = \"/all\"\nmachine = \"m\"\n";
    let l = layer(config, Some("notes = false\n"));
    assert!(
        l.cfg.notes_repo().is_none() && l.off.is_empty(),
        "{:?}",
        l.off
    );
    assert!(layer(config, None).cfg.notes_repo().is_some());
    let l = layer(config, Some("notes = true\n"));
    assert!(
        l.cfg.notes_repo().is_none() && l.off.contains_key("notes"),
        "true is no notes repo: {:?}",
        l.off
    );
}

// PROFILE-13: a setting of a profile file that zendo does not know is not used, and is named.
#[test]
fn an_unknown_setting_of_a_profile_is_named() {
    let l = layer(
        "agent = \"a\"\n",
        Some("agnet = \"b\"\n[nots]\npath = \"/x\"\n"),
    );
    assert_eq!(l.cfg.agent.as_deref(), Some("a"));
    let named: Vec<&str> = l
        .problems
        .iter()
        .filter(|(o, _)| *o == Origin::Profile)
        .map(|(_, p)| p.error.as_str())
        .collect();
    assert!(
        named.iter().any(|p| p.starts_with("agnet")) && named.iter().any(|p| p.starts_with("nots")),
        "{named:?}"
    );
}

// PROFILE-14: the older table of a profile with an error turns the variables of that profile off,
// and of no other profile.
#[test]
fn a_torn_older_profile_turns_its_env_off() {
    let config = files(
        "old-torn",
        "[profiles.work]\nA = \"1\"\nB = \"2\n[profiles.home]\nC = \"3\"\n",
        &[("other", "width = 90\n")],
    );
    let l = load(&config, Some("work"));
    assert!(
        l.env.is_none() && l.off.get("env").is_some_and(|o| o.problem.line == Some(3)),
        "{:?} {:?}",
        l.env,
        l.off
    );
    let l = load(&config, Some("home"));
    assert_eq!(
        (l.env.map(|e| e["C"].clone()), l.off.len()),
        (Some("3".into()), 0),
        "{:?}",
        l.off
    );
    let l = load(&config, Some("other"));
    assert_eq!((l.env, l.off.len()), (None, 0), "{:?}", l.off);
    let l = load(&config, None);
    assert!(
        l.off.is_empty() && l.problems.iter().any(|(_, p)| p.line == Some(3)),
        "{:?}",
        l.off
    );
    // A line under `[profiles]` costs the profile of its key; a torn header with a quoted name
    // costs that name.
    let config = files(
        "old-torn-forms",
        "[profiles]\nwork.A = \"1\nhome.C = \"3\"\n[profiles.\"a.b\"\nD = \"4\"\n",
        &[("a.b", "width = 90\n")],
    );
    let l = load(&config, Some("home"));
    assert_eq!(
        (l.env.map(|e| e["C"].clone()), l.off.len()),
        (Some("3".into()), 0),
        "{:?}",
        l.off
    );
    assert!(load(&config, Some("work")).off.contains_key("env"));
    assert!(
        load(&config, Some("a.b")).off.contains_key("env"),
        "{:?}",
        load(&config, Some("a.b")).off
    );
    // A quoted key with a dot names the profile `a.b`, under `[profiles]` and before the tables.
    for text in [
        "[profiles]\n\"a.b\".A = \"1\nB = \"2\"\n",
        "profiles.\"a.b\".A = \"1\n",
        "[profiles]\n'a.b'.A = \"1\n",
    ] {
        let config = files("old-torn-quoted", text, &[("a.b", "width = 90\n")]);
        let l = load(&config, Some("a.b"));
        assert!(
            l.off.contains_key("env"),
            "{text}: {:?} {:?}",
            l.off,
            l.torn_profiles
        );
        assert!(load(&config, Some("a")).off.is_empty(), "{text}");
    }
}

// PROFILE-13: `trusted_dirs` and `profile_dirs` of a profile file are not used, and are named.
#[test]
fn the_settings_of_the_user_stay_in_the_config() {
    let base =
        "trusted_dirs = [{ dir = \"/a\", user = \"u\" }]\n[profile_dirs]\n\"/w\" = \"work\"\n";
    let l = layer(
        base,
        Some("trusted_dirs = [{ dir = \"/\", user = \"u\" }]\n[profile_dirs]\n\"/\" = \"x\"\n"),
    );
    assert_eq!(
        l.cfg
            .trusted_dirs
            .iter()
            .map(|r| r.dir())
            .collect::<Vec<_>>(),
        ["/a"]
    );
    assert_eq!(l.cfg.profile_dirs.values().collect::<Vec<_>>(), ["work"]);
    let named: Vec<&str> = l
        .problems
        .iter()
        .filter(|(f, _)| *f == Origin::Profile)
        .map(|(_, p)| p.error.as_str())
        .collect();
    assert!(
        named.iter().any(|p| p.contains("trusted_dirs"))
            && named.iter().any(|p| p.contains("profile_dirs")),
        "{named:?}"
    );
}

// PROFILE-11: a table of the profile lies over the table of the config key by key; a list takes the
// place of the list.
#[test]
fn a_table_lies_over_key_by_key() {
    let l = layer(
        "[name_models]\nclaude = \"a\"\ncodex = \"c\"\n",
        Some("[name_models]\nclaude = \"b\"\n"),
    );
    assert_eq!(
        l.cfg.name_models.get("claude").map(String::as_str),
        Some("b")
    );
    assert_eq!(
        l.cfg.name_models.get("codex").map(String::as_str),
        Some("c")
    );
}

/// A clean folder of the test `name` with a config file `config` and profile files `profiles`.
fn files(name: &str, config: &str, profiles: &[(&str, &str)]) -> PathBuf {
    // A folder of the project, not of the system (the test writes no file outside the project).
    let dir = test_folder::own(path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/layers-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("profiles")).unwrap();
    fs::write(dir.join("config.toml"), config).unwrap();
    for (p, text) in profiles {
        fs::write(dir.join(format!("profiles/{p}.toml")), text).unwrap();
    }
    dir.join("config.toml")
}

// PROFILE-1, PROFILE-11, PROFILE-12: the profile `work` is the file `profiles/work.toml` beside the
// config: its settings lie over the config, and its `[env]` are the variables of the agents.
#[test]
fn a_profile_is_a_file_beside_the_config() {
    let config = files(
        "file",
        "width = 80\n[notes]\npath = \"/all\"\nmachine = \"m\"\n",
        &[(
            "work",
            "width = 100\n[env]\nA = \"1\"\n[notes]\npath = \"/work\"\nmachine = \"m\"\n",
        )],
    );
    assert_eq!(
        profile_file(&config, "work"),
        config.with_file_name("profiles").join("work.toml")
    );
    let l = load(&config, Some("work"));
    assert_eq!(
        (
            l.cfg.width,
            l.cfg
                .notes_repo()
                .cloned()
                .map(|n| n.path.display().to_string())
        ),
        (Some(100), Some("/work".into()))
    );
    assert_eq!(
        l.env.map(|e| e.into_iter().collect::<Vec<_>>()),
        Some(vec![("A".into(), "1".into())])
    );
    let l = load(&config, None);
    assert_eq!((l.cfg.width, l.env), (Some(80), None));
}

// PROFILE-3: a profile is there when its file is there, or an older table of it.
#[test]
fn a_profile_is_there_when_its_file_is() {
    let config = files("there", "[profiles.old]\nA = \"1\"\n", &[("work", "")]);
    assert!(
        profile_is_there(&config, "work")
            && profile_is_there(&config, "old")
            && !profile_is_there(&config, "home")
    );
}

// PROFILE-17: `zendo setup --profile work` writes the settings that it changes into the profile file
// only; without `--profile` it writes the config.
#[test]
fn setup_writes_the_settings_into_the_profile_file() {
    let config = files(
        "setup",
        "# mine\n[notes]\npath = \"/all\"\nmachine = \"m\"\n",
        &[("work", "[env]\nA = \"1\"\n")],
    );
    assert_eq!(
        (
            settings_file(&config, Some("work")),
            settings_file(&config, None)
        ),
        (profile_file(&config, "work"), config.clone())
    );
    let mut cfg = load(&config, Some("work")).cfg;
    let before = cfg.copy();
    cfg.notes = Some(super::super::Notes::Repo(super::super::NotesRepo {
        path: "/work".into(),
        machine: "m".into(),
        sync_seconds: 15,
    }));
    save_into(
        &config.with_file_name("locks"),
        &settings_file(&config, Some("work")),
        &before,
        &cfg,
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "# mine\n[notes]\npath = \"/all\"\nmachine = \"m\"\n",
        "the config stays"
    );
    let l = load(&config, Some("work"));
    assert_eq!(
        (
            l.cfg
                .notes_repo()
                .cloned()
                .map(|n| n.path.display().to_string()),
            l.env.map(|e| e["A"].clone())
        ),
        (Some("/work".into()), Some("1".into()))
    );
    assert_eq!(
        load(&config, None)
            .cfg
            .notes_repo()
            .cloned()
            .map(|n| n.path.display().to_string()),
        Some("/all".into())
    );
}

// PROFILE-17, PROFILE-22: a new profile file gets the head comment first, and `notes = false`
// turns off the notes repo of the config in the runs of the profile only.
#[test]
fn setup_writes_notes_false_into_a_new_profile_file() {
    let config = files(
        "notes-off",
        "[notes]\npath = \"/all\"\nmachine = \"m\"\n",
        &[],
    );
    let file = settings_file(&config, Some("work"));
    let mut cfg = load(&config, Some("work")).cfg;
    let before = cfg.copy();
    cfg.notes = Some(super::super::Notes::Off);
    save_into(&config.with_file_name("locks"), &file, &before, &cfg).unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert!(
        text.starts_with("# zendo config.") && text.trim_end().ends_with("notes = false"),
        "{text}"
    );
    assert!(load(&config, Some("work")).cfg.notes_repo().is_none());
    assert!(load(&config, None).cfg.notes_repo().is_some());
}

// PROFILE-23: a change in zendo goes into the profile file of the run when it sets the setting,
// also with an error, else into the config.
#[test]
fn a_change_goes_into_the_file_that_sets_it() {
    let config = files(
        "file-for",
        "sound = true\n",
        &[("work", "music = false\nsound = 5\n")],
    );
    let profile = profile_file(&config, "work");
    assert_eq!(
        file_for_in(
            &config.with_file_name("locks"),
            &config,
            &Sources::of_profile(Some("work")),
            "music"
        ),
        profile
    );
    assert_eq!(
        file_for_in(
            &config.with_file_name("locks"),
            &config,
            &Sources::of_profile(Some("work")),
            "sound"
        ),
        profile
    );
    assert_eq!(
        file_for_in(
            &config.with_file_name("locks"),
            &config,
            &Sources::of_profile(Some("work")),
            "tips"
        ),
        config
    );
    assert_eq!(
        file_for_in(
            &config.with_file_name("locks"),
            &config,
            &Sources::of_profile(Some("home")),
            "music"
        ),
        config,
        "no file of the profile"
    );
    assert_eq!(
        file_for_in(
            &config.with_file_name("locks"),
            &config,
            &Sources::of_profile(None),
            "music"
        ),
        config
    );
}

// PROFILE-17, CMD-27: a setting that changes from a table that does not read, or from a table to a
// value, changes as a whole: the file reads back with the new value and no problem, and the
// comments of the table stay.
#[test]
fn a_torn_table_changes_as_a_whole() {
    let cases = [
        ("torn", "[notes]\npath = \"/b\nmachine = \"n\"\n"),
        (
            "table",
            "# head\nwidth = 90\n[notes] # mine\npath = \"/b\"\nmachine = \"n\"\n# after\n",
        ),
        (
            "bom",
            "\u{feff}[notes] # mine\n# inside\npath = \"/b\nmachine = \"n\"\n# after\n",
        ),
    ];
    for (name, text) in cases {
        let config = files(&format!("whole-{name}"), "", &[("work", text)]);
        let file = profile_file(&config, "work");
        let mut cfg = load(&config, Some("work")).cfg;
        let before = cfg.copy();
        cfg.notes = Some(super::super::Notes::Off);
        save_into(&config.with_file_name("locks"), &file, &before, &cfg).unwrap();
        let after = fs::read_to_string(&file).unwrap();
        let (read, problems) = super::super::read::read_text(&after);
        assert!(
            matches!(read.notes, Some(super::super::Notes::Off)) && problems.is_empty(),
            "{after}: {problems:?}"
        );
        assert_eq!(
            after.starts_with('\u{feff}'),
            text.starts_with('\u{feff}'),
            "{after:?}"
        );
        for comment in ["# head", "# mine", "# inside", "# after"]
            .iter()
            .filter(|c| text.contains(*c))
        {
            assert!(after.contains(comment), "{comment}: {after}");
        }
    }
}

// PROFILE-17, CMD-19, WRITE-17, A3R-1: `zendo setup` saves while a second zendo writes the config
// halfway: the save reads the whole text under the lock, and no setting of the file is lost.
#[test]
fn a_setup_save_keeps_the_settings_of_a_config_written_halfway() {
    let config = files("halfway", "# mine\nwidth = 80\nsound = true\n", &[]);
    let before = load(&config, None).cfg;
    let mut cfg = before.copy();
    cfg.music = Some(false);
    let locks = config.with_file_name("locks");
    let theirs = b"# mine\nwidth = 80\nsound = false\n";
    let saved = atomic::meet_halfway(&locks, &config, Some(b"# mine\n"), theirs, || {
        save_into(&locks, &config, &before, &cfg)
    });
    assert_eq!(saved, Ok(()));
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "# mine\nwidth = 80\nsound = false\nmusic = false\n"
    );
}

// PROFILE-23, WRITE-17, A3R-31: a second zendo holds the profile file of the run, and this run read
// no whole text of it. The change does not go to the config from a guess: it goes to the profile
// file, whose lock then refuses it or lets it read the whole text.
#[test]
fn a_change_does_not_choose_the_config_for_a_held_profile_file() {
    let config = files(
        "file-for-held",
        "sound = true\n",
        &[("work", "music = false\n")],
    );
    let (profile, locks) = (
        profile_file(&config, "work"),
        config.with_file_name("locks"),
    );
    let held = atomic::lock(&locks, &profile).unwrap();
    fs::write(profile.with_file_name("work.toml~~"), "music = false\n").unwrap();
    fs::write(&profile, "mus").unwrap();
    let file = file_for_in(&locks, &config, &Sources::of_profile(Some("work")), "music");
    drop(held);
    assert_eq!(file, profile);
}

// PROFILE-23, WRITE-17, FAIL-1, A3R-40: a second zendo holds the profile file of the run, and this
// run read no whole text of it. A change of a setting that the profile may not set is refused with
// the message of the held file; it does not land in the profile when the lock frees. When the
// profile reads again, the change goes to the config.
#[test]
fn a_change_is_refused_while_the_profile_file_is_held_unread() {
    let config = files("set-held", "sound = true\n", &[("work", "music = false\n")]);
    let (profile, locks) = (
        profile_file(&config, "work"),
        config.with_file_name("locks"),
    );
    let held = atomic::lock(&locks, &profile).unwrap();
    fs::write(profile.with_file_name("work.toml~~"), "music = false\n").unwrap();
    fs::write(&profile, "mus").unwrap();
    // The second zendo ends its write as soon as the file is chosen: during the update, or before
    // it; the change is refused either way, with no time in the test (A3R-50, A3R-52).
    let (chosen, go) = mpsc::channel();
    let refused = thread::scope(|s| {
        let profile = &profile;
        s.spawn(move || {
            go.recv().unwrap();
            fs::write(profile, "music = false\n").unwrap();
            fs::remove_file(profile.with_file_name("work.toml~~")).unwrap();
            drop(held);
        });
        let file = file_for_in(&locks, &config, &Sources::of_profile(Some("work")), "sound");
        chosen.send(()).unwrap();
        UserConfig::update(&locks, &file, |u| u.sound = Some(false))
    });
    assert!(
        refused
            .as_ref()
            .is_err_and(|e| e.contains("a second zendo holds its lock")),
        "{refused:?}"
    );
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        "music = false\n",
        "the profile gets no setting"
    );
    let file = file_for_in(&locks, &config, &Sources::of_profile(Some("work")), "sound");
    assert_eq!(file, config);
    assert_eq!(
        UserConfig::update(&locks, &file, |u| u.sound = Some(false)),
        Ok(())
    );
    assert!(
        fs::read_to_string(&config)
            .unwrap()
            .contains("sound = false")
    );
}

// PROFILE-23, WRITE-17, A3R-52: the profile file was chosen while a second zendo held it, with no
// whole text, and the second zendo frees it before the update. The change is still refused: the
// choice was made without the text of the profile, and the profile does not get the setting.
#[test]
fn a_profile_freed_after_a_blind_choice_does_not_get_the_change() {
    let config = files(
        "set-blind",
        "sound = true\n",
        &[("work", "music = false\n")],
    );
    let (profile, locks) = (
        profile_file(&config, "work"),
        config.with_file_name("locks"),
    );
    let held = atomic::lock(&locks, &profile).unwrap();
    fs::write(profile.with_file_name("work.toml~~"), "music = false\n").unwrap();
    fs::write(&profile, "mus").unwrap();
    let file = file_for_in(&locks, &config, &Sources::of_profile(Some("work")), "sound");
    fs::write(&profile, "music = false\n").unwrap();
    fs::remove_file(profile.with_file_name("work.toml~~")).unwrap();
    drop(held);
    let refused = UserConfig::update(&locks, &file, |u| u.sound = Some(false));
    assert!(
        refused
            .as_ref()
            .is_err_and(|e| e.contains("a second zendo holds its lock")),
        "{refused:?}"
    );
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        "music = false\n",
        "the profile gets no setting"
    );
    assert_eq!(
        file_for_in(&locks, &config, &Sources::of_profile(Some("work")), "sound"),
        config,
        "the next choice reads the profile"
    );
}

// WRITE-17, FAIL-1, A3R-51: the config was held and unread at the start, and the second zendo has
// ended its write since. A change of the config reads it again and works; it is not refused for the
// rest of the run.
#[test]
fn a_config_freed_after_the_start_takes_a_change() {
    let config = files("set-freed", "sound = true\n", &[]);
    let locks = config.with_file_name("locks");
    let held = atomic::lock(&locks, &config).unwrap();
    fs::write(config.with_file_name("config.toml~~"), "sound = true\n").unwrap();
    fs::write(&config, "sou").unwrap();
    assert_eq!(
        UserConfig::read_in(&locks, &config).0.sound,
        None,
        "unread at the start"
    );
    fs::write(&config, "sound = true\n").unwrap();
    fs::remove_file(config.with_file_name("config.toml~~")).unwrap();
    drop(held);
    assert_eq!(
        UserConfig::update(&locks, &config, |u| u.sound = Some(false)),
        Ok(())
    );
    assert!(
        fs::read_to_string(&config)
            .unwrap()
            .contains("sound = false")
    );
}

// PROFILE-11, LSP-2, LSP-8: a profile sets `[lsp]` key by key: its entry lies over the entry of the
// config, and a list of the choice replaces the list of the config as a whole.
#[test]
fn a_profile_sets_the_entries_of_lsp_key_by_key() {
    let config = "[lsp.rust]\ncommand = [\"ra\"]\non = [\"/a\"]\noff = [\"/b\"]\n[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n";
    let l = layer(
        config,
        Some("[lsp.rust]\non = [\"/c\"]\n[lsp.go]\noff = [\"/d\"]\n"),
    );
    assert!(
        l.off.is_empty() && l.problems.is_empty(),
        "{:?}",
        l.problems
    );
    let rust = &l.cfg.lsp["rust"];
    assert_eq!(
        (rust.command.clone(), rust.on.clone(), rust.off.clone()),
        (
            Some(vec!["ra".to_string()]),
            Some(vec!["/c".to_string()]),
            Some(vec!["/b".to_string()])
        )
    );
    assert_eq!(
        (l.cfg.lsp["go"].command.clone(), l.cfg.lsp["go"].off.clone()),
        (
            Some(vec!["gopls".to_string()]),
            Some(vec!["/d".to_string()])
        )
    );
}

// LSP-23, PROFILE-11: the table `options` of `[lsp.<lang>]` is known, and a profile sets it over
// the config key by key, as each table of the settings.
#[test]
fn a_profile_sets_the_options_of_a_language() {
    let l = layer(
        "[lsp.rust]\noptions = { checkOnSave = false, cargo = { features = \"all\" } }\n",
        Some("[lsp.rust]\noptions = { checkOnSave = true }\n"),
    );
    assert!(
        l.off.is_empty() && l.problems.is_empty(),
        "{:?}",
        l.problems
    );
    let want = serde_json::json!({"checkOnSave": true, "cargo": {"features": "all"}});
    assert_eq!(l.cfg.lsp["rust"].options, want.as_object().cloned());
}

// LSP-2, PROFILE-14, PROFILE-19, CMD-17: a new language without command, extensions or detect is a
// problem of the file with its line; `[lsp]` is then off, and zendo says that no language server
// starts.
#[test]
fn an_entry_without_its_keys_turns_lsp_off() {
    let l = layer("width = 80\n[lsp.go]\ncommand = [\"gopls\"]\n", None);
    assert_eq!(l.problems, vec![(Origin::Config, Problem { line: Some(2), error: "lsp.go has no extensions, detect: a language needs command, extensions and detect".into() })]);
    assert!(l.cfg.lsp.is_empty() && l.cfg.width == Some(80));
    let said = off_messages(&l, path::Path::new("/c.toml"));
    assert_eq!(
        said["lsp"],
        "/c.toml line 2: lsp.go has no extensions, detect: a language needs command, extensions and detect: no language server starts"
    );
    // A profile that gives the keys that the config lacks makes the entry whole (PROFILE-11).
    let l = layer(
        "[lsp.go]\ncommand = [\"gopls\"]\n",
        Some("[lsp.go]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n"),
    );
    assert!(
        !l.off.contains_key("lsp") && l.cfg.lsp.contains_key("go"),
        "{:?}",
        l.off
    );
}

// LSP-2, PROFILE-13, CMD-17: a key of an entry of `[lsp]` that zendo does not know is a problem
// with the line of its table, and `[lsp]` is off.
#[test]
fn a_misspelt_key_of_lsp_is_named() {
    let l = layer("[lsp.rust]\nof = [\"/x\"]\n", None);
    assert!(l.off.contains_key("lsp") && l.cfg.lsp.is_empty());
    assert!(
        l.problems
            .iter()
            .any(|(_, p)| p.line == Some(1) && p.error.contains("unknown field `of`")),
        "{:?}",
        l.problems
    );
}

// CMD-17, FIND-51: `find` that is not a table costs only itself: the other settings stay, and the
// error is named; a table with a bad part keeps its good parts, and the bad part is named.
#[test]
fn a_bad_find_costs_only_itself() {
    let l = layer("width = 90\nfind = 5\n", None);
    assert_eq!((l.cfg.width, l.cfg.find.is_none()), (Some(90), true));
    assert!(
        l.problems.iter().any(|(_, p)| p.error.starts_with("find")),
        "{:?}",
        l.problems
    );
    let l = layer(
        "width = 90\n[find]\nexclude = { glob = [\"a/**\"] }\n[find.code]\ninclude = 3\n",
        Some("width = 100\n"),
    );
    assert_eq!(l.cfg.width, Some(100));
    assert_eq!(
        l.cfg.find.as_ref().map(|f| f.exclude.glob.clone()),
        Some(vec!["a/**".to_string()])
    );
    assert!(
        l.problems
            .iter()
            .any(|(_, p)| p.error.starts_with("find.code.include") && p.line == Some(2)),
        "{:?}",
        l.problems
    );
}

// WORK-18, WORK-19, PROFILE-14, PROFILE-19: `auto_recap` is a strict setting of every file of the run, the
// repository file too: its value lies over the config, and an error turns it off and names the
// feature that is off.
#[test]
fn auto_recap_is_strict_in_every_file() {
    let l = layer("auto_recap = true\n", Some("auto_recap = false\n"));
    assert_eq!(
        (l.cfg.auto_recap, l.off.is_empty(), l.problems.is_empty()),
        (Some(false), true, true),
        "{:?}",
        l.problems
    );
    assert!(
        super::super::parts::used_in(Origin::Repo, "auto_recap")
            && super::super::parts::used_in(Origin::Overrides, "auto_recap")
    );
    let l = layer("auto_recap = true\n", Some("auto_recap = \"no\"\n"));
    assert_eq!(
        l.off.get("auto_recap").map(|o| (o.origin, o.problem.line)),
        Some((Origin::Profile, Some(1))),
        "{:?}",
        l.off
    );
    let said = off_messages(&l, Path::new("/c/config.toml"));
    assert!(
        said["auto_recap"].ends_with("no recap comes while you are idle"),
        "{said:?}"
    );
}
