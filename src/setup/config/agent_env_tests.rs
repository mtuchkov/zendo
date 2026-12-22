use super::{
    AgentEnv, Path, PathBuf, UserConfig, build, checkout_within, init_env, main_checkout,
    profile_of, select_profile,
};
use crate::repo;
use crate::repo::tests;
use crate::runtime::test_folder;
use std::{env, fs, process};

/// A clean folder of the test `name`: what an interrupted run left goes first.
fn fresh(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-agent-env-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(&dir).unwrap()
}

fn config(text: &str) -> UserConfig {
    let (cfg, problems) = super::super::read::read_text(text);
    assert!(problems.is_empty(), "{problems:?}");
    cfg
}

/// The environment of zendo in a test: `HOME=/h`, and `node` as its `NODE_OPTIONS`.
fn env_with(node: Option<&'static str>) -> impl Fn(&str) -> Option<String> {
    move |k: &str| match k {
        "HOME" => Some("/h".to_string()),
        "NODE_OPTIONS" => node.map(str::to_string),
        _ => None,
    }
}

fn git(dir: &Path, args: &[&str]) {
    let ok = process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

// ENV-4, ENV-7, ENV-8: `envrc is read not run`: zendo takes only the variable lines, puts the
// values of `$NAME` itself, runs nothing, and names once the line where it stopped (ENV-9).
#[test]
fn envrc_is_read_not_run() {
    let dir = fresh("read");
    let text = "export A=1\nB='two words'\n# a comment\nC=\"$HOME/c\"\n\nexport D='$HOME ~'\ntouch marker\nexport E=5\n";
    fs::write(dir.join(".envrc"), text).unwrap();
    let env = build(
        &UserConfig::default(),
        &dir,
        Some(&dir),
        None,
        Path::new("/h"),
        &env_with(None),
    )
    .unwrap();
    let get = |k: &str| env.vars.get(k).map(String::as_str);
    assert_eq!(
        (get("A"), get("B"), get("C"), get("D")),
        (Some("1"), Some("two words"), Some("/h/c"), Some("$HOME ~"))
    );
    assert_eq!(env.vars.len(), 4, "{:?}", env.vars);
    assert!(!dir.join("marker").exists(), "zendo ran no line of .envrc");
    assert_eq!(env.problems.len(), 1, "one message: {:?}", env.problems);
    assert!(
        env.problems[0].contains(".envrc") && env.problems[0].contains("stopped at line 7"),
        "{:?}",
        env.problems
    );
}

// ENV-2: the profile is over `.envrc`, and the variables of `.envrc` that the profile does not set
// stay.
#[test]
fn profile_is_over_envrc() {
    let dir = fresh("order");
    fs::write(dir.join(".envrc"), "CLAUDE_CONFIG_DIR=A\nFROM_ENVRC=1\n").unwrap();
    let cfg = config("[profiles.work]\nCLAUDE_CONFIG_DIR = \"~/.claude-work\"\n");
    let env = build(
        &cfg,
        &dir,
        Some(&dir),
        Some("work"),
        Path::new("/h"),
        &env_with(None),
    )
    .unwrap();
    assert_eq!(
        env.vars.get("CLAUDE_CONFIG_DIR").map(String::as_str),
        Some("/h/.claude-work"),
        "`~/` of a profile is the home folder"
    );
    assert_eq!(env.vars.get("FROM_ENVRC").map(String::as_str), Some("1"));
    assert_eq!(env.profile.as_deref(), Some("work"));
    let env = build(
        &cfg,
        &dir,
        Some(&dir),
        None,
        Path::new("/h"),
        &env_with(None),
    )
    .unwrap();
    assert_eq!(
        (
            env.vars.get("CLAUDE_CONFIG_DIR").map(String::as_str),
            env.profile
        ),
        (Some("A"), None)
    );
}

// ENV-3: in a worktree outside the repository, the gitignored `.envrc` of the main checkout counts,
// and a `.envrc` of the worktree does not.
#[test]
fn envrc_of_the_main_checkout_reaches_a_worktree() {
    let base = fresh("worktree");
    let main = base.join("main");
    fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    fs::write(main.join(".gitignore"), ".envrc\n").unwrap();
    git(&main, &["add", ".gitignore"]);
    git(&main, &["commit", "-q", "-m", "init"]);
    git(&main, &["worktree", "add", "-q", "-b", "wt", "../wt"]);
    fs::write(main.join(".envrc"), "export FROM_MAIN=1\n").unwrap();
    fs::write(base.join("wt/.envrc"), "export FROM_WORKTREE=1\n").unwrap();
    let main = main_checkout(&base.join("wt")).unwrap();
    let env = build(
        &UserConfig::default(),
        &main,
        Some(&main),
        None,
        Path::new("/h"),
        &env_with(None),
    )
    .unwrap();
    assert_eq!(
        env.vars.get("FROM_MAIN").map(String::as_str),
        Some("1"),
        "{:?}",
        env.vars
    );
    assert!(!env.vars.contains_key("FROM_WORKTREE"), "{:?}", env.vars);
}

// PROFILE-1, PROFILE-2: `profile dirs select nearest`: the nearest mapped folder of the main
// checkout gives the profile, no folder gives none, and `--profile` goes over the map.
#[test]
fn profile_dirs_select_nearest() {
    let tmp = fresh("dirs");
    let t = tmp.display();
    let cfg = config(&format!(
        "[profiles.home]\nA = \"1\"\n\n[profiles.work]\nA = \"2\"\n\n[profile_dirs]\n\"{t}/src\" = \"home\"\n\"~/work\" = \"work\"\n"
    ));
    let pick = |main: &str, flag| {
        select_profile(&cfg, flag, &tmp.join(main), &tmp.join("src"), Path::new(""))
    };
    assert_eq!(
        pick("src/work/app", None),
        Ok(Some("work".into())),
        "`~/work` is nearer than `src`"
    );
    assert_eq!(pick("src/other", None), Ok(Some("home".into())));
    assert_eq!(pick("other", None), Ok(None));
    assert_eq!(pick("src/work/app", Some("home")), Ok(Some("home".into())));
    assert_eq!(
        pick("src/workshop", None),
        Ok(Some("home".into())),
        "a folder counts by its whole name"
    );
}

// PROFILE-3: `unknown profile stops start`: a profile that the config does not have, from the flag
// or from the map, is an error that names it and the config file.
#[test]
fn unknown_profile_stops_start() {
    let cfg = config("[profile_dirs]\n\"/r\" = \"gone\"\n");
    let config = Path::new("/h/.zendo/config.toml");
    let err =
        select_profile(&cfg, Some("home"), Path::new("/x"), Path::new("/h"), config).unwrap_err();
    assert!(
        err.contains("`home`")
            && err.contains("/h/.zendo/profiles/home.toml")
            && err.contains("beside /h/.zendo/config.toml"),
        "{err}"
    );
    let err = select_profile(&cfg, None, Path::new("/r/app"), Path::new("/h"), config).unwrap_err();
    assert!(
        err.contains("`gone`") && err.contains("[profile_dirs] of /h/.zendo/config.toml"),
        "{err}"
    );
}

// ENV-5: `system_ca` adds the option of the system CA to NODE_OPTIONS once, with and without a
// profile, and keeps the options that are there. The shell of a terminal does not get it.
#[test]
fn system_ca_goes_with_every_profile() {
    let dir = fresh("ca");
    let cfg =
        config("system_ca = true\n\n[profiles.work]\nNODE_OPTIONS = \"--max-old-space-size=99\"\n");
    let of = |cfg: &UserConfig, flag, node| {
        build(cfg, &dir, Some(&dir), flag, &dir, &env_with(node)).unwrap()
    };
    let node = |e: &AgentEnv| {
        (
            e.vars.get("NODE_OPTIONS").cloned(),
            e.shell_vars().get("NODE_OPTIONS").cloned(),
        )
    };
    assert_eq!(
        node(&of(&cfg, None, Some("--trace"))),
        (Some("--trace --use-system-ca".into()), None),
        "the shell keeps the value of zendo"
    );
    assert_eq!(
        node(&of(&cfg, Some("work"), Some("--trace"))),
        (
            Some("--max-old-space-size=99 --use-system-ca".into()),
            Some("--max-old-space-size=99".into())
        )
    );
    assert_eq!(
        node(&of(&cfg, None, Some("--use-system-ca"))),
        (None, None),
        "zendo has it already, and the agents get it from zendo"
    );
    assert_eq!(
        node(&of(&UserConfig::default(), None, Some("--trace"))),
        (None, None),
        "without system_ca zendo adds nothing"
    );
}

// ENV-3: zendo finds the main checkout from the files of git, without a program: the
// checkout itself, the main checkout of a worktree, and the folder itself for a submodule and for
// a worktree of a bare repository. Outside a repository there is none.
#[test]
fn the_main_checkout_needs_no_git() {
    let t = fresh("checkout");
    let dir = |p: &str| {
        fs::create_dir_all(t.join(p)).unwrap();
        t.join(p)
    };
    let file = |p: &str, text: String| fs::write(t.join(p), text).unwrap();
    dir("plain/.git/worktrees/wt");
    dir("plain/.git/modules/sub");
    dir("bare.git/worktrees/b");
    // What git needs to take each of them for a git directory (ZENDO-8).
    for git_dir in ["plain/.git", "plain/.git/modules/sub", "bare.git"] {
        dir(&format!("{git_dir}/objects"));
        dir(&format!("{git_dir}/refs"));
    }
    for head in [
        "plain/.git",
        "plain/.git/worktrees/wt",
        "plain/.git/modules/sub",
        "bare.git/worktrees/b",
    ] {
        file(&format!("{head}/HEAD"), "ref: refs/heads/main\n".into());
    }
    file("plain/.git/worktrees/wt/commondir", "../..\n".into());
    file("bare.git/worktrees/b/commondir", "../..\n".into());
    let (wt, sub, b, deep) = (
        dir("wt"),
        dir("plain/sub"),
        dir("b"),
        dir("plain/docs/notes"),
    );
    file(
        "wt/.git",
        format!("gitdir: {}\n", t.join("plain/.git/worktrees/wt").display()),
    );
    file("plain/sub/.git", "gitdir: ../.git/modules/sub\n".into());
    file(
        "b/.git",
        format!("gitdir: {}\n", t.join("bare.git/worktrees/b").display()),
    );
    let plain = Some(t.join("plain"));
    assert_eq!(main_checkout(&t.join("plain")), plain);
    assert_eq!(main_checkout(&deep), plain, "from a folder of the checkout");
    assert_eq!(main_checkout(&wt), plain, "the main checkout of a worktree");
    assert_eq!(
        main_checkout(&sub),
        Some(sub.clone()),
        "a submodule is a checkout of its own"
    );
    assert_eq!(
        main_checkout(&b),
        Some(b.clone()),
        "a bare repository has no main checkout"
    );
    let out = dir("out/deep");
    dir("out/.git");
    let limits = repo::Limits {
        ceilings: vec![t.clone()],
        across_filesystems: false,
    };
    assert_eq!(
        checkout_within(&out, &limits),
        None,
        "outside a repository; an empty `.git` above makes none (ZENDO-8)"
    );
}

// ENV-8: `$PWD` in `.envrc` is the folder of the file, as when a shell runs the file there, not
// the folder where zendo started.
#[test]
fn pwd_is_the_folder_of_envrc() {
    let dir = fresh("pwd");
    fs::write(dir.join(".envrc"), "export TOOLS=\"$PWD/tools\"\n").unwrap();
    let env = build(
        &UserConfig::default(),
        &dir,
        Some(&dir),
        None,
        Path::new("/h"),
        &env_with(None),
    )
    .unwrap();
    assert_eq!(
        env.vars.get("TOOLS").cloned(),
        Some(format!("{}/tools", dir.display()))
    );
}

// ENV-5: a `NODE_OPTIONS` of the environment that is no text has bytes that zendo cannot give on.
// zendo does not write a changed copy of it for the agents: it leaves the variable as it is, and
// says that the option of the system CA is not added.
#[test]
fn node_options_that_are_no_text_stay_as_they_are() {
    let dir = fresh("node-lost");
    let cfg = config("system_ca = true\n");
    let env = build(
        &cfg,
        &dir,
        Some(&dir),
        None,
        Path::new("/h"),
        &env_with(Some("\0")),
    )
    .unwrap();
    assert!(!env.vars.contains_key("NODE_OPTIONS"), "{:?}", env.vars);
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("NODE_OPTIONS") && p.contains("system CA")),
        "{:?}",
        env.problems
    );
    // The options of `.envrc` or of a profile are a text: zendo adds the option to them.
    fs::write(dir.join(".envrc"), "NODE_OPTIONS=--trace\n").unwrap();
    let env = build(
        &cfg,
        &dir,
        Some(&dir),
        None,
        Path::new("/h"),
        &env_with(Some("\0")),
    )
    .unwrap();
    assert_eq!(
        env.vars.get("NODE_OPTIONS").map(String::as_str),
        Some("--trace --use-system-ca")
    );
}

