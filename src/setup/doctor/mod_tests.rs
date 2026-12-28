use super::{
    AFTER_UPGRADE, BTreeMap, Build, Duration, INSTALL_LINE, Out, Path, PathBuf, Paths, SYSTEM_CA,
    UPDATE_EVERY, UserConfig, after_upgrade, agent_vars, config, config_checks, handoff_key,
    has_api_key, is_claude_agent, is_tls_error, is_zendo_repo, npm_errors, settings, setup,
    upgrade, version_line, with_system_ca,
};
use crate::setup::doctor::agent_checks::codex_note;
use crate::setup::doctor::upgrade::cached_head;
use crate::setup::doctor::upgrade::same_commit;
use crate::setup::doctor::version::help_version_for;
use crate::setup::doctor::version::version_line_in;
use crate::setup::{config as setup_config, sync};
use std::fs::Permissions;
use std::process::Stdio;
use std::{env, fs, path, process};
use tokio::runtime::Builder;
use zendo_test_support::test_folder;

#[test]
fn npm_errors_keep_the_reason_and_the_log() {
    let out = "npm error code ECONNREFUSED\nnpm error syscall connect\nnpm error errno ECONNREFUSED\nnpm error FetchError: request to https://r/x failed\nnpm error more\nnpm error A complete log of this run can be found in: /x.log";
    let e = npm_errors(out);
    assert!(
        e.contains("ECONNREFUSED") && e.contains("FetchError") && e.contains("/x.log"),
        "{e}"
    );
    assert!(!e.contains("npm error more"));
    assert_eq!(npm_errors("weird\noutput\n"), "weird\noutput");
}

#[test]
fn this_checkout_is_the_zendo_repo() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(is_zendo_repo(here));
    assert!(!is_zendo_repo(&here.join("src")));
    assert!(
        version_line().starts_with(&format!("zendo {} (", env!("CARGO_PKG_VERSION"))),
        "{}",
        version_line()
    );
}

#[test]
fn short_and_long_commits_match() {
    assert!(same_commit("a809f25d", "a809f25d3c1e"));
    assert!(same_commit("a809f25d3c1e", "a809f25"));
    assert!(!same_commit("a809f25", "865312a"));
    assert!(!same_commit("", "865312a"));
}

// CMD-4, CMD-20, ADR 0023: zendo asks GitHub at most once a day; while the last check is younger,
// its answer holds, and an empty answer (GitHub did not answer) gives no notice.
#[test]
fn the_update_check_asks_github_once_a_day() {
    let now = 1_000_000;
    let day = UPDATE_EVERY.as_secs();
    assert_eq!(day, 24 * 3600);
    assert_eq!(
        cached_head(Some((now - 60, "a809f25".into())), now),
        Some(Some("a809f25".into())),
        "fresh: no network"
    );
    assert_eq!(
        cached_head(Some((now - 60, String::new())), now),
        Some(None),
        "fresh, GitHub did not answer"
    );
    assert_eq!(
        cached_head(Some((now - day, "a809f25".into())), now),
        None,
        "a day old: ask again"
    );
    assert_eq!(cached_head(None, now), None, "never asked");
}

// ADR 0023: the ssh of a check or an upgrade accepts no new host key without the user.
#[test]
fn ssh_accepts_no_new_host_key() {
    let env = super::upgrade::git_env();
    assert!(
        env.get("GIT_SSH_COMMAND")
            .is_none_or(|c| !c.contains("accept-new")),
        "{env:?}"
    );
}

#[test]
fn claude_is_detected_by_package_name() {
    assert!(is_claude_agent(
        "npx -y @agentclientprotocol/claude-agent-acp@0.106.0"
    ));
    assert!(is_claude_agent(
        "node /home/x/.local/share/zendo/agent/node_modules/@agentclientprotocol/claude-agent-acp/dist/index.js"
    ));
    assert!(!is_claude_agent(
        "/home/claude/zendo/target/debug/zendo-mock-agent"
    ));
}

