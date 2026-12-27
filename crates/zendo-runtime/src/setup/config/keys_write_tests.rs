use super::{KeySeq, KeySpec, Pane, Path, PathBuf, UserConfig, write_keys};
use crate::atomic;
use crate::keys::KeyConfig;
use std::{env, fs};
use zendo_test_support::test_folder;

/// A clean folder of the test: what an interrupted run left goes first.
fn dir(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-keys-write-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).expect("a test folder");
    d
}

fn keys(list: &[&str]) -> Vec<KeySeq> {
    list.iter()
        .map(|s| KeySeq::parse(s).expect("a key"))
        .collect()
}

/// REKEY-16: the keymap file that the config names gets the keys; its comments stay.
#[test]
fn the_keymap_file_gets_the_keys_and_keeps_its_comments() {
    let d = dir("file");
    let file = d.join("keymap.toml");
    fs::write(&file, "# my keys\n[global]\n# the tree\ntoggle_tree = [\"alt-b\", \"ctrl-shift-b\"]  # file tree\nhelp = [\"f1\"]\n").unwrap();
    let cfg = d.join("config.toml");
    fs::write(&cfg, format!("keymap = \"{}\"\n", file.display())).unwrap();
    let got = write_keys(
        &d.join("locks"),
        &cfg,
        (None, None),
        Pane::Global,
        "toggle_tree",
        &keys(&["alt-t", "ctrl-shift-b"]),
    )
    .expect("written");
    assert_eq!(got, file);
    let text = fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("toggle_tree = [\"alt-t\", \"ctrl-shift-b\"]  # file tree"),
        "{text}"
    );
    assert!(
        text.starts_with("# my keys\n[global]\n# the tree\n"),
        "{text}"
    );
    assert!(text.contains("help = [\"f1\"]"), "{text}");
}

/// REKEY-16: a pane that the file does not have comes in as a table.
#[test]
fn a_new_pane_comes_into_the_keymap_file() {
    let d = dir("pane");
    let file = d.join("keymap.toml");
    fs::write(&file, "[global]\nhelp = [\"f1\"]\n").unwrap();
    let cfg = d.join("config.toml");
    fs::write(&cfg, format!("keymap = \"{}\"\n", file.display())).unwrap();
    write_keys(
        &d.join("locks"),
        &cfg,
        (None, None),
        Pane::Read,
        "ask",
        &keys(&["alt-a"]),
    )
    .expect("written");
    let text = fs::read_to_string(&file).unwrap();
    let parsed: KeyConfig = toml::from_str(&text).expect("toml");
    assert_eq!(parsed["read"]["ask"], KeySpec::Many(vec!["alt-a".into()]));
    assert_eq!(parsed["global"]["help"], KeySpec::Many(vec!["f1".into()]));
}

/// REKEY-16: where `[keys.<pane>]` of the config sets the action, the config gets the keys.
#[test]
fn keys_of_the_config_change_in_the_config() {
    let d = dir("config");
    let cfg = d.join("config.toml");
    fs::write(
        &cfg,
        "# mine\nwidth = 80\n\n[keys.read]\nask = \"x\" # ask\n",
    )
    .unwrap();
    let got = write_keys(
        &d.join("locks"),
        &cfg,
        (None, None),
        Pane::Read,
        "ask",
        &keys(&["alt-x"]),
    )
    .expect("written");
    assert_eq!(got, cfg);
    let text = fs::read_to_string(&cfg).unwrap();
    assert!(text.starts_with("# mine\nwidth = 80\n"), "{text}");
    let user = UserConfig::load_from(&cfg);
    assert_eq!(
        user.keys["read"]["ask"],
        KeySpec::Many(vec!["alt-x".into()])
    );
}

/// REKEY-16: without a keymap file, a new `keymap.toml` beside the config, named in the config.
#[test]
fn without_a_keymap_file_a_new_one_comes() {
    let d = dir("new");
    let cfg = d.join("config.toml");
    fs::write(&cfg, "width = 80\n").unwrap();
    let got = write_keys(
        &d.join("locks"),
        &cfg,
        (None, None),
        Pane::Global,
        "toggle_tree",
        &keys(&["alt-t"]),
    )
    .expect("written");
    assert_eq!(got, d.join("keymap.toml"));
    let user = UserConfig::load_from(&cfg);
    assert_eq!(user.width, Some(80));
    let file = user.keymap_file().expect("readable").expect("named");
    assert_eq!(file.len(), 1, "only the changed action: {file:?}");
    assert_eq!(
        file["global"]["toggle_tree"],
        KeySpec::Many(vec!["alt-t".into()])
    );
}

