//! Find: code and the rules of the modes (docs/zendo/find-code.md): the search in the text of code
//! files. The search in the text runs on a worker: `settle_find` waits for it.

use crate::common;
use common::{app, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::Path;
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::core::docs::find::FindMode;
use zendo::runtime::platform::Driver as App;

/// A syntax plugin for the files `*.proto` and `*.pb.txt`.
const PROTO_SYNTAX: &str = "%YAML 1.2\n---\nname: Proto Test\nfile_extensions: [proto, pb.txt]\nscope: source.proto-test\ncontexts:\n  main:\n    - match: '\\bmessage\\b'\n      scope: keyword.proto-test\n";

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn listed(a: &App, root: &Path) -> Vec<String> {
    query::docs(a)
        .find_view()
        .rows
        .iter()
        .map(|i| i.path.strip_prefix(root).unwrap().display().to_string())
        .collect()
}

/// Replace the query with `q` and wait for the search.
fn query(a: &mut App, q: &str) {
    while !query::docs(a).find_view().query.is_empty() {
        key(a, KeyCode::Backspace);
    }
    typ(a, q);
    a.settle_find();
}

// FIND-49, FIND-50: Code mode searches by text each file whose syntax zendo knows, with a plugin of
// the folder `syntaxes` beside the config, by the whole name or the longest end of the name; other
// text files by path and for an ID only; the recent ones for an empty query.
#[tokio::test]
async fn code_mode_finds_the_text_of_a_plugin_syntax() {
    let text = "zebra and REQ-1 here\n";
    let root = repo(
        "find-code-plugin",
        &[
            ("src/a.proto", text),
            ("src/b.pb.txt", text),
            ("src/c.txt", text),
            ("src/d.rs", text),
            ("src/Makefile", text),
            ("docs/x.md", "# X\n"),
            ("syntaxes/proto.sublime-syntax", PROTO_SYNTAX),
        ],
    );
    let mut a = app(&root);
    for f in ["docs/x.md", "src/d.rs", "src/c.txt"] {
        a.focus_on(Focus::Note);
        a.open_file(root.join(f));
        a.tick();
    }
    alt(&mut a, '/');
    while query::docs(&a).find_view().mode != FindMode::Code {
        key(&mut a, KeyCode::Tab);
    }
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        ["src/d.rs"],
        "the recent code files for an empty query, not x.md, not the open c.txt"
    );
    query(&mut a, "zebra");
    assert_eq!(
        listed(&a, &root),
        ["src/Makefile", "src/a.proto", "src/b.pb.txt", "src/d.rs"],
        "the code files by text, not c.txt"
    );
    query(&mut a, "c.txt");
    assert_eq!(
        listed(&a, &root),
        ["src/c.txt"],
        "a text file that is not code by path"
    );
    query(&mut a, "#REQ-1");
    assert_eq!(
        listed(&a, &root),
        [
            "src/Makefile",
            "src/a.proto",
            "src/b.pb.txt",
            "src/c.txt",
            "src/d.rs"
        ],
        "an ID in every text file of Code"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-20, FIND-53: a query with `⏎` finds the lines one after another in a code file too.
#[tokio::test]
async fn a_query_across_lines_finds_code() {
    let root = repo(
        "find-code-lines",
        &[
            ("src/a.rs", "fn alpha() {}\nfn beta() {}\n"),
            ("src/b.rs", "fn alpha() {}\nfn other() {}\nfn beta() {}\n"),
        ],
    );
    let mut a = app(&root);
    alt(&mut a, '/');
    while query::docs(&a).find_view().mode != FindMode::Code {
        key(&mut a, KeyCode::Tab);
    }
    query(&mut a, "fn alpha() {}⏎fn beta() {}");
    assert_eq!(
        listed(&a, &root),
        ["src/a.rs"],
        "the lines one after another, not in b.rs"
    );
    assert_eq!(
        query::docs(&a).find_view().rows[0]
            .snippets
            .first()
            .map(|s| s.line),
        Some(0),
        "the first line, counted from 0"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-20: a query across lines is text also when it starts with `?`: rank lists the files with the
// lines, as dir does.
#[tokio::test]
async fn a_query_across_lines_that_starts_with_a_question_mark_is_text() {
    let root = repo(
        "find-code-lines-question",
        &[
            ("docs/q.md", "# Q\n\n?zebra\nx\n"),
            ("docs/r.md", "# R\n\n?zebra\ny\n"),
        ],
    );
    let mut a = app(&root);
    alt(&mut a, '/');
    query(&mut a, "?zebra⏎x");
    assert_eq!(
        listed(&a, &root),
        ["docs/q.md"],
        "the lines one after another, not a question to the agent"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-57: the panel reads the syntax plugins again at each open, so a new plugin counts at the
// next open.
#[tokio::test]
async fn a_new_plugin_counts_at_the_next_open() {
    let root = repo("find-code-new-plugin", &[("src/a.proto", "zebra\n")]);
    let mut a = app(&root);
    alt(&mut a, '/');
    while query::docs(&a).find_view().mode != FindMode::Code {
        key(&mut a, KeyCode::Tab);
    }
    query(&mut a, "zebra");
    assert!(listed(&a, &root).is_empty(), "no syntax knows proto yet");
    key(&mut a, KeyCode::Esc);
    fs::create_dir_all(root.join("syntaxes")).unwrap();
    fs::write(root.join("syntaxes/proto.sublime-syntax"), PROTO_SYNTAX).unwrap();
    alt(&mut a, '/');
    while query::docs(&a).find_view().mode != FindMode::Code {
        key(&mut a, KeyCode::Tab);
    }
    query(&mut a, "zebra");
    assert_eq!(
        listed(&a, &root),
        ["src/a.proto"],
        "the plugin counts at the next open"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-49: a line of code shows as it is, also a first line that starts with `# `, and a file of
// code in the notes folder is code.
#[tokio::test]
async fn a_line_of_code_shows_as_it_is() {
    let root = repo(
        "find-code-lines-as-is",
        &[
            ("src/a.py", "# zebra here\n"),
            ("src/b.rs", "#[derive(Zebra)]\n"),
            ("docs/notes/run.sh", "echo zebra\n"),
        ],
    );
    let mut a = app(&root);
    alt(&mut a, '/');
    while query::docs(&a).find_view().mode != FindMode::Code {
        key(&mut a, KeyCode::Tab);
    }
    query(&mut a, "zebra");
    let rows: Vec<(String, Vec<String>)> = query::docs(&a)
        .find_view()
        .rows
        .iter()
        .map(|i| {
            (
                i.path.strip_prefix(&root).unwrap().display().to_string(),
                i.snippets.iter().map(|s| s.text.to_string()).collect(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "docs/notes/run.sh".to_string(),
                vec!["echo zebra".to_string()]
            ),
            ("src/a.py".into(), vec!["# zebra here".into()]),
            ("src/b.rs".into(), vec!["#[derive(Zebra)]".into()])
        ]
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-20: a query across lines finds a line of code that aligns with more white space than the
// query has.
#[tokio::test]
async fn a_query_across_lines_finds_aligned_code() {
    let root = repo(
        "find-code-aligned",
        &[("src/a.rs", "let x  = 1;\nlet y = 2;\n")],
    );
    let mut a = app(&root);
    alt(&mut a, '/');
    while query::docs(&a).find_view().mode != FindMode::Code {
        key(&mut a, KeyCode::Tab);
    }
    query(&mut a, "let x = 1;⏎let y = 2;");
    assert_eq!(listed(&a, &root), ["src/a.rs"]);
    let snippet = query::docs(&a).find_view().rows[0].snippets[0];
    assert_eq!(
        (snippet.text, snippet.hits),
        ("let x  = 1;", &[(0, 11)][..]),
        "the aligned line is marked"
    );
    query(&mut a, "10. let x = 1;⏎let y = 2;");
    assert_eq!(
        listed(&a, &root),
        ["src/a.rs"],
        "the number of a list item is no word of the line"
    );
    let _ = fs::remove_dir_all(&root);
}