#[test]
fn detects_the_npm_tls_error_from_the_field() {
    let s = "npm error code UNABLE_TO_VERIFY_LEAF_SIGNATURE\nnpm error request to https://registry.npmjs.org/x failed, reason: unable to verify the first certificate";
    assert!(is_tls_error(s));
    assert!(!is_tls_error("npm error code E404"));
}

#[test]
fn system_ca_is_appended_once() {
    let mut env = BTreeMap::new();
    env.insert(
        "NODE_OPTIONS".to_string(),
        "--max-old-space-size=4096".to_string(),
    );
    let e = with_system_ca(&env);
    assert_eq!(
        e["NODE_OPTIONS"],
        "--max-old-space-size=4096 --use-system-ca"
    );
    assert_eq!(with_system_ca(&e)["NODE_OPTIONS"], e["NODE_OPTIONS"]);
}

// PANES-28: zendo doctor names the hand-off key of the keymap of the user, not ctrl-o.
#[test]
fn doctor_names_the_handoff_key_of_the_user() {
    let cfg = UserConfig {
        keys: toml::from_str("[chat]\nhandoff = [\"ctrl-k\"]\n").unwrap(),
        ..UserConfig::default()
    };
    let key = handoff_key(&cfg);
    assert_eq!(key, "^k");
    assert!(codex_note(&key).contains("(^k)") && !codex_note(&key).contains("ctrl-o"));
}

