use super::super::layers::Sources;
use super::{Entry, Path, PathBuf, UserConfig, with_choice, write_choice};
use std::fs;
use zendo_test_support::test_folder;

/// A clean folder of the test `name` with a config file `config` (none: no file) and the profile
/// files `profiles`.
fn files(name: &str, config: Option<&str>, profiles: &[(&str, &str)]) -> PathBuf {
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/lsp-write-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("zendo/profiles")).unwrap();
    if let Some(text) = config {
        fs::write(dir.join("zendo/config.toml"), text).unwrap();
    }
    for (p, text) in profiles {
        fs::write(dir.join(format!("zendo/profiles/{p}.toml")), text).unwrap();
    }
    dir
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

const HOME: &str = "/home/nobody-of-the-test";

// LSP-12, CMD-19: the choice goes into the list of the config; every other line stays, also the
// comments, and the path moves from one list to the other.
#[test]
fn the_choice_goes_into_the_config_and_keeps_every_other_line() {
    let text = "# mine\nwidth = 80 # w\n\n[lsp.rust]\n# the server\ncommand = [\"ra\"]\non = [\"/a\"] # first\n";
    let dir = files("config", Some(text), &[]);
    let (config, locks) = (dir.join("zendo/config.toml"), dir.join("locks"));
    let main = Path::new("/srv/x");
    assert_eq!(
        write_choice(
            &locks,
            &config,
            &Sources::default(),
            "rust",
            main,
            true,
            Path::new(HOME)
        ),
        Ok(config.clone())
    );
    assert_eq!(
        read(&config),
        text.replace("on = [\"/a\"]", "on = [\"/a\", \"/srv/x\"]")
    );
    write_choice(
        &locks,
        &config,
        &Sources::default(),
        "rust",
        main,
        false,
        Path::new(HOME),
    )
    .unwrap();
    assert_eq!(read(&config), format!("{text}off = [\"/srv/x\"]\n"));
}

// LSP-12: without a config file, a new one has the choice.
#[test]
fn without_a_config_a_new_one_has_the_choice() {
    let dir = files("new", None, &[]);
    let config = dir.join("zendo/config.toml");
    write_choice(
        &dir.join("locks"),
        &config,
        &Sources::default(),
        "rust",
        Path::new("/home/nobody-of-the-test/src/x"),
        true,
        Path::new(HOME),
    )
    .unwrap();
    let cfg = UserConfig::load_from(&config);
    assert_eq!(cfg.lsp["rust"].on, Some(vec!["~/src/x".to_string()]));
}

// LSP-12, PROFILE-23: the choice goes into the profile file of the run when that file sets the
// entry of the language, else into the config.
#[test]
fn the_choice_goes_into_the_profile_file_that_sets_the_entry() {
    let dir = files(
        "profile",
        Some("[lsp.rust]\non = [\"/a\"]\n"),
        &[
            ("work", "[lsp.rust]\n# mine\noff = [\"/srv/x\"]\n"),
            ("home", "width = 90\n"),
        ],
    );
    let (config, locks, main) = (
        dir.join("zendo/config.toml"),
        dir.join("locks"),
        Path::new("/srv/x"),
    );
    let work = dir.join("zendo/profiles/work.toml");
    assert_eq!(
        write_choice(
            &locks,
            &config,
            &Sources::of_profile(Some("work")),
            "rust",
            main,
            true,
            Path::new(HOME)
        ),
        Ok(work.clone())
    );
    // The lists of the run are the ones that change: `on` of the config is the list of this run.
    assert_eq!(
        read(&work),
        "[lsp.rust]\n# mine\noff = []\non = [\"/a\", \"/srv/x\"]\n"
    );
    let run = super::super::layers::load_in(
        &locks,
        &config,
        &super::super::layers::Sources::of_profile(Some("work")),
    )
    .cfg;
    assert_eq!(
        (run.lsp["rust"].on.clone(), run.lsp["rust"].off.clone()),
        (Some(vec!["/a".to_string(), "/srv/x".into()]), Some(vec![]))
    );
    assert_eq!(read(&config), "[lsp.rust]\non = [\"/a\"]\n");
    assert_eq!(
        write_choice(
            &locks,
            &config,
            &Sources::of_profile(Some("home")),
            "rust",
            main,
            false,
            Path::new(HOME)
        ),
        Ok(config.clone())
    );
    assert_eq!(
        read(&config),
        "[lsp.rust]\non = [\"/a\"]\noff = [\"/srv/x\"]\n"
    );
    assert_eq!(read(&dir.join("zendo/profiles/home.toml")), "width = 90\n");
}

