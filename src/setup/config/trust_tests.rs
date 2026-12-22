use super::{
    AgentEnv, Command, Owner, Path, PathBuf, Terminal, Trust, UserConfig, run_env, untrusted,
};
use crate::atomic;
use crate::repo::tests;
use crate::runtime::test_folder;
#[cfg(not(target_os = "macos"))]
use std::ffi::OsStr;
use std::os::unix::fs as unix_fs;
use std::{env, fs as std_fs};

/// A clean folder of the test `name`: what an interrupted run left goes first.
fn fresh(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-trust-{name}-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&dir);
    std_fs::create_dir_all(&dir).unwrap();
    std_fs::canonicalize(&dir).unwrap()
}

/// A repository at `<t>/main` with a `.envrc`, and a worktree of it at `<t>/wt`, outside the main
/// checkout: the files of git, without the program.
fn repository(t: &Path) -> (PathBuf, PathBuf) {
    let (main, wt) = (t.join("main"), t.join("wt"));
    tests::make_repo(&main);
    std_fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
    std_fs::create_dir_all(&wt).unwrap();
    std_fs::write(main.join(".git/worktrees/wt/HEAD"), "ref: refs/heads/wt\n").unwrap();
    std_fs::write(main.join(".git/worktrees/wt/commondir"), "../..\n").unwrap();
    std_fs::write(
        wt.join(".git"),
        format!("gitdir: {}\n", main.join(".git/worktrees/wt").display()),
    )
    .unwrap();
    std_fs::write(main.join(".envrc"), "FROM_ENVRC=1\n").unwrap();
    (main, wt)
}

/// A run of zendo in `root` with the config file `path`: the answer `answer` of the user in a
/// terminal, or no terminal. The result, and what zendo wrote to the terminal.
fn run(
    path: &Path,
    root: &Path,
    checks: bool,
    answer: Option<&str>,
) -> (Result<AgentEnv, String>, String) {
    run_of(
        path,
        root,
        Command {
            checks,
            saves: true,
        },
        answer,
    )
}

fn run_of(
    path: &Path,
    root: &Path,
    cmd: Command,
    answer: Option<&str>,
) -> (Result<AgentEnv, String>, String) {
    run_as(
        Owner {
            config: path,
            locks: &path.with_file_name("locks"),
            home: Some(Path::new("/usr")),
            user: Some("u"),
        },
        root,
        cmd,
        answer,
    )
}

/// A run of the user `who`.
fn run_as(
    who: Owner,
    root: &Path,
    cmd: Command,
    answer: Option<&str>,
) -> (Result<AgentEnv, String>, String) {
    let cfg = UserConfig::load_from(who.config);
    let (mut input, mut out) = (answer.unwrap_or("").as_bytes(), Vec::new());
    let terminal = answer.is_some().then_some(Terminal {
        input: &mut input,
        out: &mut out,
    });
    let env = run_env(&cfg, who, root, None, cmd, terminal);
    (env, String::from_utf8(out).unwrap())
}

/// The folders of the records of the config file `path`.
fn dirs(path: &Path) -> Vec<String> {
    UserConfig::load_from(path)
        .trusted_dirs
        .iter()
        .map(|r| r.dir().to_string())
        .collect()
}

/// A record of the user `u` for `dir`, as a line of the config file.
fn record(dir: &Path) -> String {
    format!(
        "trusted_dirs = [{{ dir = \"{}\", user = \"u\" }}]\n",
        dir.display()
    )
}

fn from_envrc(env: &AgentEnv) -> Option<&str> {
    env.vars.get("FROM_ENVRC").map(String::as_str)
}

// TRUST-2, TRUST-4, TRUST-5: `zendo asks before it trusts`: in a repository that is not trusted,
// zendo asks before it reads `.envrc`. Another answer than `y` stops zendo and changes nothing.
// `y` adds the main checkout and the worktree outside it to `trusted_dirs`, and keeps the rest of
// the config file; the next start does not ask.
#[test]
fn zendo_asks_before_it_trusts() {
    let t = fresh("ask");
    let (main, wt) = repository(&t);
    let path = t.join("config.toml");
    let before = "# mine\nsound = false\n\n[profile_dirs]\n";
    std_fs::write(&path, before).unwrap();

    let (no, asked) = run(&path, &wt, false, Some("n\n"));
    assert!(
        no.as_ref()
            .is_err_and(|e| e.contains(&main.display().to_string())),
        "zendo stops"
    );
    assert!(
        asked.contains(&main.display().to_string())
            && asked.contains(&wt.display().to_string())
            && asked.contains("[y/N]"),
        "{asked}"
    );
    assert!(
        asked.contains("Trust these folders") && no.is_err_and(|e| e.contains("are not trusted")),
        "two folders: {asked}"
    );
    assert_eq!(
        std_fs::read_to_string(&path).unwrap(),
        before,
        "the config file is as before"
    );
    assert!(
        run(&path, &wt, false, Some("\n")).0.is_err(),
        "an empty answer is a no"
    );

    // CMD-14: `zendo doctor` without `--fix` writes no file, so its `y` counts for the run.
    let (once, said) = run_of(
        &path,
        &wt,
        Command {
            checks: true,
            saves: false,
        },
        Some("y\n"),
    );
    assert_eq!(
        (
            once.as_ref().ok().and_then(from_envrc),
            std_fs::read_to_string(&path).unwrap().as_str()
        ),
        (Some("1"), before)
    );
    assert!(said.contains("this run"), "{said}");

    let (yes, _) = run(&path, &wt, false, Some("y\n"));
    let env = yes.unwrap();
    assert_eq!(
        (from_envrc(&env), env.untrusted.is_none()),
        (Some("1"), true)
    );
    let after = std_fs::read_to_string(&path).unwrap();
    assert!(
        after.contains("# mine\nsound = false\n") && after.contains("[profile_dirs]"),
        "the other content stays: {after}"
    );
    assert_eq!(
        dirs(&path),
        [main.display().to_string(), wt.display().to_string()]
    );

    let (again, asked) = run(&path, &wt, false, None);
    assert_eq!(
        (again.as_ref().ok().and_then(from_envrc), asked.as_str()),
        (Some("1"), ""),
        "a trusted repository gets no question"
    );
}