// PANES-31: the help shows only the version, and the commit and the local copy only for a build
// with uncommitted changes.
#[test]
fn the_help_shows_the_details_of_the_version_only_for_a_build_with_changes() {
    // The home folder is an argument: another test changes `HOME` of the process while this one runs.
    let home = "/no/such/home";
    assert_eq!(
        help_version_for(false, home),
        format!("zendo {}", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(help_version_for(true, home), version_line_in(home));
}

// CMD-22: git and cargo take settings from the folder where they start, so the upgrade starts them
// in the data folder of zendo, not in the folder of the user, which can be a repository that the
// user does not trust.
#[test]
fn the_upgrade_starts_its_programs_outside_the_folder_of_the_user() {
    let dir = setup_config::data_dir();
    let cargo = super::upgrade::in_data_dir(process::Command::new("true"));
    assert_eq!(cargo.get_current_dir(), Some(dir.as_path()));
    let args = super::upgrade::ls_remote("https://example.invalid/zendo");
    assert_eq!(
        args[..3],
        [
            "-C".to_string(),
            dir.display().to_string(),
            "ls-remote".to_string()
        ]
    );
}

// CMD-8: after an upgrade, the new program runs `zendo doctor --fix`.
#[test]
fn an_upgrade_ends_with_doctor_fix() {
    assert_eq!(AFTER_UPGRADE, ["doctor", "--fix"]);
}

// ENV-5: an agent that starts after `zendo setup` saved `system_ca` gets the system CA in the same
// run; without the setting, the agent environment as it is.
#[test]
fn the_system_ca_of_the_config_counts_in_the_same_run() {
    let paths = Paths {
        root: PathBuf::new(),
        notes_dir: PathBuf::new(),
        repo_notes: PathBuf::new(),
        env: Default::default(),
        agents_off: None,
        settings: PathBuf::new(),
        locks: PathBuf::new(),
        answers: Default::default(),
    };
    let on = UserConfig {
        system_ca: Some(true),
        ..Default::default()
    };
    assert!(agent_vars(&on, &paths)["NODE_OPTIONS"].contains(SYSTEM_CA));
    assert!(!agent_vars(&UserConfig::default(), &paths).contains_key("NODE_OPTIONS"));
}

// ENV-1: the checks of the network and of the login look at the agent environment: a CA file and
// an API key that only a profile sets count.
#[test]
fn the_checks_look_at_the_agent_environment() {
    let env = BTreeMap::from([
        (
            "NODE_EXTRA_CA_CERTS".to_string(),
            "/zendo-no-such/ca.pem".to_string(),
        ),
        ("ANTHROPIC_API_KEY".to_string(), "k".to_string()),
    ]);
    let mut o = Out::new();
    config_checks::check_network(&env, &mut o);
    assert!(o.failed, "the CA file of the agent environment is missing");
    assert!(has_api_key(&env));
}

// PROFILE-17, PROFILE-22: `--notes-repo off` with `--profile` is `notes = false`, which goes over the
// notes repo of the config; without `--profile` it removes `[notes]`.
#[test]
fn notes_repo_off_in_a_profile_is_false() {
    let mut o = Out::new();
    let repo = || {
        Some(config::Notes::Repo(config::NotesRepo {
            path: "/n".into(),
            machine: "m".into(),
            sync_seconds: 15,
        }))
    };
    let mut cfg = UserConfig {
        notes: repo(),
        ..Default::default()
    };
    assert_eq!(
        settings::set_notes_repo(&mut cfg, Some("off"), true, &mut o),
        Some(false)
    );
    assert!(
        matches!(cfg.notes, Some(config::Notes::Off)),
        "{:?}",
        cfg.notes
    );
    let mut cfg = UserConfig {
        notes: repo(),
        ..Default::default()
    };
    settings::set_notes_repo(&mut cfg, Some("off"), false, &mut o);
    assert!(cfg.notes.is_none());
}

// PROFILE-20: after a save, the checks of setup see the settings as they are now: an error that the
// save fixed is not named.
#[test]
fn setup_checks_the_settings_that_it_saved() {
    let dir = test_folder::own(path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/setup-saved-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("profiles")).unwrap();
    let config = dir.join("config.toml");
    fs::write(&config, "").unwrap();
    fs::write(dir.join("profiles/work.toml"), "notes = false\n").unwrap();
    let env = config::AgentEnv {
        profile: Some("work".into()),
        off: [("notes".to_string(), "notes: broken".to_string())].into(),
        ..Default::default()
    };
    let p = path::PathBuf::from("/r");
    let paths = Paths {
        root: p.clone(),
        notes_dir: p.clone(),
        repo_notes: p.clone(),
        env,
        agents_off: None,
        settings: dir.join("profiles/work.toml"),
        locks: dir.join("locks"),
        answers: Default::default(),
    };
    assert!(setup::with_saved(&paths, &config).env.off.is_empty());
}

/// A program `name` in `dir` that leaves a mark in `marks` and fails: no git or cargo of the
/// system runs, even when the refusal of a development build is broken.
fn fake_program(dir: &Path, name: &str, marks: &Path) {
    let path = dir.join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho {name} >> {}\nexit 1\n", marks.display()),
    )
    .unwrap();
    process::Command::new("/bin/chmod")
        .arg("755")
        .arg(&path)
        .status()
        .unwrap();
}

/// Runs the test `test` of this module again in a child process with the variable `child`, a
/// home of its own and a PATH of fake git and cargo: the test changes no environment of its own
/// process. Gives what the child said, after a check that its test passed, and the programs that
/// it started.
fn upgrade_in_child(test: &str, child: &str) -> (String, String) {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-upgrade-child-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let marks = dir.join("started");
    fake_program(&bin, "git", &marks);
    fake_program(&bin, "cargo", &marks);
    let name = module_path!()
        .split_once("::")
        .map_or("", |(_, m)| m)
        .to_string()
        + "::"
        + test;
    let out = process::Command::new(env::current_exe().unwrap())
        .args([name.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(child, "1")
        .env("PATH", &bin)
        .env("HOME", &dir)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .env_remove("CARGO_HOME")
        .env_remove("CARGO_INSTALL_ROOT")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success() && said.contains("1 passed"), "{said}");
    (said, fs::read_to_string(&marks).unwrap_or_default())
}

/// In the child process of `upgrade_in_child`: `zendo upgrade` of the build `build` fails.
fn upgrade_fails(build: Build) {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    assert!(!runtime.block_on(upgrade(false, build, false)));
}

// CMD-29: `zendo upgrade` of a development build says to run install-dev.sh, fails, and starts
// neither git nor cargo.
#[test]
fn the_upgrade_of_a_dev_build_says_to_run_install_dev() {
    const CHILD: &str = "ZENDO_TEST_DEV_UPGRADE_CHILD";
    if env::var_os(CHILD).is_some() {
        return upgrade_fails(Build::Dev);
    }
    let (said, started) =
        upgrade_in_child("the_upgrade_of_a_dev_build_says_to_run_install_dev", CHILD);
    assert!(said.contains("install-dev.sh"), "{said}");
    assert!(started.is_empty(), "started: {started}");
}

// CMD-35: `zendo upgrade` of a release build gives the line of install.sh in place of a build
// with cargo: it fails, and starts neither git nor cargo.
#[test]
fn the_upgrade_of_a_release_build_runs_no_cargo() {
    const CHILD: &str = "ZENDO_TEST_RELEASE_UPGRADE_CHILD";
    if env::var_os(CHILD).is_some() {
        return upgrade_fails(Build::Release);
    }
    let (said, started) = upgrade_in_child("the_upgrade_of_a_release_build_runs_no_cargo", CHILD);
    assert!(said.contains(INSTALL_LINE), "{said}");
    assert!(started.is_empty(), "started: {started}");
}

// CMD-30, CMD-31: `zendo upgrade` gives `zendo doctor --fix` its own input, so in a terminal the
// questions come there; the upgrade of the top bar gives it none, so it asks nothing. The test runs
// in a child process of its own whose input is a known file: the input of nextest is no input.
#[test]
fn the_fix_after_an_upgrade_gets_the_terminal_of_the_command_only() {
    use std::os::unix::fs::PermissionsExt;
    const CHILD: &str = "ZENDO_TEST_AFTER_UPGRADE_CHILD";
    if let Some(dir) = env::var_os(CHILD).map(PathBuf::from) {
        // The program copies its input. The upgrade of the top bar runs first: had it the input of
        // the command, it would read its text, and the command after it would read none.
        for (terminal, name) in [(false, "top-bar"), (true, "command")] {
            let script = format!("#!/bin/sh\ncat > '{}'\n", dir.join(name).display());
            fs::write(dir.join("new-zendo"), script).unwrap();
            fs::set_permissions(dir.join("new-zendo"), Permissions::from_mode(0o755)).unwrap();
            after_upgrade(&dir.join("new-zendo"), terminal)
                .status()
                .unwrap();
        }
        return;
    }
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-after-upgrade-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("input-of-the-upgrade");
    fs::write(&input, "the input of the upgrade\n").unwrap();
    let name = module_path!()
        .split_once("::")
        .map_or("", |(_, m)| m)
        .to_string()
        + "::the_fix_after_an_upgrade_gets_the_terminal_of_the_command_only";
    let out = process::Command::new(env::current_exe().unwrap())
        .args([name.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, &dir)
        .stdin(fs::File::open(&input).unwrap())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let seen = |name: &str| {
        fs::read_to_string(dir.join(name))
            .unwrap()
            .trim()
            .to_string()
    };
    assert_eq!(seen("top-bar"), "", "the upgrade of the top bar gives none");
    assert_eq!(
        seen("command"),
        "the input of the upgrade",
        "`zendo upgrade` passes its input on"
    );
}

/// A folder of the test `name` with the config `config` and a repository file `team` at `main`,
/// whose content has the consent of the user: the paths of a run of setup there, and the config.
fn team_run(name: &str, config: &str, team: &str) -> (Paths, path::PathBuf) {
    let dir = test_folder::own(
        path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("target/test-files/{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("main")).unwrap();
    fs::write(dir.join("config.toml"), config).unwrap();
    fs::write(dir.join("main/zendo.toml"), team).unwrap();
    let repo = config::repo_file::RepoFile {
        root: dir.join("main"),
        home: dir.clone(),
        user: Some("u".into()),
        allowed: vec![config::repo_file::hash(team.as_bytes())],
    };
    let env = config::AgentEnv {
        repo: Some(repo),
        ..Default::default()
    };
    let p = path::PathBuf::from("/r");
    (
        Paths {
            root: p.clone(),
            notes_dir: p.clone(),
            repo_notes: p,
            env,
            agents_off: None,
            settings: dir.join("config.toml"),
            locks: dir.join("locks"),
            answers: Default::default(),
        },
        dir.join("config.toml"),
    )
}

// REPO-12: `setup names the file that wins`: when a later layer sets a setting that setup wrote,
// setup names that file; a setting that no later layer sets is not named.
#[test]
fn setup_names_the_file_that_wins() {
    let (paths, config) = team_run("setup-wins", "", "system_ca = true\n");
    fs::write(
        config.with_file_name("config.overrides.toml"),
        "agent = \"x\"\n",
    )
    .unwrap();
    let before = setup::settings_of(&paths, &config);
    let after = UserConfig {
        agent: Some("codex".into()),
        system_ca: Some(false),
        tips: Some(false),
        ..before.copy()
    };
    let mut o = Out::new();
    assert!(settings::save_settings(
        &paths,
        &config,
        (&before, &after),
        &mut o
    ));
    let text = o.text();
    assert!(
        text.contains("agent") && text.contains("config.overrides.toml"),
        "{text}"
    );
    assert!(
        text.contains("system_ca") && text.contains("main/zendo.toml"),
        "{text}"
    );
    assert!(!text.contains("tips"), "{text}");
}

// REPO-13: `doctor fix writes no layer`: the save of `zendo doctor --fix` and of setup, through
// the save that both use, writes only
// what it changed into the config, and the move of the older profiles (PROFILE-18) writes only the
// config and the profile file: the repository file and the overrides files keep every byte, and no
// setting of them goes into the config.
#[test]
fn doctor_fix_writes_no_layer() {
    let (paths, config) = team_run(
        "fix-no-layer",
        "# mine\n[profiles.work]\nA = \"1\"\n",
        "width = 90\n",
    );
    let overrides = config.with_file_name("config.overrides.toml");
    fs::write(&overrides, "sound = false\n").unwrap();
    let before = setup::settings_of(&paths, &config);
    assert_eq!(
        (before.width, before.sound),
        (Some(90), Some(false)),
        "the run has the settings of the layers"
    );
    let after = UserConfig {
        agent: Some("codex".into()),
        ..before.copy()
    };
    assert!(settings::save_settings(
        &paths,
        &config,
        (&before, &after),
        &mut Out::new()
    ));
    config::move_old::move_profiles(&paths.locks, &config);
    let text = fs::read_to_string(&config).unwrap();
    assert!(
        text.contains("agent = \"codex\"") && !text.contains("width") && !text.contains("sound"),
        "{text}"
    );
    assert_eq!(fs::read_to_string(&overrides).unwrap(), "sound = false\n");
    assert_eq!(
        fs::read_to_string(config.with_file_name("main/zendo.toml")).unwrap(),
        "width = 90\n"
    );
}

// REPO-13, CMD-19: setup decides on the settings of the file that it writes, not on a later layer:
// with `agent` in a repository file that the user consented to, setup keeps the agent of the
// config, and its save writes nothing of the repository file into the config.
#[test]
fn setup_keeps_the_agent_of_the_config() {
    let (paths, config) = team_run(
        "setup-own-agent",
        "agent = \"codex\"\n",
        "agent = \"team-wrapper\"\n",
    );
    assert_eq!(
        setup::settings_of(&paths, &config).agent.as_deref(),
        Some("team-wrapper"),
        "the repository file sets the agent of the run"
    );
    let mut cfg = settings::start_settings(&paths, &config);
    let before = cfg.copy();
    cfg.agent = settings::agent_plan(&paths, &config, &cfg, None).1;
    assert!(settings::save_settings(
        &paths,
        &config,
        (&before, &cfg),
        &mut Out::new()
    ));
    assert_eq!(fs::read_to_string(&config).unwrap(), "agent = \"codex\"\n");
}

// REPO-13, PROFILE-17: `--notes-repo` writes into the table `[notes]` of the config only what the
// config and setup give: the keys of `[notes]` that an overrides file sets stay there, and none
// goes into the config.
#[test]
fn setup_writes_no_key_of_a_later_layer_into_a_table() {
    let (paths, config) = team_run(
        "setup-own-notes",
        "[notes]\npath = \"/old\"\nmachine = \"m\"\n",
        "width = 90\n",
    );
    let overrides = config.with_file_name("config.overrides.toml");
    fs::write(&overrides, "[notes]\nsync_seconds = 999\n").unwrap();
    let clone = config.with_file_name("notes-clone");
    fs::create_dir_all(&clone).unwrap();
    sync::git(&clone, &["init", "-q"], Duration::from_secs(20)).unwrap();
    let mut cfg = settings::start_settings(&paths, &config);
    let before = cfg.copy();
    assert_eq!(
        settings::set_notes_repo(
            &mut cfg,
            Some(clone.to_str().unwrap()),
            false,
            &mut Out::new()
        ),
        Some(true)
    );
    assert!(settings::save_settings(
        &paths,
        &config,
        (&before, &cfg),
        &mut Out::new()
    ));
    let text = fs::read_to_string(&config).unwrap();
    assert!(
        text.contains(&format!(
            "path = \"{}\"",
            clone.canonicalize().unwrap().display()
        )) && text.contains("machine = \"m\""),
        "{text}"
    );
    assert!(
        !text.contains("sync_seconds") && !text.contains("width"),
        "{text}"
    );
    assert_eq!(
        fs::read_to_string(&overrides).unwrap(),
        "[notes]\nsync_seconds = 999\n"
    );
}

// PROFILE-11, CMD-15, REPO-13: setup installs the adapter of the agent of the run, from every
// layer: the profile that `[profile_dirs]` chose for the folder (the profile of the run, with no
// `--profile`), or a repository file that the user consented to. It keeps the agent of the file
// that it writes; `--agent` changes it there.
#[test]
fn setup_installs_the_adapter_of_the_agent_of_the_run() {
    let (mut paths, config) = team_run("setup-run-agent", "", "width = 90\n");
    fs::create_dir_all(config.with_file_name("profiles")).unwrap();
    fs::write(
        config.with_file_name("profiles/work.toml"),
        "agent = \"codex\"\n",
    )
    .unwrap();
    paths.env.profile = Some("work".into());
    let own = settings::start_settings(&paths, &config);
    let (profile, agent) = settings::agent_plan(&paths, &config, &own, None);
    assert_eq!(
        (profile.map(|p| p.id), agent),
        (Some("codex"), None),
        "the profile of the folder"
    );
    let (paths, config) = team_run("setup-team-agent", "sound = false\n", "agent = \"codex\"\n");
    let mut cfg = settings::start_settings(&paths, &config);
    let before = cfg.copy();
    let (profile, agent) = settings::agent_plan(&paths, &config, &cfg, None);
    assert_eq!(
        (profile.map(|p| p.id), agent.clone()),
        (Some("codex"), None),
        "the repository file"
    );
    cfg.agent = agent;
    assert!(settings::save_settings(
        &paths,
        &config,
        (&before, &cfg),
        &mut Out::new()
    ));
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "sound = false\n",
        "the config keeps its own agent"
    );
    let (profile, agent) = settings::agent_plan(&paths, &config, &cfg, Some("claude"));
    assert_eq!(
        (profile.map(|p| p.id), agent),
        (Some("claude"), None),
        "--agent"
    );
    assert_eq!(
        settings::agent_plan(&paths, &config, &cfg, Some("my-wrapper"))
            .1
            .as_deref(),
        Some("my-wrapper")
    );
}

// KEEP-14: doctor says that the question at the quit does not come while `ask_to_keep_settings` is
// false, and says nothing of it otherwise.
#[test]
fn doctor_names_the_settings_that_the_quit_does_not_ask_for() {
    let o = Out::new();
    let cfg = UserConfig {
        ask_to_keep_settings: Some(false),
        ..Default::default()
    };
    config_checks::settings_on_exit(&cfg, &o);
    assert!(
        o.text().contains("settings on exit not asked"),
        "{}",
        o.text()
    );
    let quiet = Out::new();
    config_checks::settings_on_exit(&UserConfig::default(), &quiet);
    assert_eq!(quiet.text(), "");
}