// LSP-12: an entry of a profile file that sets only the choice of a language of the config keeps
// its other paths.
#[test]
fn an_entry_with_only_the_choice_keeps_its_paths() {
    let config_text =
        "[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n";
    let dir = files(
        "partial",
        Some(config_text),
        &[("work", "[lsp.go]\non = [\"/a\"]\n")],
    );
    let config = dir.join("zendo/config.toml");
    write_choice(
        &dir.join("locks"),
        &config,
        &Sources::of_profile(Some("work")),
        "go",
        Path::new("/b"),
        true,
        Path::new(HOME),
    )
    .unwrap();
    assert_eq!(
        read(&dir.join("zendo/profiles/work.toml")),
        "[lsp.go]\non = [\"/a\", \"/b\"]\n"
    );
}

// LSP-18, FAIL-2: a write that fails says so, and changes no file.
#[test]
fn a_failed_write_says_so_and_changes_nothing() {
    let dir = files("failed", None, &[]);
    fs::write(dir.join("zendo/file"), "x\n").unwrap();
    let config = dir.join("zendo/file/config.toml");
    let error = write_choice(
        &dir.join("locks"),
        &config,
        &Sources::default(),
        "rust",
        Path::new("/srv/x"),
        true,
        Path::new(HOME),
    )
    .unwrap_err();
    assert!(error.contains("config.toml"), "{error}");
    assert_eq!(read(&dir.join("zendo/file")), "x\n");
    // A list of the entry that does not read is no list to change.
    let dir = files("torn", Some("[lsp.rust]\non = \"/a\"\n"), &[]);
    let config = dir.join("zendo/config.toml");
    let error = write_choice(
        &dir.join("locks"),
        &config,
        &Sources::default(),
        "rust",
        Path::new("/srv/x"),
        true,
        Path::new(HOME),
    )
    .unwrap_err();
    assert!(error.contains("[lsp]"), "{error}");
    assert_eq!(read(&config), "[lsp.rust]\non = \"/a\"\n");
}

// LSP-12: the base of a list is the list of the file when the file sets it, read under the lock,
// so a path that a second writer added stays; else the list of the run.
#[test]
fn the_list_of_the_file_is_the_base_of_the_change() {
    let list = |l: &[&str]| Some(l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let (main, home) = (Path::new("/x"), Path::new(HOME));
    let run = Entry {
        on: list(&["/a"]),
        off: list(&["/b"]),
        ..Default::default()
    };
    let mine = Entry {
        on: list(&["/a", "/c"]),
        command: list(&["ra"]),
        ..Default::default()
    };
    let new = with_choice(&mine, &run, main, true, home);
    assert_eq!(
        new,
        Entry {
            on: list(&["/a", "/c", "/x"]),
            command: list(&["ra"]),
            ..Default::default()
        }
    );
    let new = with_choice(&Entry::default(), &run, main, true, home);
    assert_eq!(
        new,
        Entry {
            on: list(&["/a", "/x"]),
            ..Default::default()
        }
    );
    let run = Entry {
        off: list(&["/x", "/b"]),
        ..Default::default()
    };
    let new = with_choice(&Entry::default(), &run, main, true, home);
    assert_eq!(
        new,
        Entry {
            on: list(&["/x"]),
            off: list(&["/b"]),
            ..Default::default()
        }
    );
}

// LSP-18, LSP-23: options with no form in JSON, as a number that is not finite, turn `[lsp]` off:
// the write of a choice says why and changes no file; it does not write nothing and say that all
// went well.
#[test]
fn options_with_no_json_form_stop_the_write_and_say_why() {
    let text = "[lsp.rust]\noptions = { x = nan }\n";
    let dir = files("nan", Some(text), &[]);
    let (config, locks) = (dir.join("zendo/config.toml"), dir.join("locks"));
    let err = write_choice(
        &locks,
        &config,
        &Sources::default(),
        "rust",
        Path::new("/srv/x"),
        true,
        Path::new(HOME),
    )
    .expect_err("no write");
    assert!(
        err.contains("options with a date or a number that is not finite"),
        "{err}"
    );
    assert_eq!(read(&config), text);
}