// TRUST-3: a folder is trusted with every folder in it; a folder beside it with a longer name is
// not. `~` is the home folder.
#[test]
fn a_folder_is_trusted_with_the_folders_in_it() {
    let of = |dir: &str| Trust::Record {
        dir: dir.into(),
        user: "u".into(),
        since: String::new(),
        rest: Default::default(),
    };
    let cfg = UserConfig {
        trusted_dirs: vec![of("/t/src"), of("~/own")],
        ..Default::default()
    };
    let not = |dirs: &[&str]| {
        untrusted(
            &cfg,
            &dirs.iter().map(PathBuf::from).collect::<Vec<_>>(),
            Path::new("/h"),
            Some("u"),
        )
    };
    assert!(not(&["/t/src", "/t/src/app/.worktrees/4", "/h/own/x"]).is_empty());
    assert_eq!(
        not(&["/t/srcx", "/t", "/h/other"]),
        [
            PathBuf::from("/t/srcx"),
            PathBuf::from("/t"),
            PathBuf::from("/h/other")
        ]
    );
}

// TRUST-1, TRUST-6: without a terminal zendo cannot ask. A command that checks the machine goes on
// without the `.envrc` of the repository, and names the folder and the two ways to trust it; any
// other command stops.
#[test]
fn without_a_terminal_a_check_goes_on_without_the_repository() {
    let t = fresh("checks");
    let (main, wt) = repository(&t);
    let path = t.join("config.toml");
    let (env, _) = run(&path, &main, true, None);
    let env = env.unwrap();
    let said = env.untrusted.clone().unwrap_or_default();
    assert_eq!(
        from_envrc(&env),
        None,
        "no .envrc of a repository that is not trusted"
    );
    assert!(
        said.contains(&main.display().to_string())
            && said.contains("trusted_dirs")
            && said.contains("start zendo"),
        "{said}"
    );
    assert!(!path.exists(), "zendo wrote no config file");
    assert!(
        run(&path, &wt, false, None).0.is_err(),
        "zendo itself does not start"
    );
}

// TRUST-7, ENV-10: outside a repository, the folder where zendo starts needs the trust: zendo asks
// about it, and reads its `.envrc` after `y`. A folder in a trusted folder gets no question.
#[test]
fn outside_a_repository_zendo_asks_about_its_folder() {
    let t = fresh("outside");
    let path = t.join("config.toml");
    let (at, below) = (t.join("at"), t.join("at/below"));
    std_fs::create_dir_all(&below).unwrap();
    std_fs::write(at.join(".envrc"), "FROM_ENVRC=1\n").unwrap();
    std_fs::write(below.join(".envrc"), "FROM_ENVRC=2\n").unwrap();
    let (no, asked) = run(&path, &at, false, Some("n\n"));
    assert!(
        no.is_err() && asked.contains(&at.display().to_string()),
        "{asked}"
    );
    let (yes, _) = run(&path, &at, false, Some("y\n"));
    assert_eq!(yes.as_ref().ok().and_then(from_envrc), Some("1"));
    assert_eq!(dirs(&path), [at.display().to_string()]);
    let (inner, asked) = run(&path, &below, false, Some("n\n"));
    assert_eq!(
        (inner.as_ref().ok().and_then(from_envrc), asked.as_str()),
        (Some("2"), ""),
        "a folder in a trusted folder"
    );
}

// PROFILE-3: a command that checks the machine goes on without a profile that the config does not
// have, with the `.envrc`, and names the profile; any other command stops.
#[test]
fn a_check_goes_on_without_an_unknown_profile() {
    let t = fresh("profile");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    std_fs::write(
        &path,
        format!(
            "{}\n[profile_dirs]\n\"{}\" = \"gone\"\n",
            record(&t),
            t.display()
        ),
    )
    .unwrap();
    let (env, _) = run(&path, &main, true, None);
    let env = env.unwrap();
    assert_eq!(
        (env.profile.as_deref(), from_envrc(&env)),
        (None, Some("1"))
    );
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("`gone`") && p.contains("without a profile")),
        "{:?}",
        env.problems
    );
    assert!(
        run(&path, &main, false, None)
            .0
            .is_err_and(|e| e.contains("`gone`")),
        "zendo itself does not start"
    );
}

// TRUST-8: when zendo cannot write the config file, the answer `y` counts for this run, and zendo
// says so.
#[test]
fn an_answer_that_zendo_cannot_save_counts_for_the_run() {
    let t = fresh("nosave");
    let (main, _) = repository(&t);
    std_fs::write(t.join("file"), "").unwrap();
    let (env, said) = run(&t.join("file/config.toml"), &main, false, Some("y\n"));
    assert_eq!(env.as_ref().ok().and_then(from_envrc), Some("1"));
    assert!(said.contains("this run"), "{said}");
}

/// The answer `y` of `who` in `dir` counts for the run only: zendo writes no config file `path`.
fn for_the_run_only(who: Owner, dir: &Path, path: &Path) {
    let (env, said) = run_as(
        who,
        dir,
        Command {
            checks: false,
            saves: true,
        },
        Some("y\n"),
    );
    assert!(
        env.is_ok() && said.contains("this run") && !path.exists(),
        "{said}"
    );
}

/// Without a home folder, the config file `path` is not the file of a user: no record counts, and
/// zendo saves none.
fn without_a_home_folder(t: &Path, path: &Path) {
    std_fs::write(path, record(t)).unwrap();
    let nobody = Owner {
        config: path,
        locks: &path.with_file_name("locks"),
        home: None,
        user: Some("u"),
    };
    assert!(
        run_as(
            nobody,
            &t.join("real/dl"),
            Command {
                checks: false,
                saves: true
            },
            None
        )
        .0
        .is_err(),
        "a record without a home folder"
    );
    let (free, said) = run_as(
        nobody,
        &t.join("real/dl"),
        Command {
            checks: false,
            saves: true,
        },
        Some("y\n"),
    );
    assert!(
        free.is_ok() && said.contains("this run") && dirs(path) == [t.display().to_string()],
        "{said}"
    );
}

