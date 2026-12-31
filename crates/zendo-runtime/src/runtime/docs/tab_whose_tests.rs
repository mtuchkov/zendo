use super::{Facts, Nested, Path, PathBuf, facts, perform, rules};
use crate::core::shared::tab_row;
use crate::core::shared::tabs_io;
use crate::core::{app, docs};
use crate::runtime::perform as runtime_perform;
use std::fs as std_fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use zendo_test_support::test_folder;

/// The facts of a file of the checkout that the disk tells nothing more of.
const PLAIN: Facts = Facts {
    inside: true,
    in_git: false,
    nested: None,
    ignored: false,
};
/// The facts of a file of the checkout that git ignores.
const IGNORED: Facts = Facts {
    ignored: true,
    ..PLAIN
};

/// The facts of a file in a folder with the `.git` `nested`.
fn nested(nested: Nested) -> Facts {
    Facts {
        nested: Some(nested),
        ..PLAIN
    }
}

/// A checkout of this test in a folder of its own, without what an earlier run left: `.gitignore`
/// ignores `target/` and `.worktrees/`, and `docs/.gitignore` ignores `*.tmp`.
fn checkout(name: &str) -> PathBuf {
    let d = test_folder::temp(&format!("zendo-tab-whose-{name}"));
    let _ = std_fs::remove_dir_all(&d);
    for (path, text) in [
        (".git/HEAD", "ref: refs/heads/main\n"),
        (".gitignore", "/target\n/.worktrees/\n"),
        ("docs/.gitignore", "*.tmp\n"),
        ("src/main.rs", "fn main() {}\n"),
        ("docs/a.md", "# A\n"),
        ("docs/a.tmp", "x\n"),
        (".github/ci.yml", "on: push\n"),
        ("target/debug/build/x/out/gen.rs", "// generated\n"),
    ] {
        write(&d.join(path), text);
    }
    d
}

/// The facts of `file` for `checkout`, without the global gitignore of the machine: a test depends
/// on its own files only.
fn facts_of(checkout: &Path, file: &Path) -> Facts {
    facts(checkout, file, false)
}

fn write(path: &Path, text: &str) {
    std_fs::create_dir_all(path.parent().unwrap()).unwrap();
    std_fs::write(path, text).unwrap();
}

