use super::{Bases, Opening, Path, PathBuf, find_file, resolve};
use crate::text::link_ref::links_at;
use std::fs as std_fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use zendo_test_support::test_folder;

/// A folder of this test, without what an earlier run left.
fn scratch(name: &str) -> PathBuf {
    let d = test_folder::temp(&format!("zendo-link-find-{name}"));
    std_fs::create_dir_all(d.join("src")).unwrap();
    std_fs::create_dir_all(d.join("notes")).unwrap();
    std_fs::write(d.join("src/a.rs"), "fn a() {}\n").unwrap();
    std_fs::write(
        d.join("src/doc.md"),
        "# Doc\n\n## The plan: step 2\n\n```\n# Not a heading\n```\n\n## Not a heading\n",
    )
    .unwrap();
    std_fs::write(d.join("notes/2026-12-01-my-note.md"), "# My note\n").unwrap();
    d
}

fn open(d: &Path, text: &str, col: usize) -> Option<Opening> {
    let doc = d.join("src/doc.md");
    resolve(
        &links_at(text, col),
        &Bases {
            dirs: &[d.to_path_buf()],
            notes: &d.join("notes"),
            home: Some(&d.join("home")),
            doc: Some(&doc),
        },
    )
}

#[test]
fn a_path_counts_only_when_its_file_exists() {
    // LINK-3
    let d = scratch("exists");
    let t = "see src/a.rs:3 and src/b.rs:4";
    assert_eq!(
        open(&d, t, 6),
        Some(Opening::File(d.join("src/a.rs"), Some(3)))
    );
    assert_eq!(open(&d, t, 21), None);
}

#[test]
fn the_longest_form_that_exists_wins() {
    // LINK-3
    let d = scratch("longest");
    assert_eq!(
        open(&d, "in src/a.rs.", 5),
        Some(Opening::File(d.join("src/a.rs"), None))
    );
}

#[test]
fn a_relative_path_is_looked_for_in_each_base_in_order() {
    // LINK-7
    let d = scratch("bases");
    let doc_dir = d.join("src");
    let found = links_at("a.rs:2", 1);
    let got = resolve(
        &found,
        &Bases {
            dirs: &[doc_dir.clone(), d.clone()],
            notes: &d.join("notes"),
            home: None,
            doc: None,
        },
    );
    assert_eq!(got, Some(Opening::File(doc_dir.join("a.rs"), Some(2))));
}

#[test]
fn a_note_link_finds_the_note_whose_name_ends_with_it() {
    // NOTE-11, LINK-2
    let d = scratch("note");
    assert_eq!(
        open(&d, "[[my-note]]", 3),
        Some(Opening::File(d.join("notes/2026-12-01-my-note.md"), None))
    );
}

#[test]
fn a_note_link_does_not_open_a_backup_of_zendo() {
    // NOTE-11, WRITE-24 (S73-4): a backup `name.md~~` with no note is no note of the link.
    let d = scratch("note-backup");
    let _ = std_fs::remove_file(d.join("notes/2026-12-02-gone.md"));
    std_fs::write(d.join("notes/2026-12-02-gone.md~~"), "# Gone\n").unwrap();
    assert_eq!(
        open(&d, "[[gone]]", 3),
        Some(Opening::Missing("[[gone]]".into()))
    );
}

#[test]
fn a_missing_target_of_an_explicit_link_is_said() {
    // LINK-11
    let d = scratch("missing");
    assert_eq!(
        open(&d, "[[nobody]]", 3),
        Some(Opening::Missing("[[nobody]]".into()))
    );
    assert_eq!(
        open(&d, "[x](docs/none.md)", 1),
        Some(Opening::Missing("docs/none.md".into()))
    );
}

#[test]
fn a_web_address_opens_as_it_is() {
    // LINK-4
    let d = scratch("url");
    assert_eq!(
        open(&d, "see https://example.com/x.", 8),
        Some(Opening::Url("https://example.com/x".into()))
    );
}

#[test]
fn a_path_from_home_is_looked_for_in_home() {
    // LINK-5
    let d = scratch("home");
    std_fs::create_dir_all(d.join("home/n")).unwrap();
    std_fs::write(d.join("home/n/a.md"), "x\n").unwrap();
    assert_eq!(
        open(&d, "~/n/a.md:3", 2),
        Some(Opening::File(d.join("home/n/a.md"), Some(3)))
    );
}

