use super::{
    FILE, Out, PathBuf, Paths, SECTION_MARKS, apply, project_changes, structure_from_template,
    user_changes, with_section,
};
use crate::atomic;
use crate::docs::structure;
use crate::repo::tests;
use crate::runtime::test_folder;
use std::{env, fs, slice};

fn repo(name: &str, dirs: &[&str], files: &[&str]) -> PathBuf {
    let d = test_folder::own(env::temp_dir().join(format!(
        "zendo-doctor-project-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&d);
    tests::make_repo(&d);
    for x in dirs {
        fs::create_dir_all(d.join(x)).unwrap();
    }
    for f in files {
        fs::write(d.join(f), "x\n").unwrap();
    }
    d
}

// STRUCT-16: the template keeps only the paths that are in the repository, and it is valid.
#[test]
fn the_template_keeps_only_the_paths_that_are_here() {
    let root = repo(
        "template",
        &["docs/adr", "docs/design", "src"],
        &["README.md"],
    );
    let text = structure_from_template(&root);
    let r = structure::check(&text, &root);
    let st = r.parsed.as_ref().unwrap();
    assert!(r.issues.is_empty(), "{:?}", r.issues);
    let paths: Vec<String> = st.entries.iter().map(|e| e.paths_label()).collect();
    assert_eq!(
        paths,
        vec!["README.md", "docs", "docs/design", "docs/adr", "src"]
    );
    assert!(text.contains(&format!(
        "name = \"{}\"",
        root.file_name().unwrap().to_string_lossy()
    )));
    assert!(!text.contains("{{"), "no placeholder is left");
    let _ = fs::remove_dir_all(&root);
}

// STRUCT-17: the zendo section goes in once, and doctor replaces it; the text around it stays.
#[test]
fn the_zendo_section_is_replaced_and_the_rest_stays() {
    let once = with_section("# Rules\n\nMine.\n", "new", SECTION_MARKS);
    assert_eq!(
        once,
        "# Rules\n\nMine.\n\n<!-- zendo -->\nnew\n<!-- /zendo -->\n"
    );
    let again = with_section(&format!("{once}After.\n"), "newer", SECTION_MARKS);
    assert_eq!(
        again,
        "# Rules\n\nMine.\n\n<!-- zendo -->\nnewer\n<!-- /zendo -->\nAfter.\n"
    );
    assert_eq!(
        with_section("", "x", SECTION_MARKS),
        "<!-- zendo -->\nx\n<!-- /zendo -->\n"
    );
}

// STRUCT-16, STRUCT-17, STRUCT-18, CMD-15, CMD-16: zendo makes the file, writes the section for the agent, and
// ignores .zendo/ in git; a second run changes nothing.
#[test]
fn doctor_sets_up_the_repository_once() {
    let root = repo("setup", &["docs/notes"], &["README.md"]);
    fs::write(root.join(".gitignore"), "/target\n").unwrap();
    let paths = Paths {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        repo_notes: root.join("docs/notes"),
        env: Default::default(),
        agents_off: None,
        settings: PathBuf::new(),
        locks: root.join(".zendo/locks"),
        answers: Default::default(),
    };
    let mut o = Out::new();
    apply(
        &paths.locks,
        project_changes(&paths.root, "npx @agentclientprotocol/claude-agent-acp"),
        &mut o,
    );
    assert!(root.join(FILE).exists());
    let claude = fs::read_to_string(root.join("CLAUDE.md")).unwrap();
    assert!(
        claude.contains("<!-- zendo -->") && claude.contains("project-structure.toml"),
        "{claude}"
    );
    // SESSIONS-22: the rule for zendo sessions is in the file of the user, not in the project.
    assert!(!claude.contains("MCP server"), "{claude}");
    assert!(!root.join("AGENTS.md").exists());
    let ignore = fs::read_to_string(root.join(".gitignore")).unwrap();
    assert!(
        ignore.starts_with("/target\n") && ignore.contains("\n.zendo/\n"),
        "{ignore}"
    );
    let before: Vec<String> = [FILE, "CLAUDE.md", ".gitignore"]
        .iter()
        .map(|f| fs::read_to_string(root.join(f)).unwrap())
        .collect();
    apply(
        &paths.locks,
        project_changes(&paths.root, "npx @agentclientprotocol/claude-agent-acp"),
        &mut o,
    );
    let after: Vec<String> = [FILE, "CLAUDE.md", ".gitignore"]
        .iter()
        .map(|f| fs::read_to_string(root.join(f)).unwrap())
        .collect();
    assert_eq!(before, after, "a second run changes nothing");
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-22: doctor writes the zendo section into both files of instructions of the user,
// `CLAUDE.md` of Claude Code and `AGENTS.md` of Codex, whichever agent zendo uses; the text of the
// user stays, and a second run changes nothing.
#[test]
fn doctor_writes_the_zendo_section_of_the_user() {
    let home = repo("user-section", &[".claude", ".codex"], &[]);
    let (claude, codex) = (
        home.join(".claude").join("CLAUDE.md"),
        home.join(".codex").join("AGENTS.md"),
    );
    fs::write(&codex, "# Mine\n").unwrap();
    let mut o = Out::new();
    apply(
        &home.join(".zendo/locks"),
        user_changes(&[claude.clone(), codex.clone()]),
        &mut o,
    );
    let text = fs::read_to_string(&claude).unwrap();
    assert!(
        text.starts_with("<!-- zendo -->") && text.contains("If zendo runs your session"),
        "{text}"
    );
    assert!(
        text.contains("follow the instructions of the MCP server `zendo`"),
        "{text}"
    );
    let other = fs::read_to_string(&codex).unwrap();
    assert!(
        other.starts_with("# Mine\n") && other.contains("MCP server `zendo`"),
        "{other}"
    );
    apply(
        &home.join(".zendo/locks"),
        user_changes(&[claude.clone(), codex.clone()]),
        &mut o,
    );
    assert_eq!(
        fs::read_to_string(&claude).unwrap(),
        text,
        "a second run changes nothing"
    );
    assert_eq!(fs::read_to_string(&codex).unwrap(), other);
    let _ = fs::remove_dir_all(&home);
}

// SESSIONS-22: an agent with a folder and no file gets the file; doctor makes no folder for an
// agent that the user does not have.
#[test]
fn doctor_makes_the_file_but_no_folder_for_the_user_section() {
    let home = repo("user-section-none", &[".codex"], &[]);
    let (claude, codex) = (
        home.join(".claude").join("CLAUDE.md"),
        home.join(".codex").join("AGENTS.md"),
    );
    apply(
        &home.join(".zendo/locks"),
        user_changes(&[claude, codex.clone()]),
        &mut Out::new(),
    );
    assert!(!home.join(".claude").exists());
    assert!(
        fs::read_to_string(&codex)
            .unwrap()
            .contains("MCP server `zendo`")
    );
    let _ = fs::remove_dir_all(&home);
}

// CMD-14: the changes of a repository are a list first; nothing is written until zendo applies it.
#[test]
fn the_changes_of_a_repository_are_listed_without_a_write() {
    let root = repo("plan", &[], &["README.md"]);
    let changes = project_changes(&root, "npx @agentclientprotocol/claude-agent-acp");
    let labels: Vec<&str> = changes.iter().map(|c| c.label).collect();
    assert_eq!(labels, ["structure", "agents", "gitignore"]);
    assert!(
        !root.join(FILE).exists()
            && !root.join("CLAUDE.md").exists()
            && !root.join(".gitignore").exists()
    );
    apply(&root.join(".zendo/locks"), changes, &mut Out::new());
    assert!(
        project_changes(&root, "npx @agentclientprotocol/claude-agent-acp").is_empty(),
        "nothing is left after the writes"
    );
    let _ = fs::remove_dir_all(&root);
}

// ADR 0029, WRITE-5, WRITE-17, CMD-15: doctor writes a file of the user in place, so a second hard
// link sees the zendo section; while a second zendo holds the lock of the file, the write fails,
// doctor says so, and the file stays.
#[cfg(unix)]
#[test]
fn doctor_writes_in_place_under_the_lock() {
    let home = repo("in-place", &[".claude"], &[]);
    let (claude, link, locks) = (
        home.join(".claude/CLAUDE.md"),
        home.join("second.md"),
        home.join(".zendo/locks"),
    );
    fs::write(&claude, "# Mine\n").unwrap();
    fs::hard_link(&claude, &link).unwrap();
    let held = atomic::lock(&locks, &claude).unwrap();
    let mut o = Out::new();
    apply(&locks, user_changes(slice::from_ref(&claude)), &mut o);
    assert!(o.failed, "the write failed");
    assert_eq!(
        fs::read_to_string(&claude).unwrap(),
        "# Mine\n",
        "the file stays"
    );
    drop(held);
    apply(
        &locks,
        user_changes(slice::from_ref(&claude)),
        &mut Out::new(),
    );
    assert!(
        fs::read_to_string(&link).unwrap().starts_with("# Mine\n")
            && fs::read_to_string(&link)
                .unwrap()
                .contains("MCP server `zendo`"),
        "the second link sees the section"
    );
    let _ = fs::remove_dir_all(&home);
}

// CMD-15, WRITE-17, FAIL-6, A3R-1: a second zendo writes a file of the user halfway while doctor
// writes its section: doctor waits for the lock, sees that the text is not the text that its
// change was made from, and changes nothing; the message says so with the step.
#[test]
fn doctor_does_not_write_over_a_change_made_in_the_meantime() {
    let home = repo("meantime", &[".claude"], &[]);
    let (claude, locks) = (home.join(".claude/CLAUDE.md"), home.join(".zendo/locks"));
    fs::write(&claude, "# Mine\n").unwrap();
    let changes = user_changes(slice::from_ref(&claude));
    let mut o = Out::new();
    atomic::meet_halfway(&locks, &claude, Some(b"# Mi"), b"# Mine\nMore.\n", || {
        apply(&locks, changes, &mut o)
    });
    assert!(
        o.failed
            && o.text().contains("changed while zendo read it")
            && o.text().contains("run the command again"),
        "{}",
        o.text()
    );
    assert_eq!(
        fs::read_to_string(&claude).unwrap(),
        "# Mine\nMore.\n",
        "the change of the second zendo stays"
    );
    let _ = fs::remove_dir_all(&home);
}
