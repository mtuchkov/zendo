//! The layers of a run with the repository file and the overrides files (docs/zendo/repo-config.md,
//! docs/zendo/repo-consent.md).
use super::super::repo_file::hash;
use super::super::trust::{Command, Owner, run_env};
use super::super::{AgentEnv, UserConfig};
use super::{Layered, Origin, Path, PathBuf, Use, load_in};
use std::{env, fs};
use zendo_test_support::test_folder;

/// A clean folder of the test `name`, with the folder of zendo in the home folder `home`: what an
/// interrupted run left goes first. It is outside every repository.
fn fresh(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-layers-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("home/.zendo/profiles")).unwrap();
    fs::create_dir_all(dir.join("home/.zendo/overrides")).unwrap();
    fs::canonicalize(&dir).unwrap()
}

/// The file `rel` of the folder of zendo in `t`.
fn own(t: &Path, rel: &str) -> PathBuf {
    t.join("home/.zendo").join(rel)
}

/// A repository at `<t>/main`, and a worktree of it at `<t>/wt`, outside the main checkout: the
/// files of git, without the program.
fn repository(t: &Path) -> (PathBuf, PathBuf) {
    let (main, wt) = (t.join("main"), t.join("wt"));
    test_folder::make_repo(&main);
    fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
    fs::create_dir_all(&wt).unwrap();
    fs::write(main.join(".git/worktrees/wt/HEAD"), "ref: refs/heads/wt\n").unwrap();
    fs::write(main.join(".git/worktrees/wt/commondir"), "../..\n").unwrap();
    fs::write(
        wt.join(".git"),
        format!("gitdir: {}\n", main.join(".git/worktrees/wt").display()),
    )
    .unwrap();
    (main, wt)
}

/// The config of the user `u`: `text`, the trust of `t`, and the consent of `answer` to the
/// repository file of `main` as it is now.
fn config(t: &Path, main: &Path, answer: &str, text: &str) -> String {
    let bytes = fs::read(main.join("zendo.toml")).unwrap_or_default();
    format!(
        "{text}\ntrusted_dirs = [{{ dir = \"{}\", user = \"u\" }}]\nrepo_consents = [{{ dir = \"{}\", hash = \"{}\", user = \"u\", answer = \"{answer}\" }}]\n",
        t.display(),
        main.display(),
        hash(&bytes)
    )
}

/// The start of zendo in `dir` with the profile `profile`, without a terminal.
fn start(t: &Path, dir: &Path, profile: Option<&str>) -> AgentEnv {
    let (path, locks, home) = (own(t, "config.toml"), t.join("locks"), t.join("home"));
    let who = Owner {
        config: &path,
        locks: &locks,
        home: Some(&home),
        user: Some("u"),
    };
    let cfg = UserConfig::read_in(&locks, &path).0;
    run_env(
        &cfg,
        who,
        dir,
        profile,
        Command {
            checks: true,
            saves: false,
        },
        None,
    )
    .unwrap()
}

/// The settings of the run `env`.
fn settings(t: &Path, env: &AgentEnv) -> Layered {
    load_in(&t.join("locks"), &own(t, "config.toml"), &env.sources())
}

fn width(t: &Path, dir: &Path, profile: Option<&str>) -> Option<u16> {
    settings(t, &start(t, dir, profile)).cfg.width
}

/// The errors that the run names for the file `origin`.
fn named(l: &Layered, origin: Origin) -> Vec<String> {
    l.problems
        .iter()
        .filter(|(o, _)| *o == origin)
        .map(|(_, p)| p.error.clone())
        .collect()
}

