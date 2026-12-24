use super::{Asker, Out, Path, PathBuf, Place, check_lsp, fix_lsp, found, init_lsp};
use crate::lsp;
use crate::lsp::Server;
use crate::setup::config::{UserConfig, layers, repo_file};
use crate::setup::doctor::lsp_ask::ask;
use std::cell::RefCell;
use std::fs;
use zendo_test_support::test_folder;

/// The programs of a test: what the check of the server finds, the install ends well or not, and
/// the commands that ran.
struct Fake {
    server: Server,
    install_fails: Option<String>,
    checked: RefCell<Vec<Vec<String>>>,
    installed: RefCell<Vec<Vec<String>>>,
}

impl Default for Fake {
    fn default() -> Self {
        Fake {
            server: Server::Missing("not installed".into()),
            install_fails: None,
            checked: RefCell::default(),
            installed: RefCell::default(),
        }
    }
}

impl Fake {
    fn runs() -> Self {
        Fake {
            server: Server::Runs,
            ..Default::default()
        }
    }
}

impl lsp::Programs for Fake {
    fn check(&self, command: &[String]) -> Server {
        self.checked.borrow_mut().push(command.to_vec());
        self.server.clone()
    }
    fn install(&self, command: &[String]) -> Result<(), String> {
        self.installed.borrow_mut().push(command.to_vec());
        self.install_fails.clone().map_or(Ok(()), Err)
    }
}

/// A repository of the test `name` with the files `files`, and a config with `config`, where
/// `{main}` is the main checkout (none: no config file).
fn place(name: &str, files: &[&str], config: Option<&str>) -> (Place, PathBuf) {
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/doctor-lsp-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    let root = dir.join("repo");
    fs::create_dir_all(&root).unwrap();
    test_folder::make_repo(&root);
    files
        .iter()
        .for_each(|f| fs::write(root.join(f), "").unwrap());
    let main = fs::canonicalize(&root).unwrap();
    fs::create_dir_all(dir.join("zendo")).unwrap();
    if let Some(text) = config {
        fs::write(
            dir.join("zendo/config.toml"),
            text.replace("{main}", &main.display().to_string()),
        )
        .unwrap();
    }
    let place = Place::new(
        root,
        dir.join("zendo/config.toml"),
        Default::default(),
        dir.join("locks"),
        PathBuf::from("/home/nobody-of-the-test"),
    );
    (place, main)
}

fn config_text(p: &Place) -> Option<String> {
    fs::read_to_string(&p.config).ok()
}

const INSTALL: [&str; 4] = ["rustup", "component", "add", "rust-analyzer"];

// LSP-9, LSP-13, CMD-14: a language whose choice is not asked is a warning with both fixes; doctor
// writes no file and starts no program.
#[test]
fn doctor_names_a_choice_that_is_not_asked() {
    let (p, main) = place("not-asked", &["Cargo.toml"], None);
    let (fake, mut o) = (Fake::default(), Out::new());
    check_lsp(&p, &fake, &mut o);
    let text = o.text();
    assert!(
        text.contains("! lsp rust-analyzer: no choice for this repository yet"),
        "{text}"
    );
    assert!(
        text.contains("zendo init")
            && text.contains(&format!("[lsp.rust]\non = [\"{}\"]", main.display())),
        "{text}"
    );
    assert!(!o.failed && config_text(&p).is_none());
    assert!(fake.checked.borrow().is_empty() && fake.installed.borrow().is_empty());
}

// LSP-9: a server that does not run while the choice is on is a failure with the fix
// `zendo doctor --fix`; a server that runs is a good line.
#[test]
fn doctor_reports_a_missing_server_that_is_on() {
    let (p, _) = place(
        "on",
        &["Cargo.toml"],
        Some("[lsp.rust]\non = [\"{main}\"]\n"),
    );
    let (fake, mut o) = (Fake::default(), Out::new());
    check_lsp(&p, &fake, &mut o);
    assert!(
        o.failed
            && o.text().contains(
                "✗ lsp rust-analyzer: on in this repository, but it does not run: not installed"
            ),
        "{}",
        o.text()
    );
    assert!(
        o.text().contains("zendo doctor --fix") && fake.installed.borrow().is_empty(),
        "{}",
        o.text()
    );
    assert_eq!(
        *fake.checked.borrow(),
        vec![vec!["rust-analyzer".to_string()]]
    );
    let (fake, mut o) = (Fake::runs(), Out::new());
    check_lsp(&p, &fake, &mut o);
    assert_eq!(
        (o.failed, o.text()),
        (
            false,
            "✓ lsp rust-analyzer: on in this repository".to_string()
        )
    );
}