// TABS-22: a file that git ignores is told, by the rules of each `.gitignore` above it; a file
// that git does not ignore, also a hidden one, is not.
#[test]
fn a_file_that_git_ignores_is_told() {
    let d = checkout("ignored");
    assert_eq!(
        facts_of(&d, &d.join("target/debug/build/x/out/gen.rs")),
        IGNORED,
        "the output of a build script"
    );
    assert_eq!(
        facts_of(&d, &d.join("docs/a.tmp")),
        IGNORED,
        "the rule of the .gitignore of its folder"
    );
    assert_eq!(facts_of(&d, &d.join("src/main.rs")), PLAIN);
    assert_eq!(facts_of(&d, &d.join("docs/a.md")), PLAIN);
    assert_eq!(
        facts_of(&d, &d.join(".github/ci.yml")),
        PLAIN,
        "a hidden file that git tracks"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-22: the folder of a submodule is told: its `.git` file points into `.git/modules/`, or the
// `.gitmodules` of the checkout names its folder.
#[test]
fn the_folder_of_a_submodule_is_told() {
    let d = checkout("submodule");
    write(&d.join(".git/modules/lib/HEAD"), "ref: refs/heads/main\n");
    write(
        &d.join("vendor/lib/.git"),
        "gitdir: ../../.git/modules/lib\n",
    );
    write(&d.join("vendor/lib/src/lib.rs"), "pub fn f() {}\n");
    write(
        &d.join(".gitmodules"),
        "[submodule \"old\"]\n\tpath = vendor/old\n\turl = https://example.com/old\n",
    );
    write(&d.join("vendor/old/.git/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("vendor/old/a.rs"), "\n");
    assert_eq!(
        facts_of(&d, &d.join("vendor/lib/src/lib.rs")),
        nested(Nested::GitFile),
        "a .git file into .git/modules"
    );
    assert_eq!(
        facts_of(&d, &d.join("vendor/old/a.rs")),
        nested(Nested::Listed),
        "a .git folder that .gitmodules names"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-21: another checkout inside the checkout of the session is told: a worktree, whose `.git`
// file points into `.git/worktrees/`, also where git ignores its folder, and a clone of its own;
// a worktree is no submodule.
#[test]
fn another_checkout_inside_the_checkout_is_told() {
    let d = checkout("worktree");
    write(&d.join(".git/worktrees/3/commondir"), "../..\n");
    write(
        &d.join(".worktrees/3/.git"),
        &format!("gitdir: {}\n", d.join(".git/worktrees/3").display()),
    );
    write(&d.join(".worktrees/3/src/main.rs"), "fn main() {}\n");
    // A worktree whose admin folder is gone still points into `worktrees`.
    write(&d.join("nested/.git"), "gitdir: ../.git/worktrees/nested\n");
    write(&d.join("nested/n.md"), "# N\n");
    write(&d.join("clone/.git/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("clone/c.md"), "# C\n");
    assert_eq!(
        facts_of(&d, &d.join(".worktrees/3/src/main.rs")),
        Facts {
            ignored: true,
            ..nested(Nested::Worktree)
        },
        "a worktree of another session in an ignored folder"
    );
    assert_eq!(
        facts_of(&d, &d.join("nested/n.md")),
        nested(Nested::Worktree),
        "a worktree in a folder of the checkout"
    );
    assert_eq!(
        facts_of(&d, &d.join("clone/c.md")),
        nested(Nested::Unlisted),
        "a clone that no .gitmodules names"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-6, TABS-21: a file outside the checkout of the session has no facts, as a file of the main
// checkout for a session whose checkout is a worktree in it.
#[test]
fn the_main_checkout_is_outside_the_checkout_of_a_worktree() {
    let d = checkout("main");
    write(&d.join(".git/worktrees/3/commondir"), "../..\n");
    write(
        &d.join(".worktrees/3/.git"),
        &format!("gitdir: {}\n", d.join(".git/worktrees/3").display()),
    );
    write(&d.join(".worktrees/3/src/main.rs"), "fn main() {}\n");
    let session = d.join(".worktrees/3");
    assert_eq!(facts_of(&session, &d.join("src/main.rs")), Facts::default());
    assert_eq!(
        facts_of(&session, &session.join("src/main.rs")),
        PLAIN,
        "its own file"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-22: a file that is not there tells nothing, also where a rule of git would ignore it.
#[test]
fn a_file_that_is_not_there_tells_nothing() {
    let d = checkout("missing");
    assert_eq!(facts_of(&d, &d.join("docs/gone.md")), PLAIN);
    assert_eq!(
        facts_of(&d, &d.join("docs/gone.tmp")),
        PLAIN,
        "not ignored: not there"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-21, TABS-22, TICKET-4, COMP-6: the answer names the session, the ticket and the files of
// the question, with the facts of each file in their order; it is the news of the tabs, with no
// wrap of the docs group (ADR 0043).
#[test]
fn the_answer_returns_the_question() {
    let d = checkout("answer");
    let ticket = app::Latest::<()>::default().start().0;
    let files = tab_row::Files {
        checkout: d.clone(),
        tabs: vec![
            ("src/main.rs".into(), d.join("src/main.rs")),
            (
                "target/debug/build/x/out/gen.rs".into(),
                d.join("target/debug/build/x/out/gen.rs"),
            ),
        ],
        ..Default::default()
    };
    let tabs_io::News::Whose {
        session,
        ticket: told,
        files: named,
        facts,
        rules,
    } = perform(2, ticket, files.clone(), false)
    else {
        panic!("the facts of the tabs");
    };
    assert!(
        rules.contains(&d.join(".gitignore")) && rules.contains(&d.join("src/.gitignore")),
        "the rule files: {rules:?}"
    );
    assert_eq!(
        (session, told, named, facts),
        (2, ticket, files, vec![PLAIN, IGNORED])
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-6, TABS-21, TABS-22: a path through `..` has the facts of its file: the folder that it names,
// not the letters of the path.
#[test]
fn a_path_through_dot_dot_has_the_facts_of_its_file() {
    let d = checkout("dot-dot");
    assert_eq!(
        facts_of(&d, &d.join("docs/../target/debug/build/x/out/gen.rs")),
        IGNORED
    );
    assert_eq!(facts_of(&d, &d.join("docs/../src/main.rs")), PLAIN);
    assert_eq!(facts_of(&d, &d.join("docs/./a.md")), PLAIN);
    assert_eq!(
        facts_of(&d, &d.join("../outside.md")),
        Facts::default(),
        "out of the checkout"
    );
    assert_eq!(
        facts_of(&d, &d.join("docs/../../outside.md")),
        Facts::default(),
        "out of the checkout"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-22: a file of the `.git` folder of the checkout is told; a hidden folder whose name only
// starts so is not that folder.
#[test]
fn a_file_of_the_git_folder_is_told() {
    let d = checkout("git-folder");
    write(&d.join(".git/COMMIT_EDITMSG"), "fix\n");
    let in_git = |file: &str| facts_of(&d, &d.join(file)).in_git;
    assert!(in_git(".git/HEAD") && in_git(".git/COMMIT_EDITMSG"));
    assert!(!in_git(".github/ci.yml"));
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-21, TABS-22: a `.git` that is a link is told as what it links to, and the path of a
// submodule in `.gitmodules` counts also in quotes and with a `/` at its end.
#[cfg(unix)]
#[test]
fn a_git_link_and_a_quoted_submodule_path_count() {
    let d = checkout("git-link");
    write(&d.join("elsewhere/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("linked/l.md"), "# L\n");
    unix_fs::symlink(d.join("elsewhere"), d.join("linked/.git")).unwrap();
    write(
        &d.join(".gitmodules"),
        "[submodule \"q\"]\n\tpath = \"vendor/quoted/\"\n",
    );
    write(&d.join("vendor/quoted/.git/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("vendor/quoted/q.rs"), "\n");
    assert_eq!(
        facts_of(&d, &d.join("linked/l.md")),
        nested(Nested::Unlisted),
        "a .git link to a git folder: a clone"
    );
    assert_eq!(
        facts_of(&d, &d.join("vendor/quoted/q.rs")),
        nested(Nested::Listed),
        "a quoted path with a / at its end"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-22: only the ignore files of git count: an `.ignore` file of other tools does not.
#[test]
fn an_ignore_file_that_git_does_not_read_does_not_count() {
    let d = checkout("dot-ignore");
    write(&d.join(".ignore"), "src/\n");
    assert_eq!(facts_of(&d, &d.join("src/main.rs")), PLAIN);
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-22: the answer lists the files of the rules of git that the facts of the files depend on,
// there or not: the `.gitignore` of the checkout and of each folder down to each file,
// `.git/info/exclude` and `.gitmodules`; none for a file outside the checkout.
#[test]
fn the_rule_files_of_the_files_are_listed() {
    let d = checkout("rules");
    let files = [
        d.join("target/debug/build/x/out/gen.rs"),
        d.join("docs/a.md"),
        d.join("../outside.md"),
    ];
    let listed = rules(&d, files.iter(), false);
    let want: Vec<PathBuf> = [
        ".git/info/exclude",
        ".gitignore",
        ".gitmodules",
        "docs/.gitignore",
        "target/.gitignore",
        "target/debug/.gitignore",
        "target/debug/build/.gitignore",
        "target/debug/build/x/.gitignore",
        "target/debug/build/x/out/.gitignore",
    ]
    .iter()
    .map(|p| d.join(p))
    .collect();
    assert_eq!(listed, want);
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-21, TABS-22: in a worktree the exclude file of git is the one of the common git folder.
#[test]
fn the_exclude_file_of_a_worktree_is_the_one_of_its_repository() {
    let d = checkout("rules-worktree");
    write(&d.join(".git/worktrees/3/commondir"), "../..\n");
    write(
        &d.join(".worktrees/3/.git"),
        &format!("gitdir: {}\n", d.join(".git/worktrees/3").display()),
    );
    let wt = d.join(".worktrees/3");
    let listed = rules(&wt, [wt.join("a.md")].iter(), false);
    assert!(listed.contains(&d.join(".git/info/exclude")), "{listed:?}");
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-22: an answer without the global gitignore neither reads it nor lists it.
#[test]
fn an_answer_without_the_global_gitignore_does_not_list_it() {
    let d = checkout("no-global");
    let files = tab_row::Files {
        checkout: d.clone(),
        tabs: vec![("src/main.rs".into(), d.join("src/main.rs"))],
        ..Default::default()
    };
    let tabs_io::News::Whose { rules, .. } = perform(
        0,
        app::Latest::<()>::default().start().0,
        files.clone(),
        false,
    ) else {
        panic!("the facts of the tabs");
    };
    assert_eq!(
        rules,
        [
            d.join(".git/info/exclude"),
            d.join(".gitignore"),
            d.join(".gitmodules"),
            d.join("src/.gitignore")
        ]
    );
    let _ = std_fs::remove_dir_all(&d);
}

// TABS-21, TABS-22, COMP-6: `perform` gives the question of the tabs, a command of the docs group,
// to the look of this module with the global gitignore of the context, and the look answers
// through the docs group.
#[test]
fn perform_gives_the_question_of_the_tabs_to_the_look() {
    let d = checkout("perform");
    let ticket = app::Latest::<()>::default().start().0;
    let files = tab_row::Files {
        checkout: d.clone(),
        tabs: vec![("src/main.rs".into(), d.join("src/main.rs"))],
        ..Default::default()
    };
    let ask = app::Cmd::docs(docs::Cmd::Tabs {
        session: 1,
        ask: tabs_io::Cmd::Whose {
            ticket,
            files: files.clone(),
        },
    });
    let context = runtime_perform::Context {
        global_ignore: false,
        ..Default::default()
    };
    let answers = runtime_perform::perform(ask, &context);
    let whose = tabs_io::News::Whose {
        session: 1,
        ticket,
        files,
        facts: vec![PLAIN],
        rules: rules(&d, [d.join("src/main.rs")].iter(), false),
    };
    assert!(
        matches!(&answers[..], [app::Msg::Docs(docs::News::Tabs(news))] if *news == whose),
        "{answers:?}"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// ADR 0043, COMP-6: the question of the tabs answers with the news of the tabs only.
const _: fn(usize, app::Ticket, tab_row::Files, bool) -> tabs_io::News = perform;