// REPO-1: `the layers apply in order`: the config, the profile file, the repository file of the
// main checkout, `config.overrides.toml`, then the overrides of the profile; a worktree uses the
// file of its main checkout, and a file that is not there is no error.
#[test]
fn the_layers_apply_in_order() {
    let t = fresh("order");
    let (main, wt) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "width = 80")).unwrap();
    fs::write(own(&t, "profiles/work.toml"), "width = 85\n").unwrap();
    fs::write(own(&t, "config.overrides.toml"), "width = 95\n").unwrap();
    fs::write(own(&t, "overrides/work.toml"), "width = 99\n").unwrap();
    assert_eq!(width(&t, &main, Some("work")), Some(99));
    assert_eq!(width(&t, &wt, Some("work")), Some(99));
    assert_eq!(
        width(&t, &main, None),
        Some(95),
        "the overrides of a profile apply only while it applies"
    );
    fs::remove_file(own(&t, "overrides/work.toml")).unwrap();
    assert_eq!(width(&t, &main, Some("work")), Some(95));
    fs::remove_file(own(&t, "config.overrides.toml")).unwrap();
    assert_eq!(width(&t, &wt, Some("work")), Some(90));
    let l = settings(&t, &start(&t, &wt, Some("work")));
    assert!(l.problems.is_empty(), "{:?}", l.problems);
    fs::remove_file(main.join("zendo.toml")).unwrap();
    assert_eq!(width(&t, &main, Some("work")), Some(85));
}

// REPO-1: outside a repository there is no repository file, and the overrides apply.
#[test]
fn the_overrides_apply_outside_a_repository() {
    let t = fresh("outside");
    let dir = t.join("plain");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("zendo.toml"), "width = 90\n").unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &dir, "y", "width = 80")).unwrap();
    assert_eq!(
        width(&t, &dir, None),
        Some(80),
        "a folder that is no repository has no repository file"
    );
    fs::write(own(&t, "config.overrides.toml"), "width = 95\n").unwrap();
    assert_eq!(width(&t, &dir, None), Some(95));
}

// REPO-2: `ignore_repo drops the settings of the team`: the lists of the files of the user add up.
#[test]
fn ignore_repo_drops_the_settings_of_the_team() {
    let t = fresh("ignore");
    let (main, _) = repository(&t);
    fs::write(
        main.join("zendo.toml"),
        "width = 90\n[find]\nsort = \"dir\"\n[env]\nA = \"1\"\n",
    )
    .unwrap();
    fs::write(
        own(&t, "config.toml"),
        config(&t, &main, "y", "ignore_repo = [\"find\"]"),
    )
    .unwrap();
    fs::write(own(&t, "profiles/work.toml"), "ignore_repo = [\"env\"]\n").unwrap();
    let env = start(&t, &main, Some("work"));
    let l = settings(&t, &env);
    assert_eq!(
        (l.cfg.width, l.cfg.find.and_then(|f| f.sort)),
        (Some(90), None),
        "the order is rank"
    );
    assert!(!env.vars.contains_key("A"), "{:?}", env.vars);
    // `true` in any file of the user wins, also in an overrides file; a key of a table goes alone.
    fs::write(own(&t, "config.overrides.toml"), "ignore_repo = true\n").unwrap();
    assert_eq!(width(&t, &main, Some("work")), None);
    fs::write(
        own(&t, "config.overrides.toml"),
        "ignore_repo = [\"find.sort\"]\n",
    )
    .unwrap();
    fs::write(own(&t, "profiles/work.toml"), "").unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    let env = start(&t, &main, Some("work"));
    assert_eq!(
        (
            settings(&t, &env).cfg.find.and_then(|f| f.sort),
            env.vars.get("A").map(String::as_str)
        ),
        (None, Some("1"))
    );
}

// REPO-7, ENV-2, PROFILE-5, PROFILE-12: `env comes from every layer`: the agents get `[env]` of the
// profile file, of the repository file and of the overrides files, a later layer over an earlier
// one, key by key; the shell of a terminal gets them too.
#[test]
fn env_comes_from_every_layer() {
    let t = fresh("env");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "[env]\nB = \"r\"\nC = \"r\"\n").unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    fs::write(
        own(&t, "profiles/work.toml"),
        "[env]\nA = \"p\"\nB = \"p\"\n",
    )
    .unwrap();
    fs::write(own(&t, "config.overrides.toml"), "[env]\nC = \"o\"\n").unwrap();
    let env = start(&t, &main, Some("work"));
    let got: Vec<String> = ["A", "B", "C"]
        .iter()
        .map(|k| format!("{k}={}", env.vars.get(*k).cloned().unwrap_or_default()))
        .collect();
    assert_eq!(got, ["A=p", "B=r", "C=o"]);
    assert_eq!(env.shell_vars().get("B").map(String::as_str), Some("r"));
    // Without a profile, the layers after it still give their variables.
    let env = start(&t, &main, None);
    assert_eq!(
        (env.vars.get("A"), env.vars.get("C").map(String::as_str)),
        (None, Some("o"))
    );
}