// LSP-10: a choice that is off is one quiet line that names the setting, and no failure; without a
// file of the language, doctor says nothing of it.
#[test]
fn doctor_shows_an_off_choice_in_one_line_and_nothing_without_the_language() {
    let (p, _) = place(
        "off",
        &["Cargo.toml"],
        Some("[lsp.rust]\noff = [\"{main}\"]\n"),
    );
    let (fake, mut o) = (Fake::default(), Out::new());
    check_lsp(&p, &fake, &mut o);
    assert_eq!(
        o.text(),
        format!(
            "✓ lsp rust-analyzer: off in this repository ([lsp.rust] off in {})",
            p.config.display()
        )
    );
    assert!(!o.failed && fake.checked.borrow().is_empty());
    let (p, _) = place("none", &["go.mod"], None);
    let mut o = Out::new();
    check_lsp(&p, &fake, &mut o);
    assert_eq!(o.text(), "");
}

// LSP-11, LSP-13, CMD-15: `--fix` installs a missing server only where the choice is on, with the
// install command of the entry, and asks nothing.
#[test]
fn fix_installs_only_where_the_choice_is_on() {
    for (name, config) in [
        ("fix-off", Some("[lsp.rust]\noff = [\"{main}\"]\n")),
        ("fix-not-asked", None),
    ] {
        let (p, _) = place(name, &["Cargo.toml"], config);
        let fake = Fake::default();
        fix_lsp(&p, &fake, &mut Out::new());
        assert!(fake.installed.borrow().is_empty(), "{name}");
    }
    let (p, _) = place(
        "fix-on",
        &["Cargo.toml"],
        Some("[lsp.rust]\non = [\"{main}\"]\n"),
    );
    let (fake, mut o) = (Fake::default(), Out::new());
    fix_lsp(&p, &fake, &mut o);
    assert_eq!(
        *fake.installed.borrow(),
        vec![INSTALL.map(String::from).to_vec()]
    );
    assert!(
        o.text().contains("installed rust-analyzer") && !o.failed,
        "{}",
        o.text()
    );
    let (p, _) = place(
        "fix-own",
        &["Cargo.toml"],
        Some("[lsp.rust]\non = [\"{main}\"]\ninstall = [\"my-install\", \"ra\"]\n"),
    );
    let fake = Fake::default();
    fix_lsp(&p, &fake, &mut Out::new());
    assert_eq!(
        *fake.installed.borrow(),
        vec![vec!["my-install".to_string(), "ra".into()]]
    );
    let fake = Fake::runs();
    fix_lsp(&p, &fake, &mut Out::new());
    assert!(
        fake.installed.borrow().is_empty(),
        "a server that runs is not installed again"
    );
}

// LSP-6, LSP-12: in a terminal, init asks; a yes records `on` and installs the missing server, a no
// records `off`; a choice that is made is not asked again.
#[test]
fn init_asks_and_records_the_choice() {
    let (p, main) = place("init-yes", &["Cargo.toml"], Some("# mine\nwidth = 80\n"));
    let (fake, mut o, mut asked) = (Fake::default(), Out::new(), Vec::new());
    init_lsp(
        &p,
        Asker::Terminal(&mut |q: &str| {
            asked.push(q.to_string());
            Some(true)
        }),
        &fake,
        &mut o,
    );
    assert_eq!(
        asked,
        [
            "  Use rust-analyzer for rust code navigation in this repository, and install it if it is missing? [y/N] "
        ]
    );
    let text = config_text(&p).unwrap();
    assert!(
        text.starts_with("# mine\nwidth = 80\n")
            && text.contains(&format!("[lsp.rust]\non = [\"{}\"]\n", main.display())),
        "{text}"
    );
    assert_eq!(
        *fake.installed.borrow(),
        vec![INSTALL.map(String::from).to_vec()]
    );
    assert!(!o.failed, "{}", o.text());
    let mut again = 0;
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| {
            again += 1;
            Some(false)
        }),
        &fake,
        &mut Out::new(),
    );
    assert_eq!(again, 0);
    let (p, main) = place("init-no", &["Cargo.toml"], None);
    let fake = Fake::default();
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(false)),
        &fake,
        &mut Out::new(),
    );
    assert_eq!(
        UserConfig::load_from(&p.config).lsp["rust"].off,
        Some(vec![main.display().to_string()])
    );
    assert!(fake.installed.borrow().is_empty() && fake.checked.borrow().is_empty());
}

