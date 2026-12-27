use super::{is_trusted, record, state, state_with, trusts, with_trust};
use crate::text::codex_hooks;
use std::path::PathBuf;
use std::{env, fs};
use zendo_test_support::test_folder;

/// A folder of its own for a test, with a folder of locks; an earlier run leaves nothing.
fn dir(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-codex-trust-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("locks")).unwrap();
    d
}

const USER: &str =
    "# my Codex settings\nmodel = \"gpt\"\n\n[projects.\"/src/a\"]\ntrust_level = \"trusted\"\n";

// CODEXCLI-6: a config without the hashes of the hooks of zendo does not trust them; one with all
// of them does.
#[test]
fn the_config_trusts_the_hooks_only_with_every_hash() {
    assert!(!trusts(USER));
    assert!(!trusts(""));
    let text = with_trust(USER).unwrap();
    assert!(trusts(&text), "{text}");
    let changed = text.replacen("sha256:", "sha256:0", 1);
    assert!(!trusts(&changed), "a hash that changed does not count");
}

// CODEXCLI-7: the record adds only the entries of zendo and keeps the comments and the tables of
// the user.
#[test]
fn the_record_keeps_the_rest_of_the_config() {
    let text = with_trust(USER).unwrap();
    assert!(text.starts_with(USER.trim_end()), "{text}");
    let doc: toml::Table = toml::from_str(&text).unwrap();
    assert_eq!(
        doc["projects"]["/src/a"]["trust_level"].as_str(),
        Some("trusted")
    );
    let state = doc["hooks"]["state"].as_table().unwrap();
    assert_eq!(state.len(), codex_hooks::hooks().len());
    assert_eq!(
        with_trust(&text).unwrap(),
        text,
        "a second record changes nothing"
    );
}

// CODEXCLI-7: the record writes the config of a Codex home, also when the config is not there yet.
#[test]
fn record_writes_the_config() {
    let d = dir("record");
    let config = d.join("config.toml");
    assert!(!is_trusted(&config));
    record(&d.join("locks"), &config).unwrap();
    assert!(is_trusted(&config));
    fs::write(&config, USER).unwrap();
    record(&d.join("locks"), &config).unwrap();
    assert!(is_trusted(&config));
    assert!(
        fs::read_to_string(&config)
            .unwrap()
            .starts_with("# my Codex settings")
    );
}

// CODEXCLI-7: a config that is not TOML stays as it was, and the record says why.
#[test]
fn a_record_that_fails_leaves_the_config() {
    let d = dir("broken");
    let config = d.join("config.toml");
    fs::write(&config, "model = [\n").unwrap();
    assert!(record(&d.join("locks"), &config).is_err());
    assert_eq!(fs::read_to_string(&config).unwrap(), "model = [\n");
}

// CODEXCLI-7: a config that is not UTF-8 stays as it was, byte for byte, and the record says why.
#[test]
fn a_config_that_is_not_utf8_stays() {
    let d = dir("not-utf8");
    let config = d.join("config.toml");
    let bytes = b"model = \"gpt\"\n# caf\xe9\n".to_vec();
    fs::write(&config, &bytes).unwrap();
    assert!(record(&d.join("locks"), &config).is_err());
    assert_eq!(fs::read(&config).unwrap(), bytes);
}

// CMD-32: the state of the trust is the hashes of the hooks of zendo and the records of trust in the
// config: it changes when a record comes, goes or changes, and when a hook of zendo changes.
#[test]
fn the_state_of_the_trust_follows_the_hooks_and_the_records() {
    let none = state(USER);
    assert_eq!(state(USER), none);
    let trusted = with_trust(USER).unwrap();
    assert_ne!(state(&trusted), none, "a record came");
    assert_ne!(
        state(&trusted.replacen("sha256:", "sha256:0", 1)),
        state(&trusted),
        "a record changed"
    );
    let other_hooks = [(
        "/<session-flags>/config.toml:stop:0:0".to_string(),
        "sha256:1".to_string(),
    )];
    assert_ne!(
        state_with(&other_hooks, USER),
        none,
        "the hooks of zendo changed"
    );
}