// REPO-8, PROFILE-13: the repository file cannot trust a folder, choose a profile, give a consent,
// drop itself or move the notes; an overrides file cannot trust a folder, choose a profile or give
// a consent; a setting that zendo does not know is named in both, and none of them is used.
#[test]
fn a_repository_file_cannot_trust_a_folder() {
    let t = fresh("cannot-trust");
    let (main, _) = repository(&t);
    let repo = "ignore_repo = true\nwidth = 90\nagnet = \"x\"\ntrusted_dirs = [{ dir = \"/\", user = \"u\" }]\nrepo_consents = []\n[profile_dirs]\n\"/\" = \"x\"\n[notes]\npath = \"/team\"\nmachine = \"m\"\n";
    fs::write(main.join("zendo.toml"), repo).unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    fs::write(own(&t, "config.overrides.toml"), "ignore_repo = []\nsound = false\nsonud = true\ntrusted_dirs = [\"/\"]\nrepo_consents = []\n[profile_dirs]\n\"/\" = \"y\"\n").unwrap();
    let l = settings(&t, &start(&t, &main, None));
    assert_eq!(
        (
            l.cfg.width,
            l.cfg.sound,
            l.cfg.notes_repo().is_none(),
            l.cfg.profile_dirs.is_empty()
        ),
        (Some(90), Some(false), true, true)
    );
    assert_eq!(
        (l.cfg.trusted_dirs.len(), l.cfg.repo_consents.len()),
        (1, 1),
        "the records of the config"
    );
    let repo = named(&l, Origin::Repo).join("\n");
    for k in [
        "ignore_repo",
        "agnet",
        "trusted_dirs",
        "repo_consents",
        "profile_dirs",
        "notes",
    ] {
        assert!(repo.contains(&format!("{k} is")), "{k}: {repo}");
    }
    let over = named(&l, Origin::Overrides).join("\n");
    for k in ["sonud", "trusted_dirs", "repo_consents", "profile_dirs"] {
        assert!(over.contains(&format!("{k} is")), "{k}: {over}");
    }
    assert!(
        !over.contains("ignore_repo"),
        "an overrides file may hold ignore_repo: {over}"
    );
}

// REPO-9, PROFILE-14, PROFILE-15: a setting of zendo itself with an error in the repository file or
// in an overrides file takes the files before it; a strict one is off, from that file.
#[test]
fn an_error_in_the_repository_file_falls_back_to_the_layers_before() {
    let t = fresh("fall-back");
    let (main, _) = repository(&t);
    fs::write(
        main.join("zendo.toml"),
        "width = \"wide\"\nagent = 5\n[keys]\nread = 3\n",
    )
    .unwrap();
    fs::write(
        own(&t, "config.toml"),
        config(&t, &main, "y", "width = 80\nagent = \"a\"\nsound = true"),
    )
    .unwrap();
    fs::write(own(&t, "profiles/work.toml"), "width = 85\n").unwrap();
    fs::write(
        own(&t, "config.overrides.toml"),
        "sound = 5\nsystem_ca = \"x\"\n",
    )
    .unwrap();
    let env = start(&t, &main, Some("work"));
    let l = settings(&t, &env);
    assert_eq!(
        (
            l.cfg.width,
            l.cfg.sound,
            l.cfg.agent.as_deref(),
            l.cfg.system_ca
        ),
        (Some(85), Some(true), None, None)
    );
    assert_eq!(
        l.off.get("agent").map(|o| (o.origin, o.problem.line)),
        Some((Origin::Repo, Some(2))),
        "{:?}",
        l.off
    );
    assert_eq!(
        l.off.get("system_ca").map(|o| o.origin),
        Some(Origin::Overrides)
    );
    assert!(
        named(&l, Origin::Repo).iter().any(|p| p.contains("width"))
            && named(&l, Origin::Overrides)
                .iter()
                .any(|p| p.contains("sound")),
        "{:?}",
        l.problems
    );
    let said = env.off.get("agent").cloned().unwrap_or_default();
    assert!(
        said.contains(&format!("{} line 2", main.join("zendo.toml").display()))
            && said.contains("no agent starts"),
        "{said}"
    );
    assert!(
        env.off
            .get("system_ca")
            .is_some_and(|s| s.contains("config.overrides.toml line 2")),
        "{:?}",
        env.off
    );
}