// LSP-7: without a terminal, init prints the line of the config, records nothing and reads no input.
#[test]
fn init_without_a_terminal_prints_the_line() {
    let (p, main) = place("init-no-terminal", &["Cargo.toml"], None);
    let (fake, mut o) = (Fake::default(), Out::new());
    init_lsp(&p, Asker::NoTerminal, &fake, &mut o);
    assert!(
        o.text()
            .contains(&format!("[lsp.rust]\non = [\"{}\"]", main.display())),
        "{}",
        o.text()
    );
    assert!(config_text(&p).is_none() && fake.installed.borrow().is_empty() && !o.failed);
}

// LSP-14: a failed install shows the output of the install command and keeps the choice.
#[test]
fn a_failed_install_keeps_the_choice() {
    let (p, main) = place("install-fails", &["Cargo.toml"], None);
    let (fake, mut o) = (
        Fake {
            install_fails: Some("error: no network\nsecond line".into()),
            ..Default::default()
        },
        Out::new(),
    );
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(true)),
        &fake,
        &mut o,
    );
    assert!(
        o.failed && o.text().contains("error: no network\nsecond line"),
        "{}",
        o.text()
    );
    assert_eq!(
        UserConfig::load_from(&p.config).lsp["rust"].on,
        Some(vec![main.display().to_string()])
    );
}

// LSP-18: a choice that zendo cannot write is said, nothing installs, and the choice stays not
// asked.
#[test]
fn a_failed_write_leaves_the_choice_not_asked() {
    let (mut p, _) = place("write-fails", &["Cargo.toml"], None);
    fs::write(p.config.with_file_name("file"), "x\n").unwrap();
    p.config = p.config.with_file_name("file").join("config.toml");
    let (fake, mut o) = (Fake::default(), Out::new());
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(true)),
        &fake,
        &mut o,
    );
    assert!(
        o.failed && o.text().contains("could not record the choice of rust"),
        "{}",
        o.text()
    );
    assert!(fake.installed.borrow().is_empty());
    let mut o = Out::new();
    check_lsp(&p, &fake, &mut o);
    assert!(
        o.text().contains("no choice for this repository yet"),
        "{}",
        o.text()
    );
}

// LSP-6: only `y` or `yes` is a yes, and an empty line is a no; the end of the input or an error
// of the read is no answer.
#[test]
fn the_question_takes_only_an_explicit_yes() {
    let answer = |input: &str| {
        let mut out = Vec::new();
        let yes = ask(&mut input.as_bytes(), &mut out, "Q? ");
        assert_eq!(out, b"Q? ");
        yes
    };
    assert_eq!(
        [answer("y\n"), answer("yes\n"), answer("Y\n")],
        [Some(true); 3]
    );
    assert_eq!(
        [answer("\n"), answer("n\n"), answer("yeah\n")],
        [Some(false); 3]
    );
    assert_eq!(answer(""), None);
}

// LSP-6: without an answer, init records nothing, and the choice stays not asked.
#[test]
fn no_answer_records_nothing() {
    let (p, _) = place("no-answer", &["Cargo.toml"], None);
    let (fake, mut o) = (Fake::default(), Out::new());
    init_lsp(&p, Asker::Terminal(&mut |_: &str| None), &fake, &mut o);
    assert!(
        config_text(&p).is_none() && fake.installed.borrow().is_empty(),
        "{}",
        o.text()
    );
    assert!(o.text().contains("no answer"), "{}", o.text());
}