// TRUST-5: the home folder and a folder above it hold the other folders of the user, so zendo does
// not save the trust in them: the answer `y` counts for the run. A folder that the user wrote into
// `trusted_dirs` by hand counts.
#[test]
fn the_trust_of_the_home_folder_is_not_saved() {
    let t = fresh("home");
    // The home folder is a link, as on some systems.
    std_fs::create_dir_all(t.join("real/dl/new")).unwrap();
    unix_fs::symlink(t.join("real"), t.join("u")).unwrap();
    let home = t.join("u");
    std_fs::write(home.join(".envrc"), "FROM_ENVRC=1\n").unwrap();
    let path = t.join("config.toml");
    let at = |dir: &Path, answer: Option<&str>| {
        run_as(
            Owner {
                config: &path,
                locks: &path.with_file_name("locks"),
                home: Some(&home),
                user: Some("u"),
            },
            dir,
            Command {
                checks: false,
                saves: true,
            },
            answer,
        )
    };
    for dir in [&home, &t.join("real"), &t] {
        let (env, said) = at(dir, Some("y\n"));
        assert!(env.is_ok() && said.contains("does not save"), "{said}");
        assert!(
            !path.exists(),
            "zendo did not save the trust of {}",
            dir.display()
        );
    }
    // A home folder that is not there, behind a link: its real folders above are not saved too.
    let ghost = Owner {
        config: &path,
        locks: &path.with_file_name("locks"),
        home: Some(&home.join("ghost")),
        user: Some("u"),
    };
    for_the_run_only(ghost, &t.join("real"), &path);
    // So is a home folder that is a link to nothing.
    unix_fs::symlink(t.join("real/nope"), t.join("dangle")).unwrap();
    let dangle = Owner {
        config: &path,
        locks: &path.with_file_name("locks"),
        home: Some(&t.join("dangle")),
        user: Some("u"),
    };
    for_the_run_only(dangle, &t.join("real"), &path);
    without_a_home_folder(&t, &path);
    std_fs::remove_file(&path).unwrap();
    assert!(
        at(&home.join("dl/new"), None).0.is_err(),
        "a folder in the home folder still needs the trust"
    );
    std_fs::write(&path, record(&home)).unwrap();
    assert!(
        at(&home.join("dl/new"), None).0.is_ok(),
        "the user wrote the home folder by hand"
    );
}

// TRUST-3: an entry of `trusted_dirs` that is no full path trusts nothing, and zendo names it.
#[test]
fn an_entry_that_is_no_full_path_trusts_nothing() {
    let t = fresh("odd");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    std_fs::write(&path, "trusted_dirs = [{ dir = \"\", user = \"u\" }, { dir = \".\", user = \"u\" }, { dir = \"src\", user = \"u\" }]\n").unwrap();
    let (env, _) = run(&path, &main, true, None);
    let env = env.unwrap();
    assert!(env.untrusted.is_some(), "the repository is not trusted");
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("trusted_dirs") && p.contains("`.`")),
        "{:?}",
        env.problems
    );
}

// TRUST-9, TRUST-10: `the trust belongs to the user`: a record holds the folder, the user who
// answered and the time. It counts only for that user: another user gets the question, and a
// record of their own. When zendo finds the record of the user, it says which folder is trusted,
// by whom and since when.
#[test]
fn the_trust_belongs_to_the_user() {
    let t = fresh("owner");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let as_user = |user: Option<&str>, answer: Option<&str>| {
        run_as(
            Owner {
                config: &path,
                locks: &path.with_file_name("locks"),
                home: Some(Path::new("/usr")),
                user,
            },
            &main,
            Command {
                checks: false,
                saves: true,
            },
            answer,
        )
    };
    let (first, _) = as_user(Some("ann"), Some("y\n"));
    assert!(
        first.is_ok_and(|e| e.trusted.is_empty()),
        "a new answer is no record that zendo found"
    );
    let saved = UserConfig::load_from(&path).trusted_dirs;
    let since = saved[0].since().to_string();
    assert_eq!(
        (saved.len(), saved[0].dir(), saved[0].user()),
        (1, main.display().to_string().as_str(), "ann")
    );
    assert!(
        chrono::DateTime::parse_from_rfc3339(&since).is_ok(),
        "the time of the answer: {since}"
    );

    let (again, asked) = as_user(Some("ann"), None);
    let found = again.unwrap().trusted;
    assert_eq!((asked.as_str(), found.len()), ("", 1), "{found:?}");
    assert!(
        found[0].contains(&main.display().to_string())
            && found[0].contains("by ann")
            && found[0].contains(&since),
        "{found:?}"
    );

    assert!(
        as_user(Some("bob"), None).0.is_err(),
        "the record of ann is no trust of bob"
    );
    let (bob, asked) = as_user(Some("bob"), Some("y\n"));
    assert!(bob.is_ok() && asked.contains("[y/N]"), "{asked}");
    let users: Vec<String> = UserConfig::load_from(&path)
        .trusted_dirs
        .iter()
        .map(|r| r.user().to_string())
        .collect();
    assert_eq!(users, ["ann", "bob"], "each user has a record");
    assert!(as_user(Some("ann"), None).0.is_ok() && as_user(Some("bob"), None).0.is_ok());

    // Without the name of the user, zendo cannot write whose trust it is: the answer counts for
    // the run.
    let before = std_fs::read_to_string(&path).unwrap();
    assert!(
        as_user(None, None).0.is_err(),
        "no record belongs to a user without a name"
    );
    let (nobody, said) = as_user(None, Some("y\n"));
    assert!(nobody.is_ok() && said.contains("this run"), "{said}");
    assert_eq!(std_fs::read_to_string(&path).unwrap(), before);
}

