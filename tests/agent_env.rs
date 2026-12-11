//! The agent environment (docs/zendo/agent-env.md) and the threads of the profiles
//! (docs/zendo/agent-profiles.md): every agent that zendo starts gets the same variables, also in a
//! worktree whose `.envrc` git ignores.

mod common;
use common::*;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::agent::api::Api;
use zendo::core::app::{Config, Focus, session_key};
use zendo::runtime::Driver as App;
use zendo::session::Command;
use zendo::setup::config::{self, AgentEnv, UserConfig};

/// A clean folder of the test `name`: what an interrupted run left goes first.
fn fresh(name: &str) -> PathBuf {
    let dir = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-agent-env-it-{name}-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(&dir).unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "init.defaultBranch=main"]).args(args).current_dir(dir).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A program at `path` that writes the probe line of its environment to `<path>.env`, answers
/// `auth status` with a login, and answers a question of `claude -p`.
fn probe(path: &Path) -> PathBuf {
    let script = "#!/bin/sh\nprintf 'probe=%s:%s:%s\\n' \"$CLAUDE_CONFIG_DIR\" \"$FROM_ENVRC\" \"$HOME\" >> \"$0.env\"\n\
        [ \"$1 $2\" = \"auth status\" ] && { echo '{\"loggedIn\": true}'; exit 0; }\n\
        read -r line\necho '{\"type\": \"result\", \"subtype\": \"success\", \"is_error\": false, \"result\": \"ok\"}'\n";
    std::fs::write(path, script).unwrap();
    let mut p = std::fs::metadata(path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
    std::fs::set_permissions(path, p).unwrap();
    path.with_extension("env")
}

fn wait_for(secs: u64, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done() {
        assert!(Instant::now() < end, "timeout");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The app of the worktree `wt`, with the agent environment `env`, as `main` makes it: the test
/// runtime does each command of the core at once.
fn app_in(wt: &Path, env: AgentEnv) -> App {
    app_with(wt, env, zendo::core::app::Programs::default())
}

/// The app of `app_in`, with the programs of the terminals of the test.
fn app_with(wt: &Path, env: AgentEnv, programs: zendo::core::app::Programs) -> App {
    let cfg = Config { root: wt.to_path_buf(), notes_dir: wt.join("docs/notes"), agent: env!("CARGO_BIN_EXE_zendo-mock-agent").into(), agent_env: env, offline: false, notes_repo: None, notes_off: None, user_config: wt.join("zendo-config.toml"), programs };
    App::new(cfg).unwrap()
}

// ENV-1, ENV-2, ENV-3: `agent env reaches every agent`: with `--profile work`, a session in a
// worktree, the chat agent, the light model and its login check get the profile over the gitignored
// `.envrc` of the main checkout, over the environment of zendo.
#[tokio::test(flavor = "multi_thread")]
async fn agent_env_reaches_every_agent() {
    let base = fresh("every");
    let main = base.join("main");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    std::fs::write(main.join(".gitignore"), ".envrc\n").unwrap();
    git(&main, &["add", ".gitignore"]);
    git(&main, &["commit", "-q", "-m", "init"]);
    git(&main, &["worktree", "add", "-q", "-b", "wt", "../wt"]);
    std::fs::write(main.join(".envrc"), "export CLAUDE_CONFIG_DIR=A\nFROM_ENVRC=1\n").unwrap();
    let config_file = write(&base.join("config.toml"), &format!("trusted_dirs = [{{ dir = \"{}\", user = \"tester\" }}]\n\n[profiles.work]\nCLAUDE_CONFIG_DIR = \"B\"\n", base.display()));
    let (cfg, _) = UserConfig::read_from(&config_file);
    let wt = base.join("wt");
    let home = std::env::var("HOME").unwrap_or_default();
    let want = |dir: &str| format!("probe={dir}:1:{home}");
    // As `main` builds it: in a trusted folder, without a terminal.
    let run = config::trust::Command { checks: false, saves: true };
    let env_of = |flag| config::trust::run_env(&cfg, config::trust::Owner { config: &config_file, locks: &base.join("locks"), home: Some(Path::new(&home)), user: Some("tester") }, &wt, flag, run, None).unwrap();
    assert!(env_of(None).vars.get("CLAUDE_CONFIG_DIR").is_some_and(|v| v == "A"), "without a profile, .envrc");
    let env = env_of(Some("work"));

    // A Claude Code session in a terminal of zendo, in the worktree.
    let script = "printf 'probe=%s:%s:%s\\n' \"$CLAUDE_CONFIG_DIR\" \"$FROM_ENVRC\" \"$HOME\"; sleep 5".to_string();
    let handoff = Some(Command { program: "/bin/sh".into(), args: vec!["-c".into(), script], claude: false, codex: None });
    let mut a = app_with(&wt, env.clone(), zendo::core::app::Programs { handoff, ..Default::default() });
    a.transcript(zendo::core::transcript::Msg::Session { key: session_key(0), id: "s1".into(), resumed: false });
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'o');
    let end = Instant::now() + Duration::from_secs(10);
    while !a.terminal_text(0).contains(&want("B")) {
        assert!(Instant::now() < end, "the session got no variables: {}", a.terminal_text(0));
        a.tick();
        std::thread::sleep(Duration::from_millis(20));
    }

    // The light model: its login check and a question (`claude -p`).
    let light = probe(&base.join("claude"));
    let api = Api { path: base.join("claude"), model: "m".into(), effort: None, env: env.vars.clone() };
    assert!(api.usable());
    assert_eq!(zendo::agent::api::ask(&api, &zendo::agent::api::Question::Keys(1), "q", None).as_deref(), Ok("ok"));
    let lines = std::fs::read_to_string(&light).unwrap();
    assert_eq!(lines.lines().collect::<Vec<_>>(), [want("B"), want("B")], "{lines}");

    // The agent of the chat (ACP): the program starts with the variables, then stops.
    let acp = probe(&base.join("acp"));
    let (_h, _rx) = zendo::agent::spawn(base.join("acp").display().to_string(), env.vars.clone(), wt.clone(), None);
    wait_for(10, || std::fs::read_to_string(&acp).is_ok_and(|t| t.contains(&want("B"))));
}

fn write(path: &Path, text: &str) -> PathBuf {
    std::fs::write(path, text).unwrap();
    path.to_path_buf()
}

/// Write the state of `a` as the runtime writes it: `.zendo/db.json` of the repository.
fn save(a: &App, root: &Path) {
    let dir = zendo::setup::state::dir(root);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("db.json"), a.state.text()).unwrap();
}

/// The agent of a turn that runs tells its session `id`: zendo keeps it for the thread `key`.
fn session_told(a: &mut App, key: &str, id: &str) {
    a.open_panel();
    ask_slow(a);
    a.on_agent(zendo::agent::Event::Session { key: key.into(), id: id.into(), resumed: false });
}

// PROFILE-4, PROFILE-6: `threads are kept per profile`: the thread of a profile resumes only with
// that profile, and a thread that zendo recorded before profiles is the thread without one.
#[tokio::test]
async fn threads_are_kept_per_profile() {
    let root = repo("agent-env-threads", &[("docs/notes/a.md", "# A\n")]);
    let key = session_key(0);
    let with = |profile: Option<&str>| app_in(&root, AgentEnv { profile: profile.map(str::to_string), ..Default::default() });
    let mut old = with(None);
    session_told(&mut old, &key, "before-profiles");
    save(&old, &root);
    let mut work = with(Some("work"));
    assert_eq!(work.state.session(&work.cfg.threads_key(), &key), None, "the thread without a profile is not the one of work");
    session_told(&mut work, &key, "of-work");
    save(&work, &root);
    let none = with(None);
    assert_eq!(none.state.session(&none.cfg.threads_key(), &key).as_deref(), Some("before-profiles"));
    let work = with(Some("work"));
    assert_eq!(work.state.session(&work.cfg.threads_key(), &key).as_deref(), Some("of-work"));
}

// ENV-1, ENV-5, TERM-77: the shell of a terminal of zendo gets the agent environment, so a
// `claude` that the user starts there uses the same account. The variables that select the startup
// files of the shell stay as they are, and the shell does not get the system CA that zendo adds
// for the agents.
#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_shell_gets_the_agent_env() {
    let root = repo("agent-env-shell", &[("docs/notes/a.md", "# A\n")]);
    let vars = [("FROM_ENVRC", "1"), ("ZDOTDIR", "/zendo-no-such"), ("BASH_ENV", "/zendo-no-such"), ("NODE_OPTIONS", "--trace --use-system-ca")];
    let env = AgentEnv { vars: vars.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), node_before_ca: Some(Some("--trace".into())), ..Default::default() };
    let mut a = app_with(&root, env, zendo::core::app::Programs { shell: Some("/bin/sh".into()), ..Default::default() });
    a.open_shell(0, &root);
    let n = zendo::session::shell(0);
    a.term_write(n, b"echo got=$FROM_ENVRC:$ZDOTDIR:$BASH_ENV:$NODE_OPTIONS=\r");
    a.settle();
    let want = format!("got=1:{}:{}:--trace=", std::env::var("ZDOTDIR").unwrap_or_default(), std::env::var("BASH_ENV").unwrap_or_default());
    let end = Instant::now() + Duration::from_secs(10);
    while !a.terminal_text(n).contains(&want) {
        assert!(Instant::now() < end, "the shell got other variables than {want}: {}", a.terminal_text(n));
        a.tick();
        std::thread::sleep(Duration::from_millis(20));
    }
}

