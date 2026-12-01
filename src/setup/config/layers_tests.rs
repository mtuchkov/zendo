use super::*;
use super::super::parts::Origin;
use proptest::prelude::*;

/// A setting in a file: there with a value, not there, or with an error.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Missing,
    Good,
    Broken,
}

/// The settings of the test: a name, a good value in the config, a good value in the profile, a
/// value with an error, and whether the setting is of zendo itself.
struct Setting {
    name: &'static str,
    base: &'static str,
    profile: &'static str,
    broken: &'static str,
    own: bool,
}

const SETTINGS: [Setting; 6] = [
    Setting { name: "width", base: "width = 80", profile: "width = 100", broken: "width = \"wide\"", own: true },
    Setting { name: "sound", base: "sound = true", profile: "sound = false", broken: "sound = 5", own: true },
    Setting { name: "agent", base: "agent = \"a\"", profile: "agent = \"b\"", broken: "agent = 5", own: false },
    Setting { name: "system_ca", base: "system_ca = true", profile: "system_ca = false", broken: "system_ca = \"x\"", own: false },
    Setting { name: "notes", base: "[notes]\npath = \"/a\"\nmachine = \"m\"", profile: "[notes]\npath = \"/b\"\nmachine = \"m\"", broken: "[notes]\npath = \"/b\"", own: false },
    Setting { name: "name_models", base: "[name_models]\nclaude = \"a\"", profile: "[name_models]\nclaude = \"b\"", broken: "name_models = 5", own: false },
];

fn state() -> impl Strategy<Value = State> {
    prop_oneof![Just(State::Missing), Just(State::Good), Just(State::Broken)]
}

/// A file with the settings in the states `states`; the settings before the first table first.
fn file(states: &[State], profile: bool) -> String {
    let line = |(s, st): (&Setting, &State)| match st {
        State::Missing => None,
        State::Good => Some(if profile { s.profile } else { s.base }),
        State::Broken => Some(s.broken),
    };
    let lines: Vec<&str> = SETTINGS.iter().zip(states).filter_map(line).collect();
    let (root, tables): (Vec<&str>, Vec<&str>) = lines.into_iter().partition(|l| !l.starts_with('['));
    root.into_iter().chain(tables).collect::<Vec<_>>().join("\n") + "\n"
}

/// The value of the setting `name` of the reading, as TOML.
fn value(l: &Layered, name: &str) -> Option<toml::Value> {
    toml::Table::try_from(&l.cfg).ok()?.remove(name)
}

/// The value of the setting `s` when it comes from the config or the profile.
fn from(s: &Setting, profile: bool) -> Option<toml::Value> {
    let text = if profile { s.profile } else { s.base };
    let cfg: UserConfig = toml::from_str(text).ok()?;
    toml::Table::try_from(&cfg).ok()?.remove(s.name)
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries other files.
    #![proptest_config(ProptestConfig {
        cases: 3000,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // PROFILE-11, PROFILE-14, PROFILE-15: each setting takes the value of the profile file when it
    // is there; a setting of zendo itself with an error in the profile takes the config, else the
    // default; any other setting with an error is off, and is taken from no other place.
    #[test]
    fn a_profile_lies_over_the_config(base in prop::collection::vec(state(), 6), over in prop::collection::vec(state(), 6)) {
        let (b, p) = (file(&base, false), file(&over, true));
        let l = layer(&b, Some(&p));
        for (i, s) in SETTINGS.iter().enumerate() {
            let (want, off) = match (over[i], base[i]) {
                (State::Good, _) => (from(s, true), false),
                (State::Broken, State::Good) if s.own => (from(s, false), false),
                (State::Broken, _) if s.own => (None, false),
                (State::Broken, _) => (None, true),
                (State::Missing, State::Good) => (from(s, false), false),
                (State::Missing, State::Broken) => (None, !s.own),
                (State::Missing, State::Missing) => (None, false),
            };
            prop_assert_eq!(value(&l, s.name), want, "{}\n--- config\n{}\n--- profile\n{}", s.name, b, p);
            prop_assert_eq!(l.off.contains_key(s.name), off, "{}: {:?}\n--- config\n{}\n--- profile\n{}", s.name, l.off, b, p);
        }
    }
}

