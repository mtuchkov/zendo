use super::{config_of, home};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// CODEXCLI-9: the Codex home is `$CODEX_HOME` of the agents, else `.codex` in the home folder.
#[test]
fn the_codex_home_comes_from_the_agents() {
    let env = BTreeMap::from([("CODEX_HOME".to_string(), "/tmp/codex-x".to_string())]);
    assert_eq!(
        home(&env, Path::new("/home/u")),
        PathBuf::from("/tmp/codex-x")
    );
    assert_eq!(
        home(&Default::default(), Path::new("/home/u")),
        PathBuf::from("/home/u/.codex")
    );
}

// CODEXCLI-6: Codex runs with the variables of the agents, so their `CODEX_HOME` names its config.
#[test]
fn the_codex_config_follows_the_agents() {
    let env = BTreeMap::from([("CODEX_HOME".to_string(), "/tmp/codex-y".to_string())]);
    assert_eq!(
        config_of(&env, PathBuf::from("/home/u/.codex")),
        PathBuf::from("/tmp/codex-y/config.toml")
    );
    assert_eq!(
        config_of(&Default::default(), PathBuf::from("/home/u/.codex")),
        PathBuf::from("/home/u/.codex/config.toml")
    );
}