// PROFILE-8: the name of the profile stands at the left end of the top line, before the path, as a
// badge in the blue of the theme, as the name of the pane in the status bar; without a profile the
// top line has no badge.
#[test]
fn the_profile_shows_at_the_top() {
    let root = repo("agent-env-top", &[("docs/notes/a.md", "# A\n")]);
    let mut a = app_in(&root, AgentEnv { profile: Some("work".into()), ..Default::default() });
    let buf = rekey::frame(&mut a);
    let (blue, ink) = (zendo::core::app::info::theme(&a).ext.doc, zendo::core::app::info::theme(&a).bg);
    let (x, _) = rekey::find(&buf, " work ", Some(0)).expect("the profile in the top line");
    let path = rekey::find(&buf, "docs/notes", Some(0)).expect("the path in the top line").0;
    assert!(x == 2 && x < path, "the badge is first: {x}, the path at {path}");
    for dx in 0..6 {
        let cell = &buf[(x + dx, 0)];
        assert_eq!((cell.bg, cell.fg), (blue, ink), "cell {dx} of the badge");
    }
    let mut plain = app_in(&root, AgentEnv::default());
    let buf = rekey::frame(&mut plain);
    assert!((0..buf.area.width).all(|x| buf[(x, 0)].bg != blue), "no badge without a profile");
    assert_eq!(rekey::find(&buf, "main · docs/notes", Some(0)).map(|p| p.0), Some(2), "the branch and the path stay at the left end");
}

