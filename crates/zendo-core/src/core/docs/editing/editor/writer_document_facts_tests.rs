//! The answers of the editor about the document of its read view, without an app (COMP-2, COMP-4).
use crate::core::docs::editing::editor::{self, DocumentChange, Pass, Writer};
use crate::core::times;
use crate::text::markdown;
use std::path::Path;

/// A writer whose read view has the document `path` with the lines `lines`.
fn writer_on(path: &str, lines: &[&str]) -> Writer {
    let mut w = Writer::default();
    let src = lines
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: path.into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        times::now(),
    );
    w
}

// COMP-2, DOC-3, ASYNC-4: the editor asks for the highlight of the runs of code of the window of
// its document, and for none in a document with no code.
#[test]
fn the_editor_asks_for_the_code_of_its_window() {
    let code = writer_on("/r/a.md", &["# A", "", "```rust", "fn main() {}", "```"]);
    let asked = code.highlight_asks_in(Pass::Front, 10);
    assert_eq!(asked.len(), 1, "one run of code");
    assert_eq!(asked[0].lang, "rust");
    let prose = writer_on("/r/b.md", &["# B", "", "text"]);
    assert!(prose.highlight_asks_in(Pass::Screen, 10).is_empty());
    assert!(
        Writer::default()
            .highlight_asks_in(Pass::Front, 10)
            .is_empty()
    );
}

// COMP-2, LINK-5: the run of a line of a code file is an answer only for that file with that text
// at that line.
#[test]
fn the_editor_tells_the_run_of_a_line_of_its_code_file() {
    let w = writer_on("/r/a.rs", &["fn main() {", "    let x = 1;", "}"]);
    let path = Path::new("/r/a.rs");
    let run = w
        .code_line_run((path, 1), "    let x = 1;")
        .expect("the run of the line");
    assert_eq!(
        (run.lang.as_str(), run.line),
        ("rs", 1),
        "the language of the extension"
    );
    assert!(!run.hashes.is_empty());
    assert_eq!(w.code_line_run((path, 1), "other text"), None);
    assert_eq!(
        w.code_line_run((Path::new("/r/b.rs"), 1), "    let x = 1;"),
        None
    );
    let md = writer_on("/r/a.md", &["text"]);
    assert_eq!(md.code_line_run((Path::new("/r/a.md"), 0), "text"), None);
}