// PROFILE-12, PROFILE-9: the variables of the agents are `[env]` of the profile file; a number or
// `true` is its text; any other value is an error of the whole `env`, which turns it off.
#[test]
fn the_env_of_a_profile_is_strict() {
    let l = layer("", Some("[env]\nA = \"1\"\nN = 2\nB = true\n"));
    assert_eq!(l.env.as_ref().map(|e| e.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>()), Some(vec!["A=1".into(), "B=true".into(), "N=2".into()]));
    let l = layer("", Some("[env]\nA = \"1\"\nT = { x = 1 }\n"));
    assert_eq!((l.env.is_none(), l.off.contains_key("env")), (true, true), "{:?}", l.off);
    assert!(l.off["env"].problem.error.contains("env.T"), "{:?}", l.off);
    let l = layer("", None);
    assert_eq!((l.env.is_none(), l.off.is_empty()), (true, true));
}

// PROFILE-13: `trusted_dirs` and `profile_dirs` of a profile file are not used, and are named.
#[test]
fn the_settings_of_the_user_stay_in_the_config() {
    let base = "trusted_dirs = [{ dir = \"/a\", user = \"u\" }]\n[profile_dirs]\n\"/w\" = \"work\"\n";
    let l = layer(base, Some("trusted_dirs = [{ dir = \"/\", user = \"u\" }]\n[profile_dirs]\n\"/\" = \"x\"\n"));
    assert_eq!(l.cfg.trusted_dirs.iter().map(|r| r.dir()).collect::<Vec<_>>(), ["/a"]);
    assert_eq!(l.cfg.profile_dirs.values().collect::<Vec<_>>(), ["work"]);
    let named: Vec<&str> = l.problems.iter().filter(|(f, _)| *f == Origin::Profile).map(|(_, p)| p.error.as_str()).collect();
    assert!(named.iter().any(|p| p.contains("trusted_dirs")) && named.iter().any(|p| p.contains("profile_dirs")), "{named:?}");
}

// PROFILE-11: a table of the profile lies over the table of the config key by key; a list takes the
// place of the list.
#[test]
fn a_table_lies_over_key_by_key() {
    let l = layer("[name_models]\nclaude = \"a\"\ncodex = \"c\"\n", Some("[name_models]\nclaude = \"b\"\n"));
    assert_eq!(l.cfg.name_models.get("claude").map(String::as_str), Some("b"));
    assert_eq!(l.cfg.name_models.get("codex").map(String::as_str), Some("c"));
}

