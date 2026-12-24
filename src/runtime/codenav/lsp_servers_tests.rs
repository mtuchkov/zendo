//! The look for the languages of a checkout (LSP-2, LSP-3, LSP-8).
use super::{Looked, LspCmd, News, Path, PathBuf, Run, Servers, look, perform};
use crate::core::codenav::lsp::Key;
use crate::core::shared::lsp;
use crate::core::shared::lsp::Language;
use crate::core::shared::lsp::client;
use crate::runtime::platform::sink::Sink;
use std::fs as std_fs;
use std::os::unix::fs as unix_fs;
use zendo_test_support::test_folder;

fn rust(on: &[&Path], off: &[&Path]) -> Language {
    let list = |l: &[&Path]| l.iter().map(|p| p.display().to_string()).collect();
    Language {
        name: "rust".into(),
        command: vec!["rust-analyzer".into()],
        extensions: vec!["rs".into()],
        detect: vec!["Cargo.toml".into()],
        on: list(on),
        off: list(off),
        ..Default::default()
    }
}

// LSP-2, LSP-8, CORE-3: the look gives the facts of the disk that the choice needs: the real
// folder of the main checkout, the lists of each language as real folders, also through a link,
// and the languages that the checkout has; nothing outside a repository. It makes no choice.
#[test]
fn the_look_gives_the_facts_of_the_choice() {
    let dir = test_folder::temp("zendo-lsp-look");
    let _ = std_fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    for d in [".git/objects", ".git/refs"] {
        std_fs::create_dir_all(repo.join(d)).unwrap();
    }
    std_fs::write(repo.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    unix_fs::symlink(&repo, dir.join("link")).unwrap();
    let real = std_fs::canonicalize(&repo).unwrap();
    let listed =
        |on: Vec<PathBuf>, off: Vec<PathBuf>| vec![("rust".to_string(), lsp::Listed { on, off })];
    let none = look(&repo, &[rust(&[&dir.join("link")], &[&repo])]);
    assert_eq!(
        none,
        Looked {
            main: Some(real.clone()),
            listed: listed(vec![real.clone()], vec![real.clone()]),
            has: Vec::new()
        },
        "no Cargo.toml; both lists as they are"
    );
    std_fs::write(repo.join("Cargo.toml"), "[package]\n").unwrap();
    assert_eq!(
        look(&repo, &[rust(&[], &[])]),
        Looked {
            main: Some(real.clone()),
            listed: listed(Vec::new(), Vec::new()),
            has: vec!["rust".into()]
        },
        "found, not asked"
    );
    assert_eq!(
        look(&dir, &[rust(&[&dir], &[])]),
        Looked::default(),
        "no repository"
    );
}

// LSP-15: the free memory comes from `MemAvailable`, in kB; a text without it tells nothing.
#[test]
fn the_free_memory_is_mem_available() {
    let text =
        "MemTotal:       65536000 kB\nMemFree:         1024000 kB\nMemAvailable:    8388608 kB\n";
    assert_eq!(super::mem_available(text), Some(8 << 30));
    assert_eq!(super::mem_available("MemTotal: 1 kB\n"), None);
    assert_eq!(super::mem_available("MemAvailable: lots kB\n"), None);
}

// LSP-15: in a cgroup with a memory limit, the room left in the limit counts; `max` is no limit.
#[test]
fn the_room_of_the_cgroup_counts() {
    assert_eq!(
        super::cgroup_dir("0::/user.slice/zendo.scope\n"),
        Some("/user.slice/zendo.scope")
    );
    assert_eq!(
        super::cgroup_dir("12:memory:/x\n"),
        None,
        "cgroup v1 has no line 0::"
    );
    assert_eq!(
        super::cgroup_room("4294967296\n", "1073741824\n", 0),
        Some(3 << 30)
    );
    assert_eq!(
        super::cgroup_room("4294967296\n", "1073741824\n", 1 << 29),
        Some((3 << 30) + (1 << 29)),
        "the page cache can be freed"
    );
    assert_eq!(super::cgroup_room("max\n", "1073741824\n", 0), None);
    assert_eq!(super::cgroup_room("100\n", "200\n", 0), Some(0));
    assert_eq!(
        super::inactive_file("anon 5\ninactive_file 536870912\nactive_file 7\n"),
        Some(1 << 29)
    );
    assert_eq!(super::inactive_file("anon 5\n"), None);
}

// LSP-2, LSP-15, COMP-6, ADR 0043: the look and the free memory answer with the news of the
// servers, with no wrap of the root; a command for a server has no answer here.
#[test]
fn a_command_of_the_servers_answers_their_news() {
    let dir = test_folder::temp("zendo-lsp-perform");
    let _ = std_fs::remove_dir_all(&dir);
    std_fs::create_dir_all(&dir).unwrap();
    let found = perform(LspCmd::Look {
        checkout: dir.clone(),
        langs: Vec::new(),
    });
    assert_eq!(
        found,
        Some(News::Found {
            checkout: dir.clone(),
            looked: Looked::default()
        }),
        "no repository"
    );
    assert!(matches!(perform(LspCmd::Memory), Some(News::Memory(_))));
    let run = Run {
        key: Key {
            checkout: dir.clone(),
            language: "rust".into(),
        },
        start: 1,
    };
    assert_eq!(
        perform(LspCmd::Send(run, client::Cmd::Stop)),
        None,
        "the service sends it to the server"
    );
    let _ = std_fs::remove_dir_all(&dir);
}

// ADR 0043, COMP-6: a command of the servers answers with the news of the servers only.
const _: fn(LspCmd) -> Option<News> = perform;

// ADR 0043, COMP-6: the events of the servers go through the sink of the news of the servers.
const _: fn(Sink<News>) -> Servers = Servers::new;
