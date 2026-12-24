//! `zendo doctor`, `zendo doctor --fix` and `zendo init` (docs/zendo/cli): doctor writes no file,
//! `--fix` repairs what needs no judgement without the agent, `--agent` gives the rest to the agent,
//! which may change only the structure file, and init prepares the repository.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};
use zendo::atomic;
use zendo::setup::doctor as setup_doctor;
use zendo_test_support::test_folder;

/// Make `dir` a git repository as git sees one, with no program: a `.git` folder with `HEAD`,
/// `objects` and `refs` (ZENDO-8).
fn make_repo(dir: &Path) {
    fs::create_dir_all(dir.join(".git/objects")).unwrap();
    fs::create_dir_all(dir.join(".git/refs")).unwrap();
    fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
}

fn repo(name: &str) -> (PathBuf, PathBuf) {
    let base =
        test_folder::own(env::temp_dir().join(format!("zendo-fix-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&base);
    let root = base.join("repo");
    fs::create_dir_all(root.join("docs")).unwrap();
    make_repo(&root);
    fs::write(root.join("README.md"), "# readme\n").unwrap();
    trust(&base.join("home"), &base);
    (root, base.join("home"))
}

/// The user trusts `folder` (TRUST-3): the agent of the checks and of `--fix --agent` works in the
/// repository.
fn trust(home: &Path, folder: &Path) {
    fs::create_dir_all(home.join(".zendo")).unwrap();
    fs::write(
        home.join(".zendo/config.toml"),
        format!(
            "trusted_dirs = [{{ dir = \"{}\", user = \"tester\" }}]\n",
            folder.display()
        ),
    )
    .unwrap();
}

fn doctor(root: &Path, home: &Path, args: &[&str]) -> (bool, String) {
    zendo(root, home, &[&["doctor", "--mock"], args].concat())
}

/// Run `zendo` with `args` in `root`, with `home` as the home folder. Returns the success and the output.
fn zendo(root: &Path, home: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zendo"))
        .args(args)
        .current_dir(root)
        // ZENDO-9: zendo does not look for a repository above the folder of the test.
        .env("GIT_CEILING_DIRECTORIES", root.parent().unwrap())
        .env("HOME", home)
        .env("USER", "tester")
        .env("ZENDO_NO_UPDATE_CHECK", "1")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        // The zendo section of the user (SESSIONS-22) goes under `home`, never to the real folders.
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("CODEX_HOME")
        .output()
        .unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// The files that zendo can write in the repository, and the instructions of the user for Claude Code.
fn zendo_files(root: &Path, home: &Path) -> [PathBuf; 4] {
    [
        root.join("project-structure.toml"),
        root.join("CLAUDE.md"),
        root.join(".gitignore"),
        home.join(".claude/CLAUDE.md"),
    ]
}

fn understood(root: &Path) -> bool {
    setup_doctor::structure_problem(root).is_none()
}

#[test]
fn zendo_fixes_key_names_and_paths_by_itself() {
    let (root, home) = repo("quick");
    fs::write(
        root.join("project-structure.toml"),
        "# mine\n[[entry]]\npath = \"./docs\"\ndescription = \"Docs.\" # keep\nmain = \"yes\"\n",
    )
    .unwrap();
    let (ok, out) = doctor(&root, &home, &["--fix"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("zendo fixed") && !out.contains("is fixing the file"),
        "{out}"
    );
    let text = fs::read_to_string(root.join("project-structure.toml")).unwrap();
    assert!(
        text.contains("# mine") && text.contains("# keep") && text.contains("about = \"Docs.\""),
        "{text}"
    );
    assert!(understood(&root));
}

#[test]
fn claude_fixes_the_rest_and_may_change_only_that_file() {
    let (root, home) = repo("claude");
    fs::write(
        root.join("project-structure.toml"),
        "[[entry]\npath = docs\n",
    )
    .unwrap();
    let (ok, out) = doctor(&root, &home, &["--fix", "--agent"]);
    assert!(ok, "{out}");
    assert!(out.contains("refused") && out.contains("allowed"), "{out}");
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "# readme\n"
    );
    assert!(understood(&root));
    // A copy of the broken file is kept outside the repo.
    let backups = home.join(".local/share/zendo/backups");
    assert_eq!(fs::read_dir(backups).unwrap().count(), 1);
}

// STRUCT-6, STRUCT-8: without `--fix`, doctor names the command and changes nothing.
#[test]
fn without_fix_nothing_changes() {
    let (root, home) = repo("hint");
    fs::write(root.join("project-structure.toml"), "[[entry]\n").unwrap();
    let (ok, out) = doctor(&root, &home, &[]);
    assert!(!ok);
    assert!(out.contains("zendo doctor --fix"), "{out}");
    assert_eq!(
        fs::read_to_string(root.join("project-structure.toml")).unwrap(),
        "[[entry]\n"
    );
}

#[test]
fn a_missing_file_is_created_from_project_structure_md() {
    let (root, home) = repo("create");
    fs::write(
        root.join("project-structure.md"),
        "# Project directory structure\n\n- docs/: the docs\n",
    )
    .unwrap();
    let (ok, out) = doctor(&root, &home, &["--fix", "--agent"]);
    assert!(ok, "{out}");
    assert!(out.contains("created"), "{out}");
    assert!(understood(&root));
}

// STRUCT-2, STRUCT-7, CMD-15: `--fix` without `--agent` does not call the agent; it names `--agent`
// for what needs judgement.
#[test]
fn fix_without_claude_does_not_call_the_agent() {
    let (root, home) = repo("no-claude");
    fs::write(
        root.join("project-structure.toml"),
        "[[entry]\npath = docs\n",
    )
    .unwrap();
    let (ok, out) = doctor(&root, &home, &["--fix"]);
    assert!(!ok, "{out}");
    assert!(
        out.contains("zendo doctor --fix --agent") && !out.contains("is fixing the file"),
        "{out}"
    );
    assert_eq!(
        fs::read_to_string(root.join("project-structure.toml")).unwrap(),
        "[[entry]\npath = docs\n"
    );
}

// CMD-14, LSP-9: `zendo doctor` without `--fix` creates and changes no file, and names `zendo doctor
// --fix`; a language with no choice is a warning, and the config does not change.
#[test]
fn doctor_writes_no_file() {
    let (root, home) = repo("read-only");
    fs::create_dir_all(home.join(".claude")).unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\n").unwrap();
    let config = fs::read_to_string(home.join(".zendo/config.toml")).unwrap();
    let (ok, out) = doctor(&root, &home, &[]);
    assert!(ok, "{out}");
    for f in zendo_files(&root, &home) {
        assert!(!f.exists(), "{} · {out}", f.display());
    }
    assert!(out.contains("zendo doctor --fix"), "{out}");
    assert!(
        out.contains("rust-analyzer: no choice for this repository yet"),
        "{out}"
    );
    assert_eq!(
        fs::read_to_string(home.join(".zendo/config.toml")).unwrap(),
        config
    );
}

// CMD-15, STRUCT-16 to STRUCT-18, SESSIONS-22: `zendo doctor --fix` repairs the repository and the
// machine without the agent, reports each file, and a second run changes nothing.
#[test]
fn doctor_fix_repairs_the_repository_and_the_machine() {
    let (root, home) = repo("fix-all");
    fs::create_dir_all(home.join(".claude")).unwrap();
    let (ok, out) = doctor(&root, &home, &["--fix"]);
    assert!(ok, "{out}");
    assert!(!out.contains("is fixing the file"), "{out}");
    let files = zendo_files(&root, &home);
    for f in &files {
        assert!(f.exists(), "{} · {out}", f.display());
    }
    assert!(
        out.contains("project-structure.toml")
            && out.contains("CLAUDE.md")
            && out.contains(".gitignore"),
        "{out}"
    );
    assert!(
        fs::read_to_string(&files[3])
            .unwrap()
            .contains("MCP server `zendo`")
    );
    let before: Vec<String> = files
        .iter()
        .map(|f| fs::read_to_string(f).unwrap())
        .collect();
    let (ok, out) = doctor(&root, &home, &["--fix"]);
    assert!(ok, "{out}");
    let after: Vec<String> = files
        .iter()
        .map(|f| fs::read_to_string(f).unwrap())
        .collect();
    assert_eq!(before, after, "a second run changes nothing");
}

// CMD-16, STRUCT-16 to STRUCT-18: `zendo init` prepares the repository, tells each change, and
// writes nothing on the machine.
#[test]
fn init_prepares_the_repository_only() {
    let (root, home) = repo("init");
    fs::create_dir_all(home.join(".claude")).unwrap();
    let (ok, out) = zendo(&root, &home, &["init"]);
    assert!(ok, "{out}");
    let files = zendo_files(&root, &home);
    assert!(
        files[..3].iter().all(|f| f.exists()) && !files[3].exists(),
        "{out}"
    );
    assert!(
        out.contains("project-structure.toml")
            && out.contains("CLAUDE.md")
            && out.contains(".gitignore"),
        "{out}"
    );
    assert!(setup_doctor::structure_problem(&root).is_none());
}

// LSP-7: without a terminal, `zendo init` prints the line of the config that sets the choice of a
// language, records nothing, and waits for no input.
#[test]
fn init_without_a_terminal_prints_the_choice() {
    let (root, home) = repo("init-lsp");
    fs::write(root.join("Cargo.toml"), "[package]\n").unwrap();
    let config = fs::read_to_string(home.join(".zendo/config.toml")).unwrap();
    let (ok, out) = zendo(&root, &home, &["init"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("[lsp.rust]")
            && out.contains("on = [")
            && out.contains("No one can answer here"),
        "{out}"
    );
    assert_eq!(
        fs::read_to_string(home.join(".zendo/config.toml")).unwrap(),
        config
    );
}

// LSP-8, LSP-12, PROFILE-2, PROFILE-23: `zendo init` reads the choice through the profile of the
// folder: a profile file that sets the choice off leaves nothing to ask.
#[test]
fn init_reads_the_choice_through_the_profile_of_the_folder() {
    let (root, home) = repo("init-profile");
    fs::write(root.join("Cargo.toml"), "[package]\n").unwrap();
    let main = fs::canonicalize(&root).unwrap();
    let config = home.join(".zendo/config.toml");
    let text = fs::read_to_string(&config).unwrap();
    fs::write(
        &config,
        format!("{text}[profile_dirs]\n\"{}\" = \"work\"\n", main.display()),
    )
    .unwrap();
    fs::create_dir_all(home.join(".zendo/profiles")).unwrap();
    fs::write(
        home.join(".zendo/profiles/work.toml"),
        format!("[lsp.rust]\noff = [\"{}\"]\n", main.display()),
    )
    .unwrap();
    let (ok, out) = zendo(&root, &home, &["init"]);
    assert!(ok, "{out}");
    assert!(
        !out.contains("[lsp.rust]") && !out.contains("no choice for this repository"),
        "{out}"
    );
}

// CMD-16, PROFILE-3, LSP-7: a profile of `[profile_dirs]` whose file is not there does not stop
// `zendo init`: it prepares the repository, names the problem, and records no choice of a language
// server, as the file of the choice is not known.
#[test]
fn init_goes_on_without_a_profile_that_is_not_there() {
    let (root, home) = repo("init-no-profile");
    fs::write(root.join("Cargo.toml"), "[package]\n").unwrap();
    let main = fs::canonicalize(&root).unwrap();
    let config = home.join(".zendo/config.toml");
    let text = format!(
        "{}[profile_dirs]\n\"{}\" = \"gone\"\n",
        fs::read_to_string(&config).unwrap(),
        main.display()
    );
    fs::write(&config, &text).unwrap();
    let (ok, out) = zendo(&root, &home, &["init"]);
    assert!(ok, "{out}");
    assert!(root.join("project-structure.toml").exists(), "{out}");
    assert!(
        out.contains("no profile `gone`") && out.contains("[lsp.rust]"),
        "{out}"
    );
    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

// CMD-16, CMD-2, ZENDO-8, ZENDO-9: outside a repository, `zendo init` says so and fails, and
// writes nothing. An empty `.git` makes no repository, and the ceiling of `zendo` keeps the search
// below the folders that other programs share.
#[test]
fn init_outside_a_repository_fails() {
    let (root, home) = repo("init-outside");
    fs::remove_dir_all(root.join(".git")).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::create_dir_all(&home).unwrap();
    let (ok, out) = zendo(&root, &home, &["init"]);
    assert!(!ok, "{out}");
    assert!(out.contains("not a git repository"), "{out}");
    let written: Vec<PathBuf> = zendo_files(&root, &home)
        .into_iter()
        .filter(|f| f.exists())
        .collect();
    assert!(
        written.is_empty(),
        "init writes no file: {written:?}\n{out}"
    );
}

// WRITE-17, ADR 0029, CMD-16: the command line takes the locks of the files of the user in the
// folder of the runtime, `~/.zendo/locks`: while a zendo holds the lock of `CLAUDE.md`, `zendo
// init` does not write it, and says so.
#[test]
fn init_waits_for_the_lock_of_the_runtime() {
    let (root, home) = repo("init-lock");
    let held = atomic::lock(&home.join(".zendo/locks"), &root.join("CLAUDE.md")).unwrap();
    let (ok, out) = zendo(&root, &home, &["init"]);
    drop(held);
    assert!(
        !ok && out.contains("cannot write") && out.contains("CLAUDE.md"),
        "{out}"
    );
    assert!(!root.join("CLAUDE.md").exists(), "{out}");
    assert!(
        root.join("project-structure.toml").exists(),
        "the other files are written: {out}"
    );
}

// WRITE-5, ADR 0029, STRUCT-2: the fix of zendo goes in place into the structure file, so a second
// hard link sees it.
#[cfg(unix)]
#[test]
fn the_fix_of_zendo_keeps_the_identity_of_the_file() {
    let (root, home) = repo("quick-in-place");
    let (file, link) = (
        root.join("project-structure.toml"),
        root.parent().unwrap().join("second.toml"),
    );
    fs::write(
        &file,
        "# mine\n[[entry]]\npath = \"./docs\"\ndescription = \"Docs.\"\n",
    )
    .unwrap();
    fs::hard_link(&file, &link).unwrap();
    let (ok, out) = doctor(&root, &home, &["--fix"]);
    assert!(ok && out.contains("zendo fixed"), "{out}");
    assert!(
        fs::read_to_string(&link)
            .unwrap()
            .contains("about = \"Docs.\""),
        "the second link sees the fix: {out}"
    );
}

// WRITE-23, WRITE-26, FAIL-6, FAIL-7, A3R-2: a write of the config stopped halfway and left the
// backup `config.toml~~`: the start and `zendo doctor` name the two files and the step, doctor
// fails its line `config`, and neither file changes.
#[test]
fn doctor_names_a_left_backup_of_the_config() {
    let (root, home) = repo("left-backup");
    let config = home.join(".zendo/config.toml");
    let whole = fs::read_to_string(&config).unwrap();
    let backup = home.join(".zendo/config.toml~~");
    fs::write(&config, "# mine\nwid").unwrap();
    fs::write(&backup, &whole).unwrap();
    let (ok, out) = doctor(&root, &home, &[]);
    assert!(!ok, "doctor fails: {out}");
    let named = format!(
        "{} holds the text of {}",
        backup.display(),
        config.display()
    );
    assert!(
        out.contains(&format!("zendo: {named}")),
        "the start names it: {out}"
    );
    assert!(
        out.lines()
            .any(|l| l.contains("config") && l.contains(&named) && l.contains("then delete")),
        "the line config names it: {out}"
    );
    assert_eq!(
        (
            fs::read_to_string(&config).unwrap(),
            fs::read_to_string(&backup).unwrap()
        ),
        ("# mine\nwid".to_string(), whole)
    );
}