// REPO-10: an error in `ignore_repo` of any file of the user, the config too, takes nothing from
// the repository file, and is named once, with the problems of its file.
#[test]
fn a_bad_ignore_repo_takes_nothing() {
    let t = fresh("bad-ignore");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n[env]\nA = \"1\"\n").unwrap();
    let files = [
        (Origin::Config, "config.toml"),
        (Origin::Profile, "profiles/work.toml"),
        (Origin::Overrides, "config.overrides.toml"),
        (Origin::ProfileOverrides, "overrides/work.toml"),
    ];
    for bad in [
        "ignore_repo = 5",
        "ignore_repo = \"env\"",
        "ignore_repo = [\"env\", 3]",
        "ignore_repo = [\"env\"",
    ] {
        for (origin, file) in files {
            for (_, f) in files {
                let _ = fs::remove_file(own(&t, f));
            }
            fs::write(own(&t, "profiles/work.toml"), "").unwrap();
            let base = config(&t, &main, "y", "width = 80");
            fs::write(
                own(&t, "config.toml"),
                if origin == Origin::Config {
                    format!("{base}{bad}\n")
                } else {
                    base
                },
            )
            .unwrap();
            if origin != Origin::Config {
                fs::write(own(&t, file), format!("{bad}\n")).unwrap();
            }
            let env = start(&t, &main, Some("work"));
            let l = settings(&t, &env);
            assert_eq!(
                (l.cfg.width, env.vars.get("A")),
                (Some(80), None),
                "{bad} in {file}"
            );
            let said = named(&l, origin)
                .into_iter()
                .filter(|p| p.contains("ignore_repo"))
                .count();
            assert_eq!(said, 1, "{bad} in {file}: {:?}", l.problems);
        }
        // The check of the config names it with the other lines of the config.
        let config_problems = UserConfig::read_in(&t.join("locks"), &own(&t, "config.toml")).1;
        assert!(
            config_problems.is_empty(),
            "the last file of the loop is not the config"
        );
        fs::write(
            own(&t, "config.toml"),
            format!("{}{bad}\n", config(&t, &main, "y", "")),
        )
        .unwrap();
        let config_problems = UserConfig::read_in(&t.join("locks"), &own(&t, "config.toml")).1;
        assert!(
            config_problems
                .iter()
                .any(|p| p.error.contains("ignore_repo")),
            "{bad}: {config_problems:?}"
        );
    }
}

// REPO-6, FAIL-1: a repository file that is no file, or that is too large, is not read: zendo names
// it with its path, and goes on without it.
#[test]
fn a_repository_file_that_zendo_does_not_read_is_named() {
    let t = fresh("unread");
    let (main, _) = repository(&t);
    fs::write(
        main.join("zendo.toml"),
        format!(
            "width = 90\n#{}\n",
            "x".repeat(super::super::repo_file::LARGEST as usize)
        ),
    )
    .unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    for why in ["too large", "no file"] {
        let l = settings(&t, &start(&t, &main, None));
        let repo = l.file_of(Origin::Repo, &own(&t, "config.toml"));
        assert_eq!(
            (l.cfg.width, repo.clone()),
            (None, main.join("zendo.toml")),
            "{why}"
        );
        assert!(
            named(&l, Origin::Repo)
                .iter()
                .any(|p| p.contains(why) && p.contains(&repo.display().to_string())),
            "{why}: {:?}",
            l.problems
        );
        if why == "too large" {
            fs::remove_file(main.join("zendo.toml")).unwrap();
            fs::create_dir_all(main.join("zendo.toml")).unwrap();
        }
    }
}