/// REKEY-29: no key is an empty list.
#[test]
fn no_key_is_an_empty_list() {
    let d = dir("empty");
    let cfg = d.join("config.toml");
    write_keys(
        &d.join("locks"),
        &cfg,
        (None, None),
        Pane::Read,
        "peek_disk",
        &[],
    )
    .expect("written");
    let file = UserConfig::load_from(&cfg)
        .keymap_file()
        .expect("readable")
        .expect("named");
    assert_eq!(file["read"]["peek_disk"], KeySpec::Many(Vec::new()));
}

/// REKEY-27: a write that fails says why.
#[test]
fn a_failed_write_says_why() {
    let d = dir("fail");
    let cfg = d.join("config.toml");
    fs::write(
        &cfg,
        format!(
            "keymap = \"{}\"\n",
            d.join("no/such/dir/keymap.toml").display()
        ),
    )
    .unwrap();
    let err = write_keys(
        &d.join("locks"),
        &cfg,
        (None, None),
        Pane::Read,
        "ask",
        &keys(&["alt-a"]),
    )
    .expect_err("no folder");
    assert!(err.contains("keymap.toml"), "{err}");
}

/// A clean folder of the test in the folder of the project, not of the system.
fn own_dir(name: &str) -> PathBuf {
    let d = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/keys-write-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("profiles")).expect("a test folder");
    d
}

/// PROFILE-23: a new key goes into the profile file when it sets the action, or into the keymap
/// file that the profile names; else into the config, and the profile file stays.
#[test]
fn a_new_key_goes_where_the_profile_sets_it() {
    let d = own_dir("profile");
    let (cfg, profile) = (d.join("config.toml"), d.join("profiles/work.toml"));
    fs::write(&cfg, "[keys.read]\nask = [\"alt-a\"]\n").unwrap();
    fs::write(&profile, "[keys.read]\nask = [\"alt-w\"]\n").unwrap();
    let write = |pane: Pane, action: &str, key: &str| {
        write_keys(
            &d.join("locks"),
            &cfg,
            (None, Some(&profile)),
            pane,
            action,
            &keys(&[key]),
        )
        .unwrap()
    };
    assert_eq!(write(Pane::Read, "ask", "alt-x"), profile);
    assert!(
        fs::read_to_string(&profile)
            .unwrap()
            .contains("ask = [\"alt-x\"]")
    );
    assert_eq!(
        fs::read_to_string(&cfg).unwrap(),
        "[keys.read]\nask = [\"alt-a\"]\n",
        "the config stays"
    );
    fs::write(&cfg, "width = 80\n").unwrap();
    let mine = d.join("work-keys.toml");
    fs::write(&profile, format!("keymap = \"{}\"\n", mine.display())).unwrap();
    assert_eq!(write(Pane::Read, "ask", "alt-y"), mine);
    assert!(
        fs::read_to_string(&mine)
            .unwrap()
            .contains("ask = [\"alt-y\"]")
    );
    // `[keys]` of the config goes over the keymap file of the profile: the key goes there.
    fs::write(&cfg, "[keys.global]\ntoggle_tree = [\"alt-b\"]\n").unwrap();
    assert_eq!(write(Pane::Global, "toggle_tree", "alt-t"), cfg);
    assert!(
        fs::read_to_string(&cfg)
            .unwrap()
            .contains("toggle_tree = [\"alt-t\"]")
    );
    fs::write(&profile, "width = 90\n").unwrap();
    fs::write(&cfg, "[keys.read]\nask = [\"alt-a\"]\n").unwrap();
    assert_eq!(write(Pane::Read, "ask", "alt-z"), cfg);
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        "width = 90\n",
        "the profile stays"
    );
}

