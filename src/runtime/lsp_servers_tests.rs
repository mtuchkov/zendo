//! The look for the languages of a checkout (LSP-2, LSP-3, LSP-8).
use super::*;

fn rust(on: &[&Path], off: &[&Path]) -> crate::lsp::Language {
    let list = |l: &[&Path]| l.iter().map(|p| p.display().to_string()).collect();
    crate::lsp::Language {
        name: "rust".into(),
        command: vec!["rust-analyzer".into()],
        extensions: vec!["rs".into()],
        detect: vec!["Cargo.toml".into()],
        on: list(on),
        off: list(off),
        ..Default::default()
    }
}

// LSP-3, LSP-8: the look gives a language only where its choice is on for the main checkout, and
// where the checkout has its file.
#[test]
fn the_look_gives_the_languages_that_are_on_and_found() {
    let dir = crate::test_folder::temp("zendo-lsp-look");
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    for d in [".git/objects", ".git/refs"] {
        std::fs::create_dir_all(repo.join(d)).unwrap();
    }
    std::fs::write(repo.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    assert!(look(&repo, &[rust(&[&repo], &[])]).is_empty(), "no Cargo.toml");
    std::fs::write(repo.join("Cargo.toml"), "[package]\n").unwrap();
    assert_eq!(look(&repo, &[rust(&[&repo], &[])]), ["rust"]);
    assert!(look(&repo, &[rust(&[], &[])]).is_empty(), "not asked");
    assert!(look(&repo, &[rust(&[&repo], &[&repo])]).is_empty(), "off");
    assert!(look(&dir, &[rust(&[&dir], &[])]).is_empty(), "no repository");
}

// LSP-15: the free memory comes from `MemAvailable`, in kB; a text without it tells nothing.
#[test]
fn the_free_memory_is_mem_available() {
    let text = "MemTotal:       65536000 kB\nMemFree:         1024000 kB\nMemAvailable:    8388608 kB\n";
    assert_eq!(super::mem_available(text), Some(8 << 30));
    assert_eq!(super::mem_available("MemTotal: 1 kB\n"), None);
    assert_eq!(super::mem_available("MemAvailable: lots kB\n"), None);
}

// LSP-15: in a cgroup with a memory limit, the room left in the limit counts; `max` is no limit.
#[test]
fn the_room_of_the_cgroup_counts() {
    assert_eq!(super::cgroup_dir("0::/user.slice/zendo.scope\n"), Some("/user.slice/zendo.scope"));
    assert_eq!(super::cgroup_dir("12:memory:/x\n"), None, "cgroup v1 has no line 0::");
    assert_eq!(super::cgroup_room("4294967296\n", "1073741824\n", 0), Some(3 << 30));
    assert_eq!(super::cgroup_room("4294967296\n", "1073741824\n", 1 << 29), Some((3 << 30) + (1 << 29)), "the page cache can be freed");
    assert_eq!(super::cgroup_room("max\n", "1073741824\n", 0), None);
    assert_eq!(super::cgroup_room("100\n", "200\n", 0), Some(0));
    assert_eq!(super::inactive_file("anon 5\ninactive_file 536870912\nactive_file 7\n"), Some(1 << 29));
    assert_eq!(super::inactive_file("anon 5\n"), None);
}