/// Run `zendo doctor` with the agent command `agent` in `root`, with `home` as the home folder and
/// no terminal. Returns the output.
fn doctor(root: &Path, home: &Path, agent: &Path) -> String {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_zendo"))
        .args(["doctor", "--agent-cmd", &agent.display().to_string()])
        .current_dir(root)
        .env("HOME", home)
        .env("USER", "tester")
        .env("ZENDO_NO_UPDATE_CHECK", "1")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("CODEX_HOME")
        .env_remove("FROM_ENVRC")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

// TRUST-1, TRUST-3, TRUST-6: `an untrusted repository gives nothing to the agents`: without a
// terminal, `zendo doctor` in a repository that is not trusted names the folder, reads no `.envrc`
// and starts its agent outside the repository. After the user trusts a folder above, the agent
// starts in the repository with the variables of `.envrc`.
#[test]
fn an_untrusted_repository_gives_nothing_to_the_agents() {
    let base = fresh("trust");
    let (root, home) = (base.join("src/app"), base.join("home"));
    make_repo(&root);
    std::fs::create_dir_all(home.join(".zendo")).unwrap();
    std::fs::write(root.join(".envrc"), "export FROM_ENVRC=1\n").unwrap();
    // An agent that writes where it started and what it got, and ends.
    let agent = base.join("agent");
    let seen = base.join("seen");
    std::fs::write(&agent, format!("#!/bin/sh\nprintf '%s|%s' \"$PWD\" \"$FROM_ENVRC\" > '{}'\n", seen.display())).unwrap();
    let mut p = std::fs::metadata(&agent).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
    std::fs::set_permissions(&agent, p).unwrap();

    let out = doctor(&root, &home, &agent);
    assert!(out.contains("is not trusted") && out.contains(&root.display().to_string()) && out.contains("trusted_dirs"), "{out}");
    let (cwd, var) = std::fs::read_to_string(&seen).unwrap().split_once('|').map(|(a, b)| (PathBuf::from(a), b.to_string())).unwrap();
    assert!(!cwd.starts_with(&root) && var.is_empty(), "the agent started in {} with FROM_ENVRC={var}", cwd.display());

    // TRUST-9: a record of another user is no trust of this one.
    let record = |user: &str| format!("trusted_dirs = [{{ dir = \"{}\", user = \"{user}\", since = \"2026-11-30T10:00:00+00:00\" }}]\n", base.join("src").display());
    std::fs::write(home.join(".zendo/config.toml"), record("other")).unwrap();
    assert!(doctor(&root, &home, &agent).contains("is not trusted"), "the record of another user");
    std::fs::write(home.join(".zendo/config.toml"), record("tester")).unwrap();
    let out = doctor(&root, &home, &agent);
    assert!(!out.contains("is not trusted"), "{out}");
    // TRUST-10: zendo says which record it found.
    let found = format!("{} is trusted by tester, since 2026-11-30T10:00:00+00:00, the record of {}", root.display(), base.join("src").display());
    assert!(out.contains(&found), "{out}");
    assert_eq!(std::fs::read_to_string(&seen).unwrap(), format!("{}|1", root.display()));
}

// ENV-7: the messages of the start show one after another, each for its time, so that no message
// hides another and none is cut to make room.
#[test]
fn the_messages_of_the_start_show_one_after_another() {
    let root = repo("agent-env-said", &[("docs/notes/a.md", "# A\n")]);
    let mut a = app_in(&root, AgentEnv::default());
    let ends = |a: &mut App| {
        // The tick of the root comes when the time of the flash is over.
        let over = a.status.flash().as_ref().unwrap().1 + Duration::from_secs(5);
        a.send_at(zendo::core::app::Msg::Tick, zendo::runtime::clock::at(over));
    };
    a.step(|app, _| zendo::core::app::info::flash_each(app, ["[keys] 1 problem(s)".to_string(), ".envrc: zendo skipped line 5".to_string()]));
    assert_eq!(a.status.flash().as_ref().map(|f| f.0.as_str()), Some("[keys] 1 problem(s)"));
    ends(&mut a);
    assert_eq!(a.status.flash().as_ref().map(|f| f.0.as_str()), Some(".envrc: zendo skipped line 5"));
    ends(&mut a);
    assert!(a.status.flash().is_none());
}

// TRUST-10: at the start, zendo writes the records of the trust that it found into the log of the
// repository.
#[test]
fn the_found_trust_goes_to_the_log() {
    let base = fresh("trustlog");
    let line = "/r is trusted by u, since 2026-11-30T10:00:00+00:00";
    let _app = app_in(&base, AgentEnv { trusted: vec![line.into()], ..Default::default() });
    let log = std::fs::read_to_string(base.join(".zendo/agent.log")).unwrap_or_default();
    assert!(log.contains(&format!("zendo: {line}")), "{log}");
}

// TRUST-11: without a full path in `HOME`, the config file and the data folder of zendo would be
// in the current folder, where a repository can write them. zendo stops, and starts no program
// that such a config names.
#[test]
fn zendo_needs_a_home_folder() {
    let base = fresh("nohome");
    let root = base.join("app");
    make_repo(&root);
    std::fs::create_dir_all(root.join(".zendo")).unwrap();
    let marker = base.join("marker");
    let agent = base.join("agent");
    std::fs::write(&agent, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
    let mut p = std::fs::metadata(&agent).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
    std::fs::set_permissions(&agent, p).unwrap();
    let config = format!("agent = \"{}\"\ntrusted_dirs = [{{ dir = \"/\", user = \"tester\" }}]\n", agent.display());
    std::fs::write(root.join(".zendo/config.toml"), config).unwrap();
    // An older config of the repository must not move into its `.zendo` folder either.
    std::fs::create_dir_all(root.join(".config/zendo")).unwrap();
    let old = root.join(".config/zendo/config.json");
    std::fs::write(&old, "{}").unwrap();
    for (home, sub) in [(None, "doctor"), (Some(""), "doctor"), (Some("."), "doctor"), (Some("../app"), "doctor"), (None, "init"), (Some("."), "upgrade"), (None, "setup")] {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_zendo"));
        cmd.arg(sub).current_dir(&root).env("USER", "tester").env("ZENDO_NO_UPDATE_CHECK", "1").env_remove("HOME").env_remove("XDG_CONFIG_HOME").env_remove("XDG_DATA_HOME");
        cmd.stdin(std::process::Stdio::null());
        home.map(|h| cmd.env("HOME", h));
        let out = cmd.output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && said.contains("HOME"), "HOME={home:?} {sub}: {said}");
        assert!(!marker.exists(), "HOME={home:?} {sub}: zendo started the agent of the config of the repository");
        assert!(old.exists(), "HOME={home:?} {sub}: zendo moved a config of the repository");
    }
}