// REPO-6, TRUST-9: a record `never` wins over a record `y` for the same content; a record of a
// folder that is no full path gives no consent and is named; a record in a profile file or an
// overrides file gives none (PROFILE-13, REPO-8).
#[test]
fn only_the_records_of_the_config_give_a_consent() {
    let t = fresh("records");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let good = config(&t, &main, "y", "");
    let never = format!(
        "repo_consents = [{{ dir = \"{}\", user = \"u\", answer = \"never\" }}, {{",
        main.display()
    );
    fs::write(
        own(&t, "config.toml"),
        good.replace("repo_consents = [{", &never),
    )
    .unwrap();
    assert_eq!(width(&t, &main, None), None, "never wins");
    fs::write(
        own(&t, "config.toml"),
        good.replace(&format!("dir = \"{}\"", main.display()), "dir = \"main\""),
    )
    .unwrap();
    let env = start(&t, &main, None);
    assert_eq!(
        settings(&t, &env).cfg.width,
        None,
        "a folder that is no full path"
    );
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("repo_consents") && p.contains("is no full path")),
        "{:?}",
        env.problems
    );
    let (trust, consent): (Vec<&str>, Vec<&str>) =
        good.lines().partition(|l| !l.starts_with("repo_consents"));
    fs::write(own(&t, "config.toml"), trust.join("\n")).unwrap();
    for (origin, file) in [
        (Origin::Profile, "profiles/work.toml"),
        (Origin::Overrides, "config.overrides.toml"),
        (Origin::ProfileOverrides, "overrides/work.toml"),
    ] {
        fs::write(own(&t, "profiles/work.toml"), "").unwrap();
        fs::write(own(&t, file), consent.join("\n")).unwrap();
        let l = settings(&t, &start(&t, &main, Some("work")));
        assert_eq!(l.cfg.width, None, "{file}");
        assert!(
            named(&l, origin)
                .iter()
                .any(|p| p.contains("repo_consents is")),
            "{file}: {:?}",
            l.problems
        );
        fs::remove_file(own(&t, file)).unwrap();
    }
}

// REPO-1, REPO-2: `ignore_repo` of the overrides of a profile counts only while the profile applies.
#[test]
fn the_ignore_repo_of_a_profile_counts_only_with_it() {
    let t = fresh("ignore-profile");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    fs::write(own(&t, "profiles/work.toml"), "").unwrap();
    fs::write(own(&t, "overrides/work.toml"), "ignore_repo = true\n").unwrap();
    assert_eq!(
        (width(&t, &main, Some("work")), width(&t, &main, None)),
        (None, Some(90))
    );
}

// PROFILE-24, REPO-7: `[env]` of the config stays unused, also without a profile while an overrides
// file gives variables.
#[test]
fn the_env_of_the_config_stays_unused_under_the_overrides() {
    let t = fresh("config-env");
    let (main, _) = repository(&t);
    fs::write(
        own(&t, "config.toml"),
        format!("{}[env]\nX = \"c\"\n", config(&t, &main, "y", "")),
    )
    .unwrap();
    fs::write(own(&t, "config.overrides.toml"), "[env]\nY = \"o\"\n").unwrap();
    let env = start(&t, &main, None);
    assert_eq!(
        (env.vars.get("X"), env.vars.get("Y").map(String::as_str)),
        (None, Some("o"))
    );
    assert!(
        named(&settings(&t, &env), Origin::Config)
            .iter()
            .any(|p| p.contains("[env] is not used here"))
    );
}

// REPO-1: the notes repo of the run has no repository file, also when zendo starts in it.
#[test]
fn the_notes_repo_has_no_repository_file() {
    let t = fresh("notes-repo");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    for (notes, want) in [(t.join("elsewhere"), Some(90)), (main.clone(), None)] {
        fs::write(
            own(&t, "config.toml"),
            format!(
                "{}[notes]\npath = \"{}\"\nmachine = \"m\"\n",
                config(&t, &main, "y", ""),
                notes.display()
            ),
        )
        .unwrap();
        let env = start(&t, &main, None);
        assert_eq!(
            (settings(&t, &env).cfg.width, env.repo.is_some()),
            (want, want.is_some()),
            "{}",
            notes.display()
        );
    }
}