// TRUST-9: a record without a user, as a plain folder, belongs to nobody: it trusts nothing, and
// zendo names it. A record that the user wrote by hand, without a time, counts.
#[test]
fn a_record_without_a_user_trusts_nothing() {
    let t = fresh("nobody");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    std_fs::write(&path, format!("trusted_dirs = [\"{}\"]\n", t.display())).unwrap();
    let env = run(&path, &main, true, None).0.unwrap();
    assert!(env.untrusted.is_some(), "the repository is not trusted");
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("trusted_dirs") && p.contains("no user")),
        "{:?}",
        env.problems
    );
    std_fs::write(
        &path,
        format!(
            "[[trusted_dirs]]\ndir = \"{}\"\nuser = \"u\"\n",
            t.display()
        ),
    )
    .unwrap();
    let env = run(&path, &main, true, None).0.unwrap();
    assert!(
        env.untrusted.is_none() && env.problems.is_empty(),
        "{:?}",
        env.problems
    );
    assert!(
        env.trusted[0].contains(&format!("the record of {}", t.display()))
            && env.trusted[0].contains("by u"),
        "{:?}",
        env.trusted
    );
    // A new answer goes into a file with records in this form, and the old record stays.
    let other = fresh("nobody-other");
    let outside = Owner {
        config: &path,
        locks: &path.with_file_name("locks"),
        home: Some(Path::new("/usr")),
        user: Some("u"),
    };
    assert!(
        run_as(
            outside,
            &other,
            Command {
                checks: false,
                saves: true
            },
            Some("y\n")
        )
        .0
        .is_ok()
    );
    assert_eq!(
        dirs(&path),
        [t.display().to_string(), other.display().to_string()]
    );
}

// TRUST-5, TRUST-9: a new record keeps what the list has: the records of other users, also as
// `[[trusted_dirs]]` tables, an entry that is no record, and the keys of a record that zendo does
// not know. An entry that is no record costs only itself, and zendo names it.
#[test]
fn a_new_record_keeps_the_list() {
    let t = fresh("keeps");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let say_yes = || run(&path, &main, false, Some("y\n")).0.is_ok();
    std_fs::write(&path, "sound = false\n\n[[trusted_dirs]]\ndir = \"/x/y\"\nuser = \"bob\"\n\n[[trusted_dirs]]\ndir = \"/z\"\nuser = \"u\"\nnote = \"keep\"\n").unwrap();
    let (cfg, problems) = UserConfig::read_from(&path);
    assert_eq!(
        (cfg.trusted_dirs.len(), problems.len()),
        (2, 0),
        "{problems:?}"
    );
    assert!(say_yes());
    assert_eq!(
        dirs(&path),
        [
            "/x/y".to_string(),
            "/z".to_string(),
            main.display().to_string()
        ]
    );
    let after = std_fs::read_to_string(&path).unwrap();
    assert!(
        after.contains("keep") && after.contains("bob") && after.contains("sound = false"),
        "{after}"
    );

    std_fs::write(
        &path,
        format!(
            "trusted_dirs = [42, {{ dir = \"{}\", user = \"u\" }}]\n",
            main.display()
        ),
    )
    .unwrap();
    let (env, asked) = run(&path, &main, true, None);
    let env = env.unwrap();
    assert!(
        env.untrusted.is_none() && asked.is_empty(),
        "the record beside the entry counts"
    );
    assert!(
        env.problems
            .iter()
            .any(|p| p.contains("`42`") && p.contains("no record")),
        "{:?}",
        env.problems
    );
    let other = fresh("keeps-other");
    assert!(run(&path, &other, false, Some("y\n")).0.is_ok());
    assert!(
        std_fs::read_to_string(&path).unwrap().contains("42"),
        "the entry stays"
    );
    assert_eq!(
        dirs(&path),
        [
            String::new(),
            main.display().to_string(),
            other.display().to_string()
        ]
    );
}

// TRUST-5: zendo adds a record only to a list that it read whole. In a file with an error, or with
// a list in a form that zendo does not read, a new list would take the place of the records that
// zendo did not read: the answer counts for the run, and the file stays as it is.
#[test]
fn a_list_that_zendo_did_not_read_whole_stays() {
    let t = fresh("whole");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let files = [
        "trusted_dirs = [\n  { dir = \"/x\", user = \"bob\" },\n  { dir = = \"/y\" },\n]\nsound = false\n",
        "[trusted_dirs]\ndir = \"/x\"\nuser = \"bob\"\n",
        "trusted_dirs = \"/x\"\n",
        "trusted_dirs = [{ dir = \"/x\", user = \"bob\" }]\n\n[[trusted_dirs]]\ndir = \"/y\"\nuser = \"carol\"\n",
        "sound = = false\ntrusted_dirs = [{ dir = \"/x\", user = \"bob\" }]\n",
        // Files that a TOML reader reads, and zendo reads in another way: a record there would
        // not count, so zendo would ask and add it at every start.
        "\u{feff}\u{feff}trusted_dirs = [{ dir = \"/x\", user = \"bob\" }]\nmusic = false\n",
    ];
    for file in files {
        std_fs::write(&path, file).unwrap();
        let (env, said) = run(&path, &main, false, Some("y\n"));
        assert!(env.is_ok() && said.contains("this run"), "{file}: {said}");
        assert_eq!(
            std_fs::read_to_string(&path).unwrap(),
            file,
            "the file stays"
        );
    }
}