#[test]
fn a_folder_is_no_link() {
    // LINK-3: a link opens a file.
    let d = scratch("folder");
    assert_eq!(open(&d, "src/", 1), None);
}

#[test]
fn a_heading_link_gives_the_line_of_the_heading() {
    // JUMP-3: in the same document and in another one; a `#` line in a code block is no heading.
    let d = scratch("heading");
    assert_eq!(
        open(&d, "[x](#the-plan-step-2)", 1),
        Some(Opening::File(d.join("src/doc.md"), Some(3)))
    );
    assert_eq!(
        open(&d, "[x](src/doc.md#not-a-heading)", 1),
        Some(Opening::File(d.join("src/doc.md"), Some(9)))
    );
    assert_eq!(
        open(&d, "[x](#nothing)", 1),
        Some(Opening::Missing("#nothing".into()))
    );
}

#[test]
fn a_heading_is_found_as_github_finds_it() {
    // JUMP-3: a closing `##`, a `~~~` fence, front matter, a second heading of the same name
    // (`-1`), a `%20` in the slug; a `#` comment of a file that is no markdown is no heading.
    let d = scratch("github");
    let md = "---\n# not: heading\n---\n# Doc\n\n## Same ##\n\n~~~\n# no\n~~~\n\n## Same\n\n## Two words\n";
    std_fs::write(d.join("src/g.md"), md).unwrap();
    std_fs::write(d.join("src/c.toml"), "# Same\nx = 1\n").unwrap();
    let at = |t: &str| open(&d, t, 1);
    let file = |l| Some(Opening::File(d.join("src/g.md"), Some(l)));
    assert_eq!(at("[x](src/g.md#same)"), file(6));
    assert_eq!(at("[x](src/g.md#same-1)"), file(12));
    assert_eq!(
        at("[x](src/g.md#two%20words)"),
        None.or(at("[x](src/g.md#two-words)"))
    );
    assert_eq!(at("[x](src/g.md#two-words)"), file(14));
    assert_eq!(
        at("[x](src/g.md#not-heading)"),
        Some(Opening::Missing("src/g.md#not-heading".into()))
    );
    assert_eq!(
        at("[x](src/c.toml#same)"),
        Some(Opening::Missing("src/c.toml#same".into()))
    );
}

// LINK-2, TABS-6: a path through `..` names the file that the disk resolves, also through a linked
// folder: the real file, in the spelling of its base where a base holds it, else its real path.
#[cfg(unix)]
#[test]
fn a_path_through_a_linked_folder_and_dot_dot_names_the_real_file() {
    let d = test_folder::temp("zendo-link-find-linked");
    let _ = std_fs::remove_dir_all(&d);
    let root = d.join("repo");
    for (p, text) in [
        ("repo/docs/x.md", "# Decoy\n"),
        ("repo/deep/x.md", "# Deep\n"),
        ("other/x.md", "# Other\n"),
    ] {
        std_fs::create_dir_all(d.join(p).parent().unwrap()).unwrap();
        std_fs::write(d.join(p), text).unwrap();
    }
    std_fs::create_dir_all(d.join("repo/deep/sub")).unwrap();
    std_fs::create_dir_all(d.join("other/sub")).unwrap();
    unix_fs::symlink(d.join("other/sub"), root.join("docs/out")).unwrap();
    unix_fs::symlink(root.join("deep/sub"), root.join("docs/in")).unwrap();
    let bases = [root.join("docs"), root.clone()];
    assert_eq!(
        find_file("out/../x.md", &bases, None),
        Some(std_fs::canonicalize(d.join("other/x.md")).unwrap()),
        "out of the repository"
    );
    assert_eq!(
        find_file("in/../x.md", &bases, None),
        Some(root.join("deep/x.md")),
        "in the repository, in its spelling"
    );
    assert_eq!(
        find_file("../docs/x.md", &bases, None),
        Some(root.join("docs/x.md")),
        "with no link"
    );
    let _ = std_fs::remove_dir_all(&d);
}
