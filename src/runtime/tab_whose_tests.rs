use super::*;
use crate::core::tabs::whose::Whose;

/// A checkout of this test in a folder of its own, without what an earlier run left: `.gitignore`
/// ignores `target/` and `.worktrees/`, and `docs/.gitignore` ignores `*.tmp`.
fn checkout(name: &str) -> PathBuf {
    let d = crate::test_folder::temp(&format!("zendo-tab-whose-{name}"));
    let _ = std::fs::remove_dir_all(&d);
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

/// Whose `file` is for `checkout`, without the global gitignore of the machine: a test depends on
/// its own files only.
fn whose_of(checkout: &Path, file: &Path) -> Whose {
    whose(checkout, file, false)
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// TABS-22: a file that git ignores is foreign, by the rules of each `.gitignore` above it; a file
// that git does not ignore, also a hidden one, is ours.
#[test]
fn a_file_that_git_ignores_is_foreign() {
    let d = checkout("ignored");
    assert_eq!(whose_of(&d, &d.join("target/debug/build/x/out/gen.rs")), Whose::Foreign, "the output of a build script");
    assert_eq!(whose_of(&d, &d.join("docs/a.tmp")), Whose::Foreign, "the rule of the .gitignore of its folder");
    assert_eq!(whose_of(&d, &d.join("src/main.rs")), Whose::Ours);
    assert_eq!(whose_of(&d, &d.join("docs/a.md")), Whose::Ours);
    assert_eq!(whose_of(&d, &d.join(".github/ci.yml")), Whose::Ours, "a hidden file that git tracks");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: a file of a submodule is foreign: its `.git` file points into `.git/modules/`, or the
// `.gitmodules` of the checkout names its folder.
#[test]
fn a_file_of_a_submodule_is_foreign() {
    let d = checkout("submodule");
    write(&d.join(".git/modules/lib/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("vendor/lib/.git"), "gitdir: ../../.git/modules/lib\n");
    write(&d.join("vendor/lib/src/lib.rs"), "pub fn f() {}\n");
    write(&d.join(".gitmodules"), "[submodule \"old\"]\n\tpath = vendor/old\n\turl = https://example.com/old\n");
    write(&d.join("vendor/old/.git/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("vendor/old/a.rs"), "\n");
    assert_eq!(whose_of(&d, &d.join("vendor/lib/src/lib.rs")), Whose::Foreign, "a .git file into .git/modules");
    assert_eq!(whose_of(&d, &d.join("vendor/old/a.rs")), Whose::Foreign, "a .git folder that .gitmodules names");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-21: a file of another checkout inside the checkout of the session is outside: a worktree,
// whose `.git` file points into `.git/worktrees/`, also where git ignores its folder, and a clone
// of its own; a worktree is no submodule.
#[test]
fn a_file_of_another_checkout_inside_the_checkout_is_outside() {
    let d = checkout("worktree");
    write(&d.join(".git/worktrees/3/commondir"), "../..\n");
    write(&d.join(".worktrees/3/.git"), &format!("gitdir: {}\n", d.join(".git/worktrees/3").display()));
    write(&d.join(".worktrees/3/src/main.rs"), "fn main() {}\n");
    // A worktree whose admin folder is gone still points into `worktrees`.
    write(&d.join("nested/.git"), "gitdir: ../.git/worktrees/nested\n");
    write(&d.join("nested/n.md"), "# N\n");
    write(&d.join("clone/.git/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("clone/c.md"), "# C\n");
    assert_eq!(whose_of(&d, &d.join(".worktrees/3/src/main.rs")), Whose::Outside, "a worktree of another session in an ignored folder");
    assert_eq!(whose_of(&d, &d.join("nested/n.md")), Whose::Outside, "a worktree in a folder of the checkout");
    assert_eq!(whose_of(&d, &d.join("clone/c.md")), Whose::Outside, "a clone that no .gitmodules names");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-6, TABS-21: a file outside the checkout of the session is outside, as the main checkout is
// for a session whose checkout is a worktree in it.
#[test]
fn the_main_checkout_is_outside_the_checkout_of_a_worktree() {
    let d = checkout("main");
    write(&d.join(".git/worktrees/3/commondir"), "../..\n");
    write(&d.join(".worktrees/3/.git"), &format!("gitdir: {}\n", d.join(".git/worktrees/3").display()));
    write(&d.join(".worktrees/3/src/main.rs"), "fn main() {}\n");
    let session = d.join(".worktrees/3");
    assert_eq!(whose_of(&session, &d.join("src/main.rs")), Whose::Outside);
    assert_eq!(whose_of(&session, &session.join("src/main.rs")), Whose::Ours, "its own file");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: a file that is not there tells nothing: its tab keeps the plain colors.
#[test]
fn a_file_that_is_not_there_is_ours() {
    let d = checkout("missing");
    assert_eq!(whose_of(&d, &d.join("docs/gone.md")), Whose::Ours);
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-21, TABS-22, TICKET-4: the answer names the session, the ticket and the files of the
// question, with whose each file is in their order.
#[test]
fn the_answer_returns_the_question() {
    let d = checkout("answer");
    let ticket = crate::core::app::Latest::<()>::default().start().0;
    let files = crate::core::tabs::whose::Files { checkout: d.clone(), tabs: vec![("src/main.rs".into(), d.join("src/main.rs")), ("target/debug/build/x/out/gen.rs".into(), d.join("target/debug/build/x/out/gen.rs"))], ..Default::default() };
    let msg = perform(2, ticket, files.clone(), false);
    let crate::core::app::Msg::TabsWhose { session, ticket: told, files: named, whose, rules } = msg else { panic!("{msg:?}") };
    assert!(rules.contains(&d.join(".gitignore")) && rules.contains(&d.join("src/.gitignore")), "the rule files: {rules:?}");
    assert_eq!((session, told, named, whose), (2, ticket, files, vec![Whose::Ours, Whose::Foreign]));
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-6, TABS-21, TABS-22: a path through `..` is whose its file is: the folder that it names, not
// the letters of the path.
#[test]
fn a_path_through_dot_dot_is_whose_its_file_is() {
    let d = checkout("dot-dot");
    assert_eq!(whose_of(&d, &d.join("docs/../target/debug/build/x/out/gen.rs")), Whose::Foreign);
    assert_eq!(whose_of(&d, &d.join("docs/../src/main.rs")), Whose::Ours);
    assert_eq!(whose_of(&d, &d.join("docs/./a.md")), Whose::Ours);
    assert_eq!(whose_of(&d, &d.join("../outside.md")), Whose::Outside, "out of the checkout");
    assert_eq!(whose_of(&d, &d.join("docs/../../outside.md")), Whose::Outside, "out of the checkout");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: a file of the `.git` folder of the checkout is no file of the checkout: foreign.
#[test]
fn a_file_of_the_git_folder_is_foreign() {
    let d = checkout("git-folder");
    write(&d.join(".git/COMMIT_EDITMSG"), "fix\n");
    assert_eq!(whose_of(&d, &d.join(".git/HEAD")), Whose::Foreign);
    assert_eq!(whose_of(&d, &d.join(".git/COMMIT_EDITMSG")), Whose::Foreign);
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-21, TABS-22: a `.git` that is a link counts as what it links to, and the path of a
// submodule in `.gitmodules` counts also in quotes and with a `/` at its end.
#[cfg(unix)]
#[test]
fn a_git_link_and_a_quoted_submodule_path_count() {
    let d = checkout("git-link");
    write(&d.join("elsewhere/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("linked/l.md"), "# L\n");
    std::os::unix::fs::symlink(d.join("elsewhere"), d.join("linked/.git")).unwrap();
    write(&d.join(".gitmodules"), "[submodule \"q\"]\n\tpath = \"vendor/quoted/\"\n");
    write(&d.join("vendor/quoted/.git/HEAD"), "ref: refs/heads/main\n");
    write(&d.join("vendor/quoted/q.rs"), "\n");
    assert_eq!(whose_of(&d, &d.join("linked/l.md")), Whose::Outside, "a .git link to a git folder: a clone");
    assert_eq!(whose_of(&d, &d.join("vendor/quoted/q.rs")), Whose::Foreign, "a quoted path with a / at its end");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: only the ignore files of git count: an `.ignore` file of other tools does not.
#[test]
fn an_ignore_file_that_git_does_not_read_does_not_count() {
    let d = checkout("dot-ignore");
    write(&d.join(".ignore"), "src/\n");
    assert_eq!(whose_of(&d, &d.join("src/main.rs")), Whose::Ours);
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: the answer lists the files of the rules of git that the class of the files depends on,
// there or not: the `.gitignore` of the checkout and of each folder down to each file,
// `.git/info/exclude` and `.gitmodules`; none for a file outside the checkout.
#[test]
fn the_rule_files_of_the_files_are_listed() {
    let d = checkout("rules");
    let files = [d.join("target/debug/build/x/out/gen.rs"), d.join("docs/a.md"), d.join("../outside.md")];
    let listed = rules(&d, files.iter(), false);
    let want: Vec<PathBuf> = [".git/info/exclude", ".gitignore", ".gitmodules", "docs/.gitignore", "target/.gitignore", "target/debug/.gitignore", "target/debug/build/.gitignore", "target/debug/build/x/.gitignore", "target/debug/build/x/out/.gitignore"].iter().map(|p| d.join(p)).collect();
    assert_eq!(listed, want);
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-21, TABS-22: in a worktree the exclude file of git is the one of the common git folder.
#[test]
fn the_exclude_file_of_a_worktree_is_the_one_of_its_repository() {
    let d = checkout("rules-worktree");
    write(&d.join(".git/worktrees/3/commondir"), "../..\n");
    write(&d.join(".worktrees/3/.git"), &format!("gitdir: {}\n", d.join(".git/worktrees/3").display()));
    let wt = d.join(".worktrees/3");
    let listed = rules(&wt, [wt.join("a.md")].iter(), false);
    assert!(listed.contains(&d.join(".git/info/exclude")), "{listed:?}");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: an answer without the global gitignore neither reads it nor lists it.
#[test]
fn an_answer_without_the_global_gitignore_does_not_list_it() {
    let d = checkout("no-global");
    let files = crate::core::tabs::whose::Files { checkout: d.clone(), tabs: vec![("src/main.rs".into(), d.join("src/main.rs"))], ..Default::default() };
    let crate::core::app::Msg::TabsWhose { rules, .. } = perform(0, crate::core::app::Latest::<()>::default().start().0, files.clone(), false) else { panic!() };
    assert_eq!(rules, [d.join(".git/info/exclude"), d.join(".gitignore"), d.join(".gitmodules"), d.join("src/.gitignore")]);
    let _ = std::fs::remove_dir_all(&d);
}