// LSP-12, PROFILE-23, LSP-8: with a profile whose file sets the entry, init reads the choice
// through it and writes the answer into it; the config does not change.
#[test]
fn init_writes_into_the_profile_file_that_sets_the_entry() {
    let (mut p, main) = place("init-profile", &["Cargo.toml"], Some("width = 80\n"));
    let profile = p.config.with_file_name("profiles").join("work.toml");
    fs::create_dir_all(profile.parent().unwrap()).unwrap();
    fs::write(&profile, "[lsp.rust]\ncommand = [\"rust-analyzer\"]\n").unwrap();
    p.sources.profile = Some("work".into());
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(false)),
        &Fake::default(),
        &mut Out::new(),
    );
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        format!(
            "[lsp.rust]\ncommand = [\"rust-analyzer\"]\noff = [\"{}\"]\n",
            main.display()
        )
    );
    assert_eq!(config_text(&p).unwrap(), "width = 80\n");
    let mut o = Out::new();
    check_lsp(&p, &Fake::default(), &mut o);
    assert!(
        o.text().contains(&format!(
            "off in this repository ([lsp.rust] off in {})",
            profile.display()
        )),
        "{}",
        o.text()
    );
}

// LSP-8: in a linked worktree, the choice of the main checkout applies, and a write records the
// path of the main checkout.
#[test]
fn a_worktree_has_the_choice_of_its_main_checkout() {
    let (p, main) = place("worktree", &[], None);
    let git = main.join(".git/worktrees/wt");
    fs::create_dir_all(&git).unwrap();
    fs::write(git.join("HEAD"), "ref: refs/heads/wt\n").unwrap();
    fs::write(git.join("commondir"), "../..\n").unwrap();
    let wt = p.config.parent().unwrap().with_file_name("wt");
    fs::create_dir_all(&wt).unwrap();
    fs::write(wt.join(".git"), format!("gitdir: {}\n", git.display())).unwrap();
    fs::write(wt.join("Cargo.toml"), "").unwrap();
    let p = Place::new(
        wt,
        p.config.clone(),
        p.sources.clone(),
        p.locks.clone(),
        p.home.clone(),
    );
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(true)),
        &Fake::runs(),
        &mut Out::new(),
    );
    assert_eq!(
        UserConfig::load_from(&p.config).lsp["rust"].on,
        Some(vec![main.display().to_string()])
    );
    let mut o = Out::new();
    check_lsp(&p, &Fake::runs(), &mut o);
    assert_eq!(o.text(), "✓ lsp rust-analyzer: on in this repository");
}

// LSP-9, LSP-11: a server that is there but does not answer `--version` as expected is a warning,
// no failure, and `--fix` does not install it again.
#[test]
fn a_server_that_rejects_the_version_is_not_installed_again() {
    let (p, _) = place(
        "unclear",
        &["Cargo.toml"],
        Some("[lsp.rust]\non = [\"{main}\"]\n"),
    );
    let fake = Fake {
        server: Server::Unclear("`ra --version` failed: unknown flag".into()),
        ..Default::default()
    };
    let mut o = Out::new();
    check_lsp(&p, &fake, &mut o);
    assert!(
        !o.failed
            && o.text().contains(
                "! lsp rust-analyzer: on in this repository; `ra --version` failed: unknown flag"
            ),
        "{}",
        o.text()
    );
    fix_lsp(&p, &fake, &mut Out::new());
    assert!(fake.installed.borrow().is_empty());
}

// LSP-2: doctor and its `--fix` look for the languages of the checkout once in a run.
#[test]
fn the_languages_are_found_once_in_a_run() {
    let (p, _) = place("once", &["Cargo.toml"], None);
    assert_eq!(found(&p).unwrap().unwrap().langs.len(), 1);
    fs::remove_file(p.root.join("Cargo.toml")).unwrap();
    assert_eq!(found(&p).unwrap().unwrap().langs.len(), 1);
}