// ENV-5: a `NODE_OPTIONS` with the char that stands for a lost byte in other programs is a text
// as any other: zendo adds the option to it.
#[test]
fn node_options_with_a_replacement_char_are_a_text() {
    let dir = fresh("node-text");
    let env = build(
        &config("system_ca = true\n"),
        &dir,
        Some(&dir),
        None,
        Path::new("/h"),
        &env_with(Some("--title=a\u{fffd}b")),
    )
    .unwrap();
    assert_eq!(
        env.vars.get("NODE_OPTIONS").map(String::as_str),
        Some("--title=a\u{fffd}b --use-system-ca")
    );
    assert!(env.problems.is_empty(), "{:?}", env.problems);
}

// PROFILE-2, LSP-12: a run that reads no `.envrc`, as `zendo init`, has the profile of the folder
// of its main checkout, also in a worktree, and the one of `--profile` over it.
#[test]
fn a_run_without_an_agent_has_the_profile_of_the_main_checkout() {
    let t = fresh("profile-of");
    let dir = |p: &str| {
        fs::create_dir_all(t.join(p)).unwrap();
        t.join(p)
    };
    dir("plain/.git/objects");
    dir("plain/.git/refs");
    dir("plain/.git/worktrees/wt");
    fs::write(t.join("plain/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(
        t.join("plain/.git/worktrees/wt/HEAD"),
        "ref: refs/heads/wt\n",
    )
    .unwrap();
    fs::write(t.join("plain/.git/worktrees/wt/commondir"), "../..\n").unwrap();
    let wt = dir("wt");
    fs::write(
        wt.join(".git"),
        format!("gitdir: {}\n", t.join("plain/.git/worktrees/wt").display()),
    )
    .unwrap();
    let cfg = config(&format!(
        "[profiles.work]\nA = \"1\"\n[profiles.home]\nA = \"2\"\n[profile_dirs]\n\"{}\" = \"work\"\n",
        t.join("plain").display()
    ));
    assert_eq!(
        profile_of(&cfg, None, &wt, &t, Path::new("")),
        Ok(Some("work".into()))
    );
    assert_eq!(
        profile_of(&cfg, Some("home"), &wt, &t, Path::new("")),
        Ok(Some("home".into()))
    );
    assert_eq!(profile_of(&cfg, None, &t, &t, Path::new("")), Ok(None));
}

// LSP-19, TRUST-3: `zendo init` asks no question about the trust, but knows whether the user
// trusts the location: a record of the user for the folder, or none.
#[test]
fn init_knows_the_trust_of_the_location() {
    let t = fresh("init-trust");
    let repo = t.join("repo");
    tests::make_repo(&repo);
    let trusted = config(&format!(
        "trusted_dirs = [{{ dir = \"{}\", user = \"u\" }}]\n",
        t.display()
    ));
    let env = init_env(&trusted, None, &repo, &t, Path::new(""), Some("u"));
    assert_eq!(env.untrusted, None);
    let env = init_env(&trusted, None, &repo, &t, Path::new(""), Some("other"));
    assert!(
        env.untrusted
            .as_deref()
            .is_some_and(|s| s.contains("is not trusted")),
        "{env:?}"
    );
    let env = init_env(
        &UserConfig::default(),
        None,
        &repo,
        &t,
        Path::new(""),
        Some("u"),
    );
    assert!(env.untrusted.is_some());
}
