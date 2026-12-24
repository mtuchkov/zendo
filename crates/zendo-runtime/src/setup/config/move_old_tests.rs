use super::{Moved, Path, move_profiles, profile_file};
use crate::atomic;
use crate::setup::config::layers::load;
use std::fs;
use std::path::PathBuf;
use zendo_test_support::test_folder;

/// A clean folder of the test `name` with a config file `config` and profile files `profiles`.
fn files(name: &str, config: &str, profiles: &[(&str, &str)]) -> PathBuf {
    // A folder of the project, not of the system (the test writes no file outside the project).
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/move-old-{name}-{}",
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

/// The folder of the lock files of the writes of the test, beside its config (WRITE-17).
fn locks(config: &Path) -> PathBuf {
    config.with_file_name("locks")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

// PROFILE-18: the tables `[profiles.<name>]` of an older config move into `[env]` of their profile
// files, with their comments; a variable that the file has already stays as the file has it; every
// other line of the config stays.
#[test]
fn an_older_profile_moves_into_its_file() {
    let config = files(
        "move",
        "# mine\nsound = false\n\n# the work account\n[profiles.work]\n# the folder\nA = \"1\"\nB = 2\n\n# home next\n[profiles.home]\nC = \"3\"\n",
        &[("home", "width = 90\n[env]\nC = \"mine\"\n")],
    );
    let m = move_profiles(&locks(&config), &config);
    assert_eq!(
        (m.moved, m.kept),
        (vec!["work".to_string(), "home".into()], vec![])
    );
    assert_eq!(
        read(&config),
        "# mine\nsound = false\n\n# the work account\n\n# home next\n"
    );
    assert_eq!(
        read(&profile_file(&config, "work")),
        "[env]\n# the folder\nA = \"1\"\nB = 2\n"
    );
    let l = load(&config, Some("work"));
    assert_eq!(
        l.env.map(|e| e.into_iter().collect::<Vec<_>>()),
        Some(vec![("A".into(), "1".into()), ("B".into(), "2".into())])
    );
    let l = load(&config, Some("home"));
    assert_eq!(
        (l.cfg.width, l.env.map(|e| e["C"].clone())),
        (Some(90), Some("mine".into()))
    );
    assert_eq!(
        move_profiles(&locks(&config), &config),
        Moved::default(),
        "nothing more to move"
    );
}

// PROFILE-18: a table with a variable that is no text, number, `true` or `false`, or with a table
// under it, stays in the config with each of its lines, and zendo names it.
#[test]
fn a_table_that_cannot_move_as_it_is_stays() {
    let text = "# mine\n[profiles.work]\nA = \"1\"\nT = { x = 1 } # my table\n[profiles.home]\nB = \"2\"\n[profiles.home.deep]\nC = \"3\"\n";
    let config = files("stay", text, &[]);
    let m = move_profiles(&locks(&config), &config);
    assert_eq!(m.moved, Vec::<String>::new());
    assert_eq!(
        m.kept.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["work", "home"]
    );
    assert!(m.kept[0].1.contains('T'), "{:?}", m.kept);
    assert_eq!(read(&config), text, "the config stays");
    assert!(!profile_file(&config, "work").exists());
}

// PROFILE-18: without a file to write, the table stays, and gives the variables as before.
#[test]
fn a_table_stays_when_its_file_cannot_be_written() {
    let config = files("nomove", "[profiles.work]\r\nA = \"1\"\r\n", &[]);
    fs::remove_dir_all(config.with_file_name("profiles")).unwrap();
    fs::write(config.with_file_name("profiles"), "").unwrap();
    let m = move_profiles(&locks(&config), &config);
    assert_eq!((m.moved.len(), m.kept.len()), (0, 1));
    assert_eq!(read(&config), "[profiles.work]\r\nA = \"1\"\r\n");
    assert_eq!(
        load(&config, Some("work")).env.map(|e| e["A"].clone()),
        Some("1".into())
    );
}

// PROFILE-18: a profile file that does not read takes no variable: the table stays.
#[test]
fn a_broken_profile_file_keeps_the_table() {
    let config = files(
        "broken",
        "[profiles.work]\nA = \"1\"\n",
        &[("work", "[env]\nB = \"2\n")],
    );
    let m = move_profiles(&locks(&config), &config);
    assert_eq!((m.moved.len(), m.kept.len()), (0, 1), "{m:?}");
    assert_eq!(read(&profile_file(&config, "work")), "[env]\nB = \"2\n");
}

// PROFILE-18: a comment on the line of the header stays in the config; a table that the config
// writes twice stays, with both, and zendo names it.
#[test]
fn a_comment_of_the_header_stays_and_a_table_written_twice_stays() {
    let config = files(
        "header",
        "# mine\n[profiles.work] # my work account\nA = \"1\" # see [x] # y\n",
        &[],
    );
    let m = move_profiles(&locks(&config), &config);
    assert_eq!(m.moved, ["work"]);
    assert_eq!(read(&config), "# mine\n# my work account\n");
    assert!(read(&profile_file(&config, "work")).contains("A = \"1\" # see [x] # y"));
    let text = "[profiles.work]\nA = \"1\"\n[profiles.work]\nA = \"2\"\n";
    let config = files("twice", text, &[]);
    let m = move_profiles(&locks(&config), &config);
    assert_eq!(
        (
            m.moved.len(),
            m.kept.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>()
        ),
        (0, vec!["work"])
    );
    assert!(m.kept[0].1.contains("more than one place"), "{:?}", m.kept);
    assert_eq!(read(&config), text);
}

// PROFILE-18: a profile that the config writes in more than one place, as a dotted key, stays.
#[test]
fn a_profile_written_in_two_places_stays() {
    for text in [
        "[profiles]\nwork.B = \"2\"\n[profiles.work]\nA = \"1\"\n",
        "profiles.work.B = \"2\"\n[profiles.work]\nA = \"1\"\n",
        "[profiles]\nwork.B = \"2\n[profiles.work]\nA = \"1\"\n",
        "[profiles.work]\nA = \"1\"\n[profiles]\nwork.B = \"2\n",
        "[profiles]\nwork.A = \"2\"\n[profiles.work]\nA = \"1\"\n",
        "[profiles]\n\"work\".A = \"1\"\n[profiles.work]\nA = \"1\"\n",
        "profiles = { work = { B = \"2\" } }\n[profiles.work]\nA = \"1\"\n",
        "[profiles]\n\"wor\\u006b\".B = \"2\"\n[profiles.work]\nA = \"1\"\n",
        // A torn line that costs all the older profiles: none moves.
        "[profiles]\nwork.B \"2\"\n[profiles.work]\nA = \"1\"\n",
        "profiles = { work = { B = \"2\" }\n[profiles.work]\nA = \"1\"\n",
    ] {
        let config = files("places", text, &[]);
        let m = move_profiles(&locks(&config), &config);
        assert_eq!((m.moved.len(), m.kept.len()), (0, 1), "{text}: {m:?}");
        assert_eq!(read(&config), text);
    }
}

// PROFILE-18: a table of another profile whose name starts with the name of the profile, as
// `[profiles."a.b"]` beside `[profiles.a]`, is no table under it: both move.
#[test]
fn a_quoted_name_with_a_dot_is_another_profile() {
    let config = files(
        "dotted",
        "[profiles.a]\nA = \"1\"\n[profiles.\"a.b\"]\nB = \"2\"\n",
        &[],
    );
    let m = move_profiles(&locks(&config), &config);
    assert_eq!(
        (m.moved, m.kept),
        (vec!["a".to_string(), "a.b".into()], vec![])
    );
}

// PROFILE-18: a profile that the config writes twice with an escaped or quoted name, with other
// values, stays with each of its lines: the run reads the same variables as before.
#[test]
fn a_profile_with_other_values_elsewhere_stays() {
    for text in [
        "[profiles.work]\nA = \"1\"\n[profiles.\"work\"]\nA = \"2\"\n",
        "[profiles.work]\nA = \"1\"\n[profiles]\n\"work\".A = \"2\"\n",
        "[profiles.work]\nA = \"1\"\n[profiles.\"wor\\u006b\"]\nB = \"2\"\n",
    ] {
        let config = files("values", text, &[]);
        let before = load(&config, Some("work")).env;
        let m = move_profiles(&locks(&config), &config);
        assert_eq!((m.moved.len(), m.kept.len()), (0, 1), "{text}: {m:?}");
        assert_eq!(
            (read(&config), load(&config, Some("work")).env),
            (text.to_string(), before)
        );
    }
}

// PROFILE-18: a profile whose name is no plain file name, as `../config`, stays: its file would
// be another file of the user.
#[test]
fn a_profile_with_a_path_for_a_name_stays() {
    let text = "sound = false\n[profiles.\"../config\"]\nA = \"1\"\n";
    let config = files("path-name", text, &[]);
    let m = move_profiles(&locks(&config), &config);
    assert_eq!((m.moved.len(), m.kept.len()), (0, 1), "{m:?}");
    assert_eq!(read(&config), text);
}

// PROFILE-18: a profile with a table under it stays, and zendo says why.
#[test]
fn a_profile_with_a_table_under_it_says_so() {
    let config = files(
        "deeper",
        "[profiles.a]\nA = \"1\"\n[profiles.a.deep]\nB = \"2\"\n",
        &[],
    );
    let m = move_profiles(&locks(&config), &config);
    assert_eq!(
        m.kept,
        [("a".to_string(), "it has a table under it".to_string())]
    );
}

// PROFILE-18: two profiles whose names differ only in case can be one file on a file system that
// ignores case, as on macOS: both stay. A table with a byte that is not UTF-8 stays, because the
// move would change the byte. A table with `nan` moves.
#[test]
fn a_table_that_cannot_move_as_it_is_on_every_system_stays() {
    let text = "[profiles.Work]\nA = \"1\"\n[profiles.work]\nA = \"2\"\n";
    let config = files("case", text, &[]);
    let m = move_profiles(&locks(&config), &config);
    assert_eq!((m.moved.len(), m.kept.len()), (0, 2), "{m:?}");
    assert_eq!(read(&config), text);
    let config = files("bytes", "", &[]);
    let bytes = b"[profiles.work]\nA = \"caf\xe9\"\n".to_vec();
    fs::write(&config, &bytes).unwrap();
    let m = move_profiles(&locks(&config), &config);
    assert_eq!((m.moved.len(), m.kept.len()), (0, 1), "{m:?}");
    assert_eq!(fs::read(&config).unwrap(), bytes);
    let config = files("nan", "[profiles.work]\nA = nan\n", &[]);
    assert_eq!(move_profiles(&locks(&config), &config).moved, ["work"]);
}

// PROFILE-18: names that a file system of macOS may take for one name stay: two names that are not
// ASCII, as `ΑΣ` and `ασ` or `é` in two Unicode forms, and a name beside a profile file of another
// case. A profile file that is not UTF-8 takes no variable: its bytes would change.
#[test]
fn names_that_may_be_one_file_stay() {
    for text in [
        "[profiles.\"ΑΣ\"]\nA = \"1\"\n[profiles.\"ασ\"]\nA = \"2\"\n",
        "[profiles.\"\u{e9}\"]\nB = \"1\"\n[profiles.\"e\u{301}\"]\nB = \"2\"\n",
        "[profiles.s]\nA = \"1\"\n[profiles.\"ſ\"]\nA = \"2\"\n",
    ] {
        let config = files("unicode", text, &[]);
        let m = move_profiles(&locks(&config), &config);
        assert_eq!((m.moved.len(), m.kept.len()), (0, 2), "{text}: {m:?}");
    }
    // A name alike to a profile of an inline table or a dotted key: the table stays too.
    for text in [
        "[profiles]\nWork = { A = \"2\" }\n[profiles.work]\nA = \"1\"\n",
        "profiles.Work.A = \"2\"\n[profiles.work]\nA = \"1\"\n",
        "profiles.Work.A = \n[profiles.work]\nA = \"1\"\n",
        "[profiles]\nWork = { A = }\n[profiles.work]\nA = \"1\"\n",
        "[profiles]\nWork.A = \n[profiles.work]\nA = \"1\"\n",
    ] {
        let config = files("alike-inline", text, &[]);
        let m = move_profiles(&locks(&config), &config);
        assert_eq!((m.moved.len(), m.kept.len()), (0, 1), "{text}: {m:?}");
        assert_eq!(read(&config), text);
    }
    let config = files(
        "stem",
        "[profiles.work]\nA = \"1\"\n",
        &[("Work", "width = 90\n")],
    );
    assert_eq!(move_profiles(&locks(&config), &config).kept.len(), 1);
    let config = files("suffix", "[profiles.work]\nA = \"1\"\n", &[]);
    fs::write(
        config.with_file_name("profiles").join("Work.TOML"),
        "width = 90\n",
    )
    .unwrap();
    assert_eq!(move_profiles(&locks(&config), &config).kept.len(), 1);
    let config = files("target-bytes", "[profiles.work]\nA = \"1\"\n", &[]);
    fs::write(profile_file(&config, "work"), b"# caf\xe9\nwidth = 90\n").unwrap();
    assert_eq!(move_profiles(&locks(&config), &config).kept.len(), 1);
    assert_eq!(
        fs::read(profile_file(&config, "work")).unwrap(),
        b"# caf\xe9\nwidth = 90\n"
    );
}

// ADR 0029, WRITE-5, WRITE-17, PROFILE-18, FAIL-6: the config without the moved table is written
// in place, so a second hard link sees it; while a second zendo holds the lock of the config, the
// table stays in the config, with the reason and its step, and neither file changes.
#[cfg(unix)]
#[test]
fn the_config_of_a_move_is_written_in_place_under_the_lock() {
    let config = files(
        "in-place",
        "sound = true\n[profiles.work]\nA = \"1\"\n",
        &[],
    );
    let link = config.with_file_name("second.toml");
    fs::hard_link(&config, &link).unwrap();
    let held = atomic::lock(&locks(&config), &config).unwrap();
    let m = move_profiles(&locks(&config), &config);
    assert!(
        m.moved.is_empty() && m.kept.len() == 1 && m.kept[0].1.contains("config.toml"),
        "{m:?}"
    );
    assert!(
        m.kept[0].1.contains("a second zendo holds its lock")
            && m.kept[0].1.contains("then try again"),
        "the reason and the step: {m:?}"
    );
    assert_eq!(
        read(&config),
        "sound = true\n[profiles.work]\nA = \"1\"\n",
        "the config stays"
    );
    assert!(
        !profile_file(&config, "work").exists(),
        "no profile file while the config waits"
    );
    drop(held);
    assert_eq!(move_profiles(&locks(&config), &config).moved, ["work"]);
    assert_eq!(
        read(&link),
        "sound = true\n",
        "the second link sees the config without the table"
    );
}

// PROFILE-18, WRITE-17, A3R-1, A3R-20: a move while a second zendo writes the config halfway: the
// move reads the whole text under the lock, and the setting of the second zendo stays. The first
// read of the move waits only briefly (A3R-20); the second zendo lets its lock go when the move met
// it, not after a time, so the load of the machine does not decide the result.
#[test]
fn a_move_keeps_a_change_of_a_config_written_halfway() {
    let config = files("halfway", "width = 80\n[profiles.work]\nA = \"1\"\n", &[]);
    let theirs = b"width = 80\nsound = false\n[profiles.work]\nA = \"1\"\n";
    let m = atomic::meet_halfway(
        &locks(&config),
        &config,
        Some(b"width = 80\n"),
        theirs,
        || move_profiles(&locks(&config), &config),
    );
    assert_eq!(m.moved, ["work"], "{m:?}");
    assert_eq!(read(&config), "width = 80\nsound = false\n");
    assert!(read(&profile_file(&config, "work")).contains("A = \"1\""));
}