/// A clean folder of the test `name` with a config file `config` and profile files `profiles`.
fn files(name: &str, config: &str, profiles: &[(&str, &str)]) -> std::path::PathBuf {
    // A folder of the project, not of the system (the test writes no file outside the project).
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("target/test-files/layers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("profiles")).unwrap();
    std::fs::write(dir.join("config.toml"), config).unwrap();
    for (p, text) in profiles {
        std::fs::write(dir.join(format!("profiles/{p}.toml")), text).unwrap();
    }
    dir.join("config.toml")
}

// PROFILE-1, PROFILE-11, PROFILE-12: the profile `work` is the file `profiles/work.toml` beside the
// config: its settings lie over the config, and its `[env]` are the variables of the agents.
#[test]
fn a_profile_is_a_file_beside_the_config() {
    let config = files("file", "width = 80\n[notes]\npath = \"/all\"\nmachine = \"m\"\n", &[("work", "width = 100\n[env]\nA = \"1\"\n[notes]\npath = \"/work\"\nmachine = \"m\"\n")]);
    assert_eq!(profile_file(&config, "work"), config.with_file_name("profiles").join("work.toml"));
    let l = load(&config, Some("work"));
    assert_eq!((l.cfg.width, l.cfg.notes.map(|n| n.path.display().to_string())), (Some(100), Some("/work".into())));
    assert_eq!(l.env.map(|e| e.into_iter().collect::<Vec<_>>()), Some(vec![("A".into(), "1".into())]));
    let l = load(&config, None);
    assert_eq!((l.cfg.width, l.env), (Some(80), None));
}

// PROFILE-18: the tables `[profiles.<name>]` of an older config move into `[env]` of their profile
// files; a variable that the file has already stays as the file has it; the rest of the config
// stays. Without a file to write, the table stays, and gives the variables.
#[test]
fn an_older_profile_moves_into_its_file() {
    let config = files("move", "# mine\nsound = false\n\n[profiles.work]\nA = \"1\"\nB = 2\n\n[profiles.home]\nC = \"3\"\n", &[("home", "width = 90\n[env]\nC = \"mine\"\n")]);
    let moved = move_profiles(&config);
    assert_eq!(moved, ["home", "work"]);
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(text.starts_with("# mine\nsound = false\n") && !text.contains("profiles"), "{text}");
    let l = load(&config, Some("work"));
    assert_eq!(l.env.map(|e| e.into_iter().collect::<Vec<_>>()), Some(vec![("A".into(), "1".into()), ("B".into(), "2".into())]));
    let l = load(&config, Some("home"));
    assert_eq!((l.cfg.width, l.env.map(|e| e["C"].clone())), (Some(90), Some("mine".into())));
    assert!(move_profiles(&config).is_empty(), "nothing more to move");
    // A profile folder that is a file: zendo cannot write, and reads the table as before.
    let config = files("nomove", "[profiles.work]\nA = \"1\"\n", &[]);
    std::fs::remove_dir_all(config.with_file_name("profiles")).unwrap();
    std::fs::write(config.with_file_name("profiles"), "").unwrap();
    assert!(move_profiles(&config).is_empty());
    assert_eq!(load(&config, Some("work")).env.map(|e| e["A"].clone()), Some("1".into()));
}

// PROFILE-3: a profile is there when its file is there, or an older table of it.
#[test]
fn a_profile_is_there_when_its_file_is() {
    let config = files("there", "[profiles.old]\nA = \"1\"\n", &[("work", "")]);
    assert!(profile_is_there(&config, "work") && profile_is_there(&config, "old") && !profile_is_there(&config, "home"));
}

// PROFILE-17: `zendo setup --profile work` writes the settings that it changes into the profile file
// only; without `--profile` it writes the config.
#[test]
fn setup_writes_the_settings_into_the_profile_file() {
    let config = files("setup", "# mine\n[notes]\npath = \"/all\"\nmachine = \"m\"\n", &[("work", "[env]\nA = \"1\"\n")]);
    assert_eq!((settings_file(&config, Some("work")), settings_file(&config, None)), (profile_file(&config, "work"), config.clone()));
    let mut cfg = load(&config, Some("work")).cfg;
    let before = cfg.copy();
    cfg.notes = Some(super::super::NotesRepo { path: "/work".into(), machine: "m".into(), sync_seconds: 15 });
    save_into(&settings_file(&config, Some("work")), &before, &cfg).unwrap();
    assert_eq!(std::fs::read_to_string(&config).unwrap(), "# mine\n[notes]\npath = \"/all\"\nmachine = \"m\"\n", "the config stays");
    let l = load(&config, Some("work"));
    assert_eq!((l.cfg.notes.map(|n| n.path.display().to_string()), l.env.map(|e| e["A"].clone())), (Some("/work".into()), Some("1".into())));
    assert_eq!(load(&config, None).cfg.notes.map(|n| n.path.display().to_string()), Some("/all".into()));
}