// LSP-12, PROFILE-3: when the profile of the folder is not there, the file of the choice is not
// known: init asks nothing, records nothing, and prints the line of the config.
#[test]
fn without_the_profile_init_records_nothing() {
    let (p, main) = place("no-profile", &["Cargo.toml"], None);
    let (fake, mut o) = (Fake::default(), Out::new());
    init_lsp(&p, Asker::NoProfile, &fake, &mut o);
    assert!(
        o.text()
            .contains(&format!("[lsp.rust]\non = [\"{}\"]", main.display()))
            && o.text().contains("profile"),
        "{}",
        o.text()
    );
    assert!(config_text(&p).is_none() && fake.checked.borrow().is_empty() && !o.failed);
}

// LSP-9, LSP-6: a server that is there but does not answer `--version` as expected has a hint in
// doctor, and init says it after a yes.
#[test]
fn an_unclear_server_has_a_hint() {
    let (p, _) = place("unclear-hint", &["Cargo.toml"], None);
    let fake = Fake {
        server: Server::Unclear("`rust-analyzer --version` failed: odd".into()),
        ..Default::default()
    };
    let mut o = Out::new();
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(true)),
        &fake,
        &mut o,
    );
    assert!(
        o.text().contains("`rust-analyzer --version` failed: odd")
            && o.text().contains("→ Run `rust-analyzer --version`"),
        "{}",
        o.text()
    );
    let mut o = Out::new();
    check_lsp(&p, &fake, &mut o);
    assert!(
        o.text().contains("→ Run `rust-analyzer --version`"),
        "{}",
        o.text()
    );
    assert!(fake.installed.borrow().is_empty());
}

// LSP-19, LSP-6: in a location that the user does not trust, init asks and records the choice, but
// starts no program: no check and no install of the server; it says how to go on.
#[test]
fn an_untrusted_location_records_the_choice_and_starts_nothing() {
    let (mut p, main) = place("untrusted-init", &["Cargo.toml"], None);
    p.trusted = false;
    let (fake, mut o) = (Fake::default(), Out::new());
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(true)),
        &fake,
        &mut o,
    );
    assert_eq!(
        UserConfig::load_from(&p.config).lsp["rust"].on,
        Some(vec![main.display().to_string()])
    );
    assert!(fake.checked.borrow().is_empty() && fake.installed.borrow().is_empty());
    assert!(
        o.text().contains("not trusted") && o.text().contains("zendo doctor --fix"),
        "{}",
        o.text()
    );
}

// LSP-19, LSP-9, LSP-11: in a location that the user does not trust, doctor and `--fix` start no
// program for a server that is on: one line says that it is not checked.
#[test]
fn an_untrusted_location_checks_and_installs_no_server() {
    let (mut p, _) = place(
        "untrusted-doctor",
        &["Cargo.toml"],
        Some("[lsp.rust]\non = [\"{main}\"]\n"),
    );
    p.trusted = false;
    let (fake, mut o) = (Fake::default(), Out::new());
    fix_lsp(&p, &fake, &mut o);
    check_lsp(&p, &fake, &mut o);
    assert!(fake.checked.borrow().is_empty() && fake.installed.borrow().is_empty());
    assert!(!o.failed, "{}", o.text());
    assert_eq!(
        o.text()
            .lines()
            .filter(|l| l.contains("not checked, as the folder is not trusted"))
            .count(),
        1,
        "{}",
        o.text()
    );
}

/// The overrides file of the user beside the config of `p` (REPO-1).
fn overrides(p: &Place) -> PathBuf {
    repo_file::overrides_file(&p.config)
}

// LSP-9, REPO-1: a choice that an overrides file holds lies over the config, and doctor names the
// overrides file as the file of the choice, not the config, which has no such line.
#[test]
fn doctor_names_the_overrides_file_of_an_off_choice() {
    let (p, main) = place("over-off", &["Cargo.toml"], Some("width = 80\n"));
    fs::write(
        overrides(&p),
        format!("[lsp.rust]\noff = [\"{}\"]\n", main.display()),
    )
    .unwrap();
    let mut o = Out::new();
    check_lsp(&p, &Fake::default(), &mut o);
    assert!(
        o.text().contains(&format!(
            "off in this repository ([lsp.rust] off in {})",
            overrides(&p).display()
        )),
        "{}",
        o.text()
    );
}