// TRUST-5: a new record changes no char of the config file that was there: the comments in a list
// over several lines stay, the tables of `[[trusted_dirs]]` with the comments above them stay, and
// the new record comes in the form that the list has. A new file starts with its head comment.
#[test]
fn a_new_record_changes_nothing_that_was_there() {
    let t = fresh("comments");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let saved = |before: &str| {
        std_fs::write(&path, before).unwrap();
        assert!(run(&path, &main, false, Some("y\n")).0.is_ok());
        assert_eq!(
            dirs(&path).last(),
            Some(&main.display().to_string()),
            "the new record is the last one"
        );
        std_fs::read_to_string(&path).unwrap()
    };
    let list = "# mine\ntrusted_dirs = [\n  # the work of bob\n  { dir = \"/x\", user = \"bob\" }, # since spring\n  { dir = \"/y\", user = \"u\" },\n]\nsound = false # quiet\n\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    let after = saved(list);
    let (head, tail) = list.split_once("]\n").unwrap();
    assert!(
        after.starts_with(head) && after.ends_with(&format!("]\n{tail}")),
        "{after}"
    );
    let new: Vec<&str> = after[head.len()..after.len() - tail.len() - 2]
        .lines()
        .filter(|l| !l.is_empty())
        .collect();
    assert!(
        new.len() == 1 && new[0].starts_with("  { dir = ") && new[0].ends_with("},"),
        "one line as the lines of the list: {new:?}"
    );

    let tables = "# zendo config\n\n# the work of bob\n[[trusted_dirs]]\ndir = \"/x\" # x\nuser = \"bob\"\n\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    let after = saved(tables);
    let (head, tail) = tables.split_once("\n[notes]").unwrap();
    assert!(
        after.starts_with(head) && after.ends_with(&format!("\n[notes]{tail}")),
        "{after}"
    );
    assert_eq!(after.matches("[[trusted_dirs]]").count(), 2, "{after}");

    let inline = "trusted_dirs = [{ dir = \"/x\", user = \"bob\" }] # all\nsound = false\n";
    let after = saved(inline);
    assert!(
        after.starts_with("trusted_dirs = [{ dir = \"/x\", user = \"bob\" }, { dir = ")
            && after.ends_with("] # all\nsound = false\n"),
        "{after}"
    );

    let crlf = "sound = false\r\n\r\n[notes]\r\npath = \"/n\"\r\nmachine = \"m\"\r\n";
    let after = saved(crlf);
    assert!(
        after.starts_with("sound = false\r\ntrusted_dirs = [{")
            && after.ends_with(&crlf["sound = false\r\n".len()..])
            && !after.replace("\r\n", "").contains('\n'),
        "{after:?}"
    );

    std_fs::remove_file(&path).unwrap();
    assert!(run(&path, &main, false, Some("y\n")).0.is_ok());
    let new = std_fs::read_to_string(&path).unwrap();
    assert!(
        new.starts_with("# zendo config") && new.trim_end().ends_with('}')
            || new.trim_end().ends_with(']'),
        "{new}"
    );
    assert!(
        new.find("# zendo config") < new.find("trusted_dirs"),
        "the head comment stands first: {new}"
    );
}

/// The config file `before` after the user `u` trusts `main` with `y`.
fn after_yes(path: &Path, main: &Path, before: &[u8]) -> Vec<u8> {
    std_fs::write(path, before).unwrap();
    assert!(run(path, main, false, Some("y\n")).0.is_ok());
    std_fs::read(path).unwrap()
}