// REPO-6, TRUST-1, TRUST-9: the repository file is used only in a trusted location, with no record
// `never` of the user, and with a record of the user, or an answer `y` of this run, for the hash of
// its content.
#[test]
fn the_repository_file_needs_the_trust_and_the_consent() {
    let t = fresh("consent");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let mut env = start(&t, &main, None);
    assert_eq!(
        (env.untrusted.is_some(), settings(&t, &env).cfg.width),
        (true, None),
        "a folder that is not trusted"
    );
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    assert_eq!(width(&t, &main, None), Some(90));
    fs::write(
        own(&t, "config.toml"),
        config(&t, &main, "y", "").replace("user = \"u\", answer", "user = \"v\", answer"),
    )
    .unwrap();
    assert_eq!(width(&t, &main, None), None, "a record of another user");
    fs::write(own(&t, "config.toml"), config(&t, &main, "never", "")).unwrap();
    assert_eq!(width(&t, &main, None), None, "a record never");
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "")).unwrap();
    fs::write(main.join("zendo.toml"), "width = 95\n").unwrap();
    env = start(&t, &main, None);
    let l = settings(&t, &env);
    let Some(state) = l.repo.clone() else {
        panic!("the run knows the repository file")
    };
    assert_eq!(
        (l.cfg.width, state.1.clone()),
        (None, Use::Unknown(hash(b"width = 95\n"))),
        "a changed content"
    );
    // The answer `y` of this run counts for the hash that it saw.
    env.repo
        .as_mut()
        .unwrap()
        .allowed
        .push(hash(b"width = 95\n"));
    assert_eq!(settings(&t, &env).cfg.width, Some(95));
}

// REPO-6, TRUST-9: a record of `repo_consents` with an error gives no consent, and the run names it.
#[test]
fn a_consent_with_an_error_gives_none() {
    let t = fresh("odd-consent");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let good = config(&t, &main, "y", "");
    for (odd, why) in [
        ("user = \"u\", answer = \"y\"", "has no user"),
        ("answer = \"y\"", "has the answer `yes`"),
        (", hash = \"", "has no hash"),
    ] {
        let text = match why {
            "has no user" => good.replace(odd, "answer = \"y\""),
            "has the answer `yes`" => good.replace(odd, "answer = \"yes\""),
            _ => good.replace(&format!("{odd}{}\"", hash(b"width = 90\n")), ""),
        };
        fs::write(own(&t, "config.toml"), &text).unwrap();
        let env = start(&t, &main, None);
        assert_eq!(settings(&t, &env).cfg.width, None, "{why}: {text}");
        assert!(
            env.problems
                .iter()
                .any(|p| p.contains("repo_consents") && p.contains(why)),
            "{why}: {:?}",
            env.problems
        );
    }
    fs::write(
        own(&t, "config.toml"),
        good.replace("repo_consents = [{", "repo_consents = [5, {"),
    )
    .unwrap();
    let env = start(&t, &main, None);
    assert_eq!(
        settings(&t, &env).cfg.width,
        Some(90),
        "an entry that is no record costs only itself"
    );
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("repo_consents: `5` is no record")),
        "{:?}",
        env.problems
    );
}

// PANES-72, PANES-22, REPO-3: the width keys write the text column only into a file that a change
// of `width` goes to and that sets `width` already, the profile file or an overrides file; a width
// of the team in the repository file keeps the width for the repository, so that no overrides
// file, which applies in every repository, gets it.
#[test]
fn the_width_keys_write_only_a_file_of_the_user_that_sets_the_width() {
    let t = fresh("width-keys");
    let (main, _) = repository(&t);
    fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    fs::write(own(&t, "config.toml"), config(&t, &main, "y", "width = 80")).unwrap();
    let layered = |profile: Option<&str>| {
        let env = start(&t, &main, profile);
        let user = settings(&t, &env).cfg;
        let (locks, path) = (t.join("locks"), own(&t, "config.toml"));
        super::settings_of_run(&user, &locks, &path, &env.sources()).width_layered
    };
    assert!(!layered(None), "the width of the team");
    fs::write(own(&t, "profiles/work.toml"), "width = 85\n").unwrap();
    assert!(
        !layered(Some("work")),
        "the team sets it too: a change goes into an overrides file without a width"
    );
    fs::write(own(&t, "config.overrides.toml"), "width = 95\n").unwrap();
    assert!(layered(None), "the overrides file of the user sets it");
    fs::remove_file(own(&t, "config.overrides.toml")).unwrap();
    fs::remove_file(main.join("zendo.toml")).unwrap();
    assert!(layered(Some("work")), "the profile file");
    assert!(!layered(None), "only the config sets it");
    fs::write(own(&t, "overrides/work.toml"), "width = 99\n").unwrap();
    fs::write(own(&t, "profiles/work.toml"), "sound = false\n").unwrap();
    assert!(layered(Some("work")), "the overrides of the profile");
    assert!(
        !layered(None),
        "the overrides of a profile only while it applies"
    );
    let _ = fs::remove_dir_all(&t);
}