// LSP-9, LSP-12, REPO-3: while an overrides file sets the entry of a language, the hint of a choice
// that is not asked names the file that init writes, the overrides file; init writes there.
#[test]
fn the_hint_of_a_choice_names_the_file_that_init_writes() {
    let (p, main) = place("over-hint", &["Cargo.toml"], Some("width = 80\n"));
    fs::write(overrides(&p), "[lsp.rust]\ncommand = [\"rust-analyzer\"]\n").unwrap();
    let mut o = Out::new();
    check_lsp(&p, &Fake::default(), &mut o);
    assert!(
        o.text()
            .contains(&format!("add the folder to {}:", overrides(&p).display())),
        "{}",
        o.text()
    );
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(false)),
        &Fake::default(),
        &mut Out::new(),
    );
    assert_eq!(
        fs::read_to_string(overrides(&p)).unwrap(),
        format!(
            "[lsp.rust]\ncommand = [\"rust-analyzer\"]\noff = [\"{}\"]\n",
            main.display()
        )
    );
    assert_eq!(config_text(&p).unwrap(), "width = 80\n");
}

/// `p` with the repository file `text` of its main checkout `main`, which the user allowed (REPO-6).
fn with_team(mut p: Place, main: &Path, text: &str) -> Place {
    use crate::setup::config::repo_file::{RepoFile, hash};
    fs::write(main.join("zendo.toml"), text).unwrap();
    let repo = RepoFile {
        root: main.to_path_buf(),
        home: p.home.clone(),
        user: Some("u".into()),
        allowed: vec![hash(text.as_bytes())],
    };
    p.sources = layers::Sources {
        profile: None,
        repo: Some(repo),
    };
    p
}

// LSP-2, LSP-6, REPO-1, REPO-3: a language that the repository file adds is a language of doctor
// and init; the choice for it goes into the overrides file, over the team layer, and the config
// and the repository file stay.
#[test]
fn a_language_of_the_repository_file_is_asked_and_written_over_it() {
    let (p, main) = place("team-lang", &["toy.cfg"], Some("width = 80\n"));
    let team =
        "[lsp.toy]\ncommand = [\"toy-ls\"]\nextensions = [\"toy\"]\ndetect = [\"toy.cfg\"]\n";
    let p = with_team(p, &main, team);
    let mut o = Out::new();
    check_lsp(&p, &Fake::default(), &mut o);
    assert!(
        o.text()
            .contains("! lsp toy-ls: no choice for this repository yet"),
        "{}",
        o.text()
    );
    assert!(
        o.text()
            .contains(&format!("add the folder to {}:", overrides(&p).display())),
        "{}",
        o.text()
    );
    init_lsp(
        &p,
        Asker::Terminal(&mut |_: &str| Some(false)),
        &Fake::default(),
        &mut Out::new(),
    );
    // A new overrides file starts with a head of its own (REPO-3).
    let over = fs::read_to_string(overrides(&p)).unwrap_or_default();
    assert!(
        over.starts_with("# zendo overrides")
            && over.ends_with(&format!("\n[lsp.toy]\noff = [\"{}\"]\n", main.display())),
        "{over}"
    );
    assert_eq!(
        (
            config_text(&p).unwrap(),
            fs::read_to_string(main.join("zendo.toml")).unwrap()
        ),
        ("width = 80\n".to_string(), team.to_string())
    );
    let mut o = Out::new();
    check_lsp(&p, &Fake::default(), &mut o);
    assert!(
        o.text().contains(&format!(
            "off in this repository ([lsp.toy] off in {})",
            overrides(&p).display()
        )),
        "{}",
        o.text()
    );
}

// LSP-9, REPO-1: a choice that the repository file holds is named with the repository file.
#[test]
fn doctor_names_the_repository_file_of_a_choice() {
    let (p, main) = place("team-off", &["Cargo.toml"], Some("width = 80\n"));
    let p = with_team(
        p,
        &main,
        &format!("[lsp.rust]\noff = [\"{}\"]\n", main.display()),
    );
    let mut o = Out::new();
    check_lsp(&p, &Fake::default(), &mut o);
    assert!(
        o.text().contains(&format!(
            "off in this repository ([lsp.rust] off in {})",
            main.join("zendo.toml").display()
        )),
        "{}",
        o.text()
    );
}