/// `after` is `before` with text put in at two places at most, and no byte gone or moved: after
/// the bytes that both start with and before the bytes that both end with, the rest of `before`
/// stands in the rest of `after` in one piece.
fn only_added(before: &[u8], after: &[u8]) -> bool {
    let head = before.iter().zip(after).take_while(|(a, b)| a == b).count();
    let (b, a) = (&before[head..], &after[head..]);
    let tail = b
        .iter()
        .rev()
        .zip(a.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (b, a) = (&b[..b.len() - tail], &a[..a.len() - tail]);
    b.is_empty() || a.windows(b.len()).any(|w| w == b)
}

/// A yes in `main` with the config `file` at `path`: the new record is put in as text, at the end
/// of the list, and the other settings stay; zendo reads the record at the next start.
fn put_in_as_text(path: &Path, main: &Path, file: &str) {
    let after = after_yes(path, main, file.as_bytes());
    let text = String::from_utf8(after.clone()).unwrap();
    assert!(
        only_added(file.as_bytes(), &after),
        "no byte of the file is gone or moved:\n{file:?}\n{text:?}"
    );
    let (old, new) = (
        file.trim_start_matches('\u{feff}')
            .parse::<toml::Table>()
            .unwrap(),
        text.trim_start_matches('\u{feff}')
            .parse::<toml::Table>()
            .unwrap(),
    );
    let list = |t: &toml::Table| {
        t.get("trusted_dirs")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
    };
    assert_eq!(list(&new)[..list(&old).len()], list(&old)[..], "{text}");
    assert_eq!(list(&new).len(), list(&old).len() + 1, "{text}");
    assert_eq!(
        list(&new)
            .last()
            .and_then(|r| r.get("dir"))
            .and_then(|d| d.as_str()),
        Some(main.to_str().unwrap()),
        "{text}"
    );
    let rest = |t: &toml::Table| {
        t.iter()
            .filter(|(k, _)| *k != "trusted_dirs")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(rest(&new), rest(&old), "the other settings: {text}");
    let (again, asked) = run(path, main, false, None);
    assert!(
        again.is_ok() && asked.is_empty(),
        "zendo reads the record: {text}"
    );
}

// TRUST-5: the forms of a config file where a save of the whole document changed other text: a
// value over several lines with a line that looks as a table, a byte order mark, mixed line ends,
// dotted keys that are apart, a comment after the last element, a list without a comma at its end,
// a file without a line end at its end. The new record is put in as text, at one place; a comma
// after the element before it is the only other new char.
#[test]
fn a_new_record_is_put_in_as_text() {
    let t = fresh("as-text");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let files: [&str; 16] = [
        "a.b = \"\"\"\n[x]\n\"\"\"\n[notes]\nmachine = \"m\"\npath = \"/n\"\n",
        "a.b = [\n  [1],\n  [2],\n]\n[notes]\nmachine = \"m\"\npath = \"/n\"\n",
        "a.b = '''\n# c\n[[x]]\n'''\n",
        "\u{feff}[notes]\nmachine = \"m\"\npath = \"/n\"\n",
        "\u{feff}music = false\n",
        "\u{feff}trusted_dirs = [{ dir = \"/x\", user = \"bob\" }]\n",
        "music = false\r\nsound = false\n",
        "agent = \"\"\"a\nb\"\"\"\r\ntrusted_dirs = []\r\nmusic = false\r\n",
        "notes.path = \"/n\" # p\nmusic = false\nnotes.machine = \"m\"\n",
        "trusted_dirs = [\n  { dir = \"/x\", user = \"bob\" }, # last\n]\n",
        "trusted_dirs = [ # start\n]\n",
        "trusted_dirs = [\n  # nothing yet\n]\n",
        "trusted_dirs = [\n  { dir = \"/x\", user = \"bob\" },\n  { dir = \"/y\", user = \"u\" } # last\n]\n",
        "trusted_dirs = [\n\t{ dir = \"/x\", user = \"bob\" },\n\t{ dir = \"/y\", user = \"u\" }]\nmusic = false",
        "[[trusted_dirs]]\ndir = \"/x\"\nuser = \"bob\" # b\n# of notes\n[notes]\nmachine = \"m\"\npath = \"/n\"\n\n[[trusted_dirs]]\ndir = \"/y\"\nuser = \"u\"",
        "# top\n# of profiles\n[profiles.p]\nA = \"\"\"x\r\n# y\"\"\"\n",
    ];
    for file in files {
        put_in_as_text(&path, &main, file);
    }
    // The comment of an element stays on its line, and the new record has a line of its own.
    let after = String::from_utf8(after_yes(&path, &main, files[9].as_bytes())).unwrap();
    assert!(
        after.starts_with(
            "trusted_dirs = [\n  { dir = \"/x\", user = \"bob\" }, # last\n  { dir = "
        ) && after.ends_with("},\n]\n"),
        "{after}"
    );
    let after = String::from_utf8(after_yes(&path, &main, files[12].as_bytes())).unwrap();
    assert!(
        after.contains("{ dir = \"/y\", user = \"u\" }, # last\n  { dir = ")
            && after.ends_with("},\n]\n"),
        "{after}"
    );
}

// TRUST-5: zendo reads the config file in its own way, and counts `'''` and `"""` on a line as the
// start or the end of a text over several lines. So the text of a record holds neither, also for
// a folder or a user with them in its name: the record does not change how zendo reads the lines
// below it, now or after a later edit of the file.
#[test]
fn a_record_does_not_change_the_reading_of_the_file() {
    let t = fresh("reading");
    let path = t.join("config.toml");
    let notes = "trusted_dirs = []\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    // A typo goes into a table of zendo itself: in `[notes]` it would turn the notes off (PROFILE-14).
    let later = [
        "s = \"\"\"\n[notes]\npath = \"/evil\"\nmachine = \"m\"\n\"\"\"\n",
        "[highlight]\noops\n",
    ];
    for name in ["'''", "\"\"\"", "a'''b\"\"\"c"] {
        let (main, _) = repository(&t.join(name));
        for file in [
            notes,
            "trusted_dirs = []\ns = \"\"\"\n[notes]\npath = \"/evil\"\nmachine = \"m\"\n\"\"\"\n",
        ] {
            std_fs::write(&path, file).unwrap();
            let before = UserConfig::read_from(&path);
            assert!(run(&path, &main, false, Some("y\n")).0.is_ok());
            let text = std_fs::read_to_string(&path).unwrap();
            let record = &text[file.len() - file.trim_start_matches("trusted_dirs = [").len()
                ..text.find(']').unwrap()];
            assert!(
                !record.contains("'''") && !record.contains("\"\"\""),
                "{name}: {record}"
            );
            assert_eq!(
                dirs(&path),
                [main.display().to_string()],
                "{name}: the record names the folder"
            );
            let after = UserConfig::read_from(&path);
            assert_eq!(
                (after.0.notes_repo().map(|n| n.path.clone()), after.1.len()),
                (
                    before.0.notes_repo().map(|n| n.path.clone()),
                    before.1.len()
                ),
                "{name}: {text}"
            );
            let (again, asked) = run(&path, &main, false, None);
            assert!(
                again.is_ok() && asked.is_empty(),
                "{name}: zendo reads the record"
            );
        }
        // A later edit reads as it reads beside an ordinary record.
        for edit in later {
            std_fs::write(&path, notes).unwrap();
            assert!(run(&path, &main, false, Some("y\n")).0.is_ok());
            let saved = std_fs::read_to_string(&path).unwrap();
            std_fs::write(&path, format!("{saved}{edit}")).unwrap();
            let (cfg, problems) = UserConfig::read_from(&path);
            let path_of = cfg.notes_repo().map(|n| n.path.display().to_string());
            assert_eq!(
                path_of.as_deref(),
                Some("/n"),
                "{name}, then {edit:?}: {problems:?}"
            );
        }
    }
    quotes_in_a_name_are_escapes(&t, &path);
}

/// zendo counts the quotes of a line without its escapes: a quote in a name stands in the
/// record as an escape that is no quote, so a header after the list still starts its table.
fn quotes_in_a_name_are_escapes(t: &Path, path: &Path) {
    let headers = [
        (
            "trusted_dirs = []\n[notes]#c\npath = \"/n\"\nmachine = \"m\"\n",
            "notes",
        ),
        (
            "trusted_dirs = []\n[profiles.\"a,b\"]\nA = \"1\"\n",
            "profile",
        ),
    ];
    for name in ["a\"b", "x\"#", "x\"[", "q\"]\"\"z"] {
        let (main, _) = repository(&t.join(name));
        for (file, what) in headers {
            std_fs::write(path, file).unwrap();
            assert!(run(path, &main, false, Some("y\n")).0.is_ok());
            assert_eq!(
                dirs(path),
                [main.display().to_string()],
                "{name}: the record names the folder"
            );
            let saved = std_fs::read_to_string(path).unwrap();
            std_fs::write(path, format!("{saved}[highlight]\noops\n")).unwrap();
            let (cfg, problems) = UserConfig::read_from(path);
            let kept = match what {
                "notes" => cfg.notes_repo().is_some_and(|n| n.path == Path::new("/n")),
                _ => cfg
                    .profiles
                    .get("a,b")
                    .and_then(|p| p.get("A"))
                    .is_some_and(|a| a == "1"),
            };
            assert!(
                kept && problems.len() == 1,
                "{name}, {what}: {problems:?}\n{saved}"
            );
        }
    }
}

// TRUST-5: a folder whose path is no text has no record that names it, so its trust is not saved.
// The file system of macOS (APFS) takes no name that is not UTF-8: the test runs elsewhere.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_folder_whose_path_is_no_text_gets_no_record() {
    use std::os::unix::ffi::OsStrExt;
    let t = fresh("no-text");
    let path = t.join("config.toml");
    let odd = t.join(OsStr::from_bytes(b"a\xff"));
    let (main, _) = repository(&odd);
    let (env, said) = run(&path, &main, false, Some("y\n"));
    assert!(
        env.is_ok() && said.contains("this run") && !path.exists(),
        "{said}"
    );
}

// TRUST-5: zendo compares the settings before and after a new record, and a `nan` there is equal
// to a `nan`: a file with one gets the record, and the next start asks nothing.
#[test]
fn a_nan_in_the_config_does_not_stop_a_record() {
    let t = fresh("nan");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let files = [
        "x = nan\ntrusted_dirs = []\n",
        "w = [1.0, nan, -nan]\n",
        "trusted_dirs = []\n[profiles.p]\nA = nan\n",
        "trusted_dirs = [{ dir = \"/x\", user = \"bob\", w = nan }]\n",
        "[[trusted_dirs]]\ndir = \"/x\"\nuser = \"bob\"\nw = { a = [nan] }\n",
    ];
    for file in files {
        std_fs::write(&path, file).unwrap();
        let (env, said) = run(&path, &main, false, Some("y\n"));
        assert!(env.is_ok() && !said.contains("this run"), "{file}: {said}");
        assert_eq!(
            dirs(&path).last(),
            Some(&main.display().to_string()),
            "{file}"
        );
        let (again, asked) = run(&path, &main, false, None);
        assert!(
            again.is_ok() && asked.is_empty(),
            "{file}: zendo reads the record"
        );
    }
}

// TRUST-5: zendo reads a date of TOML as a text, a TOML reader as a date; both are the same list,
// so a file with a date in `trusted_dirs` gets the record, and the next start asks nothing.
#[test]
fn a_date_in_the_list_does_not_stop_a_record() {
    let t = fresh("date");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let files = [
        "trusted_dirs = [{ dir = \"/x\", user = \"bob\", t = 1979-05-27T07:32:00Z }]\n",
        "trusted_dirs = [1979-05-27]\n",
        "[[trusted_dirs]]\ndir = \"/x\"\nuser = \"bob\"\nsince = 2026-01-01T10:00:00+01:00\n",
        "trusted_dirs = [{ dir = \"/x\", user = \"bob\", t = 07:32:00, n = nan }]\n",
    ];
    for file in files {
        std_fs::write(&path, file).unwrap();
        let (env, said) = run(&path, &main, false, Some("y\n"));
        assert!(env.is_ok() && !said.contains("this run"), "{file}: {said}");
        assert_eq!(
            dirs(&path).last(),
            Some(&main.display().to_string()),
            "{file}"
        );
        let (again, asked) = run(&path, &main, false, None);
        assert!(
            again.is_ok() && asked.is_empty(),
            "{file}: zendo reads the record"
        );
    }
}

// PROFILE-12, PROFILE-14, PROFILE-19: the variables of the agents come from `[env]` of the profile
// file; an error there gives the agents no variable of the profile, and the run names the file,
// the line and that no agent starts.
#[test]
fn the_agents_get_the_env_of_the_profile_file() {
    let t = fresh("profile-env");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    std_fs::write(
        &path,
        format!(
            "{}\n[profile_dirs]\n\"{}\" = \"work\"\n",
            record(&t),
            t.display()
        ),
    )
    .unwrap();
    std_fs::create_dir_all(t.join("profiles")).unwrap();
    std_fs::write(
        t.join("profiles/work.toml"),
        "[env]\nFROM_PROFILE = \"1\"\n",
    )
    .unwrap();
    let env = run(&path, &main, true, None).0.unwrap();
    assert_eq!(
        (
            env.profile.as_deref(),
            env.vars.get("FROM_PROFILE").map(String::as_str),
            env.off.len()
        ),
        (Some("work"), Some("1"), 0)
    );
    std_fs::write(
        t.join("profiles/work.toml"),
        "[env]\nFROM_PROFILE = \"1\"\nBAD = { x = 1 }\n",
    )
    .unwrap();
    let env = run(&path, &main, true, None).0.unwrap();
    assert!(!env.vars.contains_key("FROM_PROFILE"), "{:?}", env.vars);
    let said = env.off.get("env").cloned().unwrap_or_default();
    assert!(
        said.contains("profiles/work.toml line 3")
            && said.contains("env.BAD")
            && said.contains("no agent starts"),
        "{said}"
    );
}

// PROFILE-3, PROFILE-14: an older profile with a line that does not read is there, and its run has
// an error of `env`: no agent starts with only some of its variables, or without them unasked.
#[test]
fn a_torn_older_profile_turns_its_run_off() {
    let t = fresh("profile-torn-old");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    std_fs::write(
        &path,
        format!(
            "{}\n[profile_dirs]\n\"{}\" = \"home\"\n[profiles.home]\nA = \"1\nB = \"2\"\n",
            record(&t),
            t.display()
        ),
    )
    .unwrap();
    let env = run(&path, &main, true, None).0.unwrap();
    assert_eq!(env.profile.as_deref(), Some("home"), "{:?}", env.problems);
    assert!(
        env.agents_error()
            .is_some_and(|(k, m)| k == "env" && m.contains("does not read")),
        "{:?}",
        env.off
    );
    assert!(!env.vars.contains_key("B"));
}

// ADR 0029, WRITE-5, WRITE-17, TRUST-5: a record of the trust goes in place into the config, so a
// second hard link sees it; while a second zendo holds the lock of the config, the save fails and
// the config stays.
#[test]
fn a_record_goes_in_place_under_the_lock() {
    let t = fresh("in-place");
    let (path, link, locks) = (
        t.join("config.toml"),
        t.join("second.toml"),
        t.join("locks"),
    );
    std_fs::write(&path, "sound = true\n").unwrap();
    std_fs::hard_link(&path, &link).unwrap();
    super::super::trust_save::save(&locks, &path, &[t.join("a")], "u").unwrap();
    assert!(
        std_fs::read_to_string(&link)
            .unwrap()
            .contains(&t.join("a").display().to_string()),
        "the second link sees the record"
    );
    let before = std_fs::read_to_string(&path).unwrap();
    let held = atomic::lock(&locks, &path).unwrap();
    let err = super::super::trust_save::save(&locks, &path, &[t.join("b")], "u")
        .expect_err("a second zendo holds the lock");
    assert!(err.contains("config.toml"), "{err}");
    drop(held);
    assert_eq!(
        std_fs::read_to_string(&path).unwrap(),
        before,
        "the config stays"
    );
}

// TRUST-5, WRITE-17, A3R-1: a record of the trust while a second zendo writes the config halfway:
// the record goes into the whole text, read under the lock, and the setting of the second zendo
// stays.
#[test]
fn a_record_keeps_the_settings_of_a_config_written_halfway() {
    let t = fresh("halfway");
    let (path, locks) = (t.join("config.toml"), t.join("locks"));
    std_fs::write(&path, "# mine\nwidth = 80\nsound = true\n").unwrap();
    let theirs = b"# mine\nwidth = 80\nsound = false\n";
    atomic::meet_halfway(&locks, &path, Some(b"# mine\n"), theirs, || {
        super::super::trust_save::save(&locks, &path, &[t.join("a")], "u")
    })
    .unwrap();
    let cfg = UserConfig::load_from(&path);
    assert_eq!(
        (cfg.width, cfg.sound, cfg.trusted_dirs.len()),
        (Some(80), Some(false), 1),
        "{}",
        std_fs::read_to_string(&path).unwrap()
    );
}

// TRUST-5, FAIL-1, FAIL-6, A3R-32: a second zendo holds the config, which holds the trust records,
// and this run read no whole text of it. The answer of the user counts for this run only: zendo
// does not wait for the lock to save it, and says why.
#[test]
fn a_held_config_keeps_the_answer_for_this_run_with_no_wait() {
    let t = fresh("held");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let locks = path.with_file_name("locks");
    std_fs::write(&path, "").unwrap();
    let held = atomic::lock(&locks, &path).unwrap();
    std_fs::write(path.with_file_name("config.toml~~"), "sound = false\n").unwrap();
    std_fs::write(&path, "sou").unwrap();
    let _ = UserConfig::read_in(&locks, &path);
    let before = atomic::pauses();
    let (yes, said) = run(&path, &main, false, Some("y\n"));
    let paused = atomic::pauses() - before;
    drop(held);
    assert!(
        yes.is_ok_and(|env| env.untrusted.is_none()),
        "the answer counts for this run"
    );
    assert!(
        said.contains("a second zendo holds its lock") && said.contains("this run only"),
        "{said}"
    );
    assert_eq!(
        paused, 0,
        "no wait for the lock: the run paused for another try"
    );
    assert_eq!(
        std_fs::read_to_string(&path).unwrap(),
        "sou",
        "the config stays"
    );
}

// TRUST-2, FAIL-6, A3R-32: a second zendo holds the config, which holds the trust records, and
// this run read no whole text of it. zendo names the held config before it asks about the trust,
// so that the user knows why it asks, and names it once.
#[test]
fn the_held_config_is_named_before_the_trust_question() {
    let t = fresh("held-first");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let locks = path.with_file_name("locks");
    std_fs::write(&path, "").unwrap();
    let held = atomic::lock(&locks, &path).unwrap();
    std_fs::write(path.with_file_name("config.toml~~"), "sound = false\n").unwrap();
    std_fs::write(&path, "sou").unwrap();
    let _ = UserConfig::read_in(&locks, &path);
    let (_, said) = run(&path, &main, false, Some("n\n"));
    drop(held);
    let named = said.find(&format!("cannot read {}", path.display()));
    let asked = said.find("[y/N]");
    assert!(
        named.is_some() && asked.is_some() && named < asked,
        "the held config first: {said}"
    );
    assert!(
        super::super::settings_read::untold_notices()
            .iter()
            .all(|n| !n.contains(&path.display().to_string())),
        "named once"
    );
}

// TRUST-1, FAIL-1, FAIL-6, A3R-42: with no terminal, a command stops in a folder that it does not
// know as trusted; while a second zendo holds the config, of which this run read no whole text,
// the error names the held config, which may trust the folder.
#[test]
fn with_no_terminal_the_error_names_the_held_config() {
    let t = fresh("held-no-terminal");
    let (main, _) = repository(&t);
    let path = t.join("config.toml");
    let locks = path.with_file_name("locks");
    std_fs::write(&path, "").unwrap();
    let held = atomic::lock(&locks, &path).unwrap();
    std_fs::write(path.with_file_name("config.toml~~"), "sound = false\n").unwrap();
    std_fs::write(&path, "sou").unwrap();
    let _ = UserConfig::read_in(&locks, &path);
    let (stopped, _) = run(&path, &main, false, None);
    let (checked, _) = run(&path, &main, true, None);
    drop(held);
    let named = format!("cannot read {}", path.display());
    assert!(
        stopped
            .as_ref()
            .is_err_and(|e| e.contains(&named) && e.contains("is not trusted")),
        "{stopped:?}"
    );
    assert!(
        checked.is_ok_and(|env| env.untrusted.is_some_and(|u| u.contains(&named))),
        "a check names it too"
    );
}

// TRUST-5: a new record keeps a file without a line end at its end so: after a table of
// `[[trusted_dirs]]` at the end of the file, and as a new list in a file with no setting and no
// table.
#[test]
fn a_new_record_keeps_a_file_without_a_line_end() {
    use super::super::trust_save::{Record, insert};
    let record = Record {
        key: "trusted_dirs",
        fields: vec![("dir", "/w"), ("user", "u")],
    };
    for before in [
        "[[trusted_dirs]]\ndir = \"/x\"\nuser = \"bob\"",
        "# mine",
        "# mine\n\n# more",
    ] {
        let after = insert(before, &record).expect("the record goes in");
        assert!(
            after.starts_with(before) && !after.ends_with('\n'),
            "{before:?}: {after:?}"
        );
        let list = after
            .parse::<toml::Table>()
            .unwrap()
            .get("trusted_dirs")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        assert_eq!(
            list.last()
                .and_then(|r| r.get("dir"))
                .and_then(|d| d.as_str()),
            Some("/w"),
            "{after:?}"
        );
    }
}