// ADR 0029, WRITE-5, WRITE-17, REKEY-27: the keymap file gets the keys in place, so a second hard
// link sees them; while a second zendo holds the lock of the file, the write fails, says why, and
// the file stays.
#[cfg(unix)]
#[test]
fn the_keymap_file_is_written_in_place_under_the_lock() {
    let d = dir("in-place");
    let (file, link, locks) = (
        d.join("keymap.toml"),
        d.join("second.toml"),
        d.join("locks"),
    );
    fs::write(&file, "[read]\nask = [\"alt-a\"]\n").unwrap();
    fs::hard_link(&file, &link).unwrap();
    let cfg = d.join("config.toml");
    fs::write(&cfg, format!("keymap = \"{}\"\n", file.display())).unwrap();
    write_keys(
        &locks,
        &cfg,
        (None, None),
        Pane::Read,
        "ask",
        &keys(&["alt-x"]),
    )
    .expect("written");
    assert_eq!(
        fs::read_to_string(&link).unwrap(),
        "[read]\nask = [\"alt-x\"]\n",
        "the second link sees the keys"
    );
    let held = atomic::lock(&locks, &file).unwrap();
    let err = write_keys(
        &locks,
        &cfg,
        (None, None),
        Pane::Read,
        "ask",
        &keys(&["alt-y"]),
    )
    .expect_err("a second zendo holds the lock");
    assert!(err.contains("keymap.toml"), "{err}");
    drop(held);
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[read]\nask = [\"alt-x\"]\n",
        "the file stays"
    );
}

// REKEY-16, WRITE-17, A3R-1: the keys of an action while a second zendo writes the keymap halfway:
// the edit reads the whole text under the lock, and the keys of the second zendo stay.
#[test]
fn a_key_write_keeps_a_change_of_a_keymap_written_halfway() {
    let d = dir("halfway");
    let (cfg, keymap, locks) = (
        d.join("config.toml"),
        d.join("keymap.toml"),
        d.join("locks"),
    );
    fs::write(
        &cfg,
        format!("keymap = {:?}\n", keymap.display().to_string()),
    )
    .unwrap();
    fs::write(&keymap, "# mine\n[read]\nask = [\"alt-a\"]\n").unwrap();
    let theirs = b"# mine\n[read]\nask = [\"alt-b\"]\n";
    atomic::meet_halfway(&locks, &keymap, Some(b"# mine\n"), theirs, || {
        write_keys(
            &locks,
            &cfg,
            (None, None),
            Pane::Read,
            "peek_disk",
            &keys(&["alt-p"]),
        )
    })
    .expect("written");
    let text = fs::read_to_string(&keymap).unwrap();
    assert!(
        text.starts_with("# mine\n[read]\nask = [\"alt-b\"]\n")
            && text.contains("peek_disk = [\"alt-p\"]"),
        "{text}"
    );
}

// REKEY-16, WRITE-17, FAIL-1, A3R-31: a second zendo holds the config, with its backup, and this
// run read no whole text of it. The change of the keys does not choose its file from the defaults
// that stand in for the config: it is refused with the message of the held file, and the config
// and the keymap file of the user keep their text.
#[test]
fn a_key_change_is_refused_while_the_config_is_held_unread() {
    let d = dir("held");
    let (cfg, mine, locks) = (d.join("config.toml"), d.join("mine.toml"), d.join("locks"));
    fs::write(&mine, "[read]\n").unwrap();
    let held = atomic::lock(&locks, &cfg).unwrap();
    fs::write(
        cfg.with_file_name("config.toml~~"),
        format!("keymap = \"{}\"\n", mine.display()),
    )
    .unwrap();
    fs::write(&cfg, "keym").unwrap();
    let got = write_keys(
        &locks,
        &cfg,
        (None, None),
        Pane::Read,
        "ask",
        &keys(&["alt-x"]),
    );
    drop(held);
    assert!(
        got.as_ref()
            .is_err_and(|e| e.contains("a second zendo holds its lock")
                && e.contains(&cfg.display().to_string())),
        "{got:?}"
    );
    assert_eq!(
        fs::read_to_string(&cfg).unwrap(),
        "keym",
        "the config stays"
    );
    assert_eq!(
        fs::read_to_string(&mine).unwrap(),
        "[read]\n",
        "the keymap of the user stays"
    );
    assert!(!d.join("keymap.toml").exists(), "no new keymap file");
}
