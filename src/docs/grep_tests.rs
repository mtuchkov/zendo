use super::*;
use std::time::Duration;

/// A folder of its own for each test, with the given files.
fn dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-grep-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    for (p, text) in files {
        let p = d.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    d
}

fn paths(hits: &[Hit], root: &Path) -> Vec<String> {
    hits.iter().map(|h| h.path.strip_prefix(root).unwrap().display().to_string()).collect()
}

fn run(root: &Path, ask: &Ask) -> Vec<Hit> {
    let mut hits = search(&walk(&[root.to_path_buf()]), ask, &TextFiles::default(), &|| false).expect("not stopped");
    hits.sort_by(|a, b| a.path.cmp(&b.path));
    hits
}

// FIND-37: the text of markdown files, without regard to letter case, also outside ASCII; code is
// not searched for plain text.
#[test]
fn text_is_found_in_markdown_without_regard_to_case() {
    let root = dir("text", &[("docs/a.md", "# A\n\nThe Конфиг is here.\nконфиг again.\n"), ("src/a.rs", "// конфиг\n"), ("docs/b.md", "# B\n\nnothing\n")]);
    let hits = run(&root, &Ask::Text { query: "КОНФИГ".into(), regex: false });
    assert_eq!(paths(&hits, &root), vec!["docs/a.md"]);
    assert_eq!(hits[0].count, 2);
    assert_eq!(hits[0].snippets.iter().map(|s| s.line).collect::<Vec<_>>(), vec![2, 3], "0-based lines");
    assert_eq!(hits[0].snippets[0].text, "The Конфиг is here.");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-45: a regular expression, without regard to letter case.
#[test]
fn a_regex_finds_text() {
    let root = dir("regex", &[("docs/a.md", "# A\n\nRetry after 30 s\n"), ("docs/b.md", "# B\n\nretry later\n")]);
    let hits = run(&root, &Ask::Text { query: "retry.*[0-9]+ s".into(), regex: true });
    assert_eq!(paths(&hits, &root), vec!["docs/a.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-32: an ID that starts with the word, as a whole ID, in markdown and in code; the whole ID
// marks the file as exact.
#[test]
fn an_id_is_found_by_its_start_in_docs_and_code() {
    let root = dir("id", &[("src/find.rs", "// (FIND-9, FIND-19)\n"), ("src/other.rs", "// FIND-19\n"), ("src/x.rs", "// XFIND-9 aFIND-9\n"), ("docs/find.md", "| FIND-9 | a row |\n")]);
    let id = |w: &str| Ask::Id { word: w.into(), patterns: vec![regex::Regex::new(DEFAULT_ID).unwrap()] };
    let hits = run(&root, &id("FIND-9"));
    assert_eq!(paths(&hits, &root), vec!["docs/find.md", "src/find.rs"], "not FIND-19 alone, not XFIND-9");
    assert!(hits.iter().all(|h| h.exact));
    let hits = run(&root, &id("find-1"));
    assert_eq!(paths(&hits, &root), vec!["src/find.rs", "src/other.rs"]);
    assert!(hits.iter().all(|h| !h.exact), "FIND-19 is not FIND-1");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-34: an ID of any of the tag patterns.
#[test]
fn an_id_of_any_pattern_is_found() {
    let root = dir("id-patterns", &[("src/a.rs", "// REQ_7\n"), ("src/b.rs", "// ADR-0011\n")]);
    let patterns = ["REQ_[0-9]+", "ADR-[0-9]{4}"].map(|p| regex::Regex::new(p).unwrap()).to_vec();
    let hits = run(&root, &Ask::Id { word: "ADR-0011".into(), patterns: patterns.clone() });
    assert_eq!(paths(&hits, &root), vec!["src/b.rs"]);
    let hits = run(&root, &Ask::Id { word: "REQ_7".into(), patterns });
    assert_eq!(paths(&hits, &root), vec!["src/a.rs"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-33: a tag that starts with the word, outside headings; code has no tags.
#[test]
fn a_tag_is_found_by_its_start() {
    let root = dir("tag", &[("docs/a.md", "# A\n\nSome #todo here.\n"), ("docs/b.md", "# todo list\n\nnone\n"), ("src/a.rs", "// #todo\n")]);
    let hits = run(&root, &Ask::Tag("to".into()));
    assert_eq!(paths(&hits, &root), vec!["docs/a.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-40: a search stops when it is old.
#[test]
fn a_stopped_search_gives_nothing() {
    let root = dir("stop", &[("docs/a.md", "# A\n\nx\n")]);
    assert!(search(&walk(std::slice::from_ref(&root)), &Ask::Text { query: "x".into(), regex: false }, &TextFiles::default(), &|| true).is_none());
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-36, FIND-40: the worker answers off the caller's thread; a newer query drops the older one.
#[test]
fn the_worker_answers_the_last_query_only() {
    let root = dir("worker", &[("docs/a.md", "# A\n\nalpha\n"), ("docs/b.md", "# B\n\nbeta\n")]);
    let w = Worker::start(Default::default(), walk);
    w.walk((vec![root.clone()], Vec::new(), root.join("no-plugins"), 1), None);
    w.search(1, Ask::Text { query: "alpha".into(), regex: false }, None);
    w.search(2, Ask::Text { query: "beta".into(), regex: false }, None);
    let mut got = Vec::new();
    while let Some(out) = w.wait(Duration::from_secs(5)) {
        let done = matches!(out, Out::Hits { seq: 2, .. });
        got.push(out);
        if done {
            break;
        }
    }
    assert!(got.iter().any(|o| matches!(o, Out::Files { files, .. } if files.len() == 2)), "the list of files");
    let hits: Vec<_> = got.iter().filter_map(|o| if let Out::Hits { seq, hits } = o { Some((*seq, hits.len())) } else { None }).collect();
    assert_eq!(hits, vec![(2, 1)], "only the last query");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-24, FIND-37: find walks no backup `name~~` of zendo, so its text gives no hit; the `name~`
// of another editor is a file of the user.
#[test]
fn find_shows_no_backup_of_zendo() {
    let root = dir("backups", &[("docs/a.md", "# A\n\nzebra\n"), ("docs/a.md~~", "# A\n\nzebra\n"), ("docs/b.md~", "# B\n")]);
    let walked: Vec<String> = walk(std::slice::from_ref(&root)).iter().map(|p| p.strip_prefix(&root).unwrap().display().to_string()).collect();
    assert_eq!(walked, ["docs/a.md", "docs/b.md~"]);
    let hits = run(&root, &Ask::Text { query: "zebra".into(), regex: false });
    assert_eq!(paths(&hits, &root), ["docs/a.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-67: the walk lists every file of a large tree, in the order of the paths component by
// component, with no limit on the number of files.
#[test]
fn the_walk_lists_every_file() {
    let names: Vec<String> = (0..300).map(|i| format!("d{}/f{i:04}.md", i % 7)).chain(["a/b.md".into(), "a-c.md".into()]).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "")).collect();
    let root = dir("walk-all", &files);
    let walked: Vec<String> = walk(std::slice::from_ref(&root)).iter().map(|p| p.strip_prefix(&root).unwrap().display().to_string()).collect();
    assert_eq!(walked.len(), names.len(), "every file");
    assert_eq!(walked.get(..2), Some(&["a/b.md".to_string(), "a-c.md".to_string()][..]), "a/b.md comes before a-c.md");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-67: the code of the walk has no limit on the number of files: a tree large enough to reach a
// limit would cost a test seconds, so the test reads the walk itself.
#[test]
fn the_code_of_the_walk_has_no_limit() {
    let src = include_str!("grep.rs");
    let start = src.find("pub fn walk(").expect("the walk");
    let body = &src[start..src[start..].find("\n}\n").map_or(src.len(), |e| start + e)];
    assert!(!body.contains(".take(") && !body.contains("MAX_FILES"), "no limit in the walk:\n{body}");
}

// FIND-49, FIND-33, FIND-32: the text is searched in the markdown and the code files, a tag in the
// markdown files only, an ID in every file.
#[test]
fn each_ask_reads_its_files() {
    let root = dir("reads", &[("a.md", "# A\n\nzebra #tag REQ-1\n"), ("b.rs", "// zebra #tag REQ-1\n"), ("c.txt", "zebra #tag REQ-1\n")]);
    let syntaxes = [("Rust", vec!["rs".to_string()]), ("Plain Text", vec!["txt".to_string()])];
    let code = CodeKinds::of(syntaxes.iter().map(|(n, e)| (*n, e.as_slice())));
    let files = walk(std::slice::from_ref(&root));
    let found = |ask: Ask| {
        let mut hits = search(&files, &ask, &TextFiles { code: code.clone(), ..Default::default() }, &|| false).expect("not stopped");
        hits.sort_by(|a, b| a.path.cmp(&b.path));
        paths(&hits, &root)
    };
    assert_eq!(found(Ask::Text { query: "zebra".into(), regex: false }), ["a.md", "b.rs"]);
    assert_eq!(found(Ask::Tag("tag".into())), ["a.md"]);
    let patterns = vec![regex::Regex::new("[A-Z][A-Z0-9]*-[0-9]+").unwrap()];
    assert_eq!(found(Ask::Id { word: "REQ-1".into(), patterns }), ["a.md", "b.rs", "c.txt"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-20: the first line of a query across lines gives its words without the marks of lists and
// numbered lists, also for words that end with a letter outside ASCII.
#[test]
fn the_first_words_have_no_marks() {
    assert_eq!(first_words("10. привет мир⏎b").collect::<Vec<_>>(), ["привет", "мир"]);
    assert_eq!(first_words("- 3) a -b *p⏎c").collect::<Vec<_>>(), ["a", "-b", "*p"], "only the marks at the start of the line");
    assert_eq!(first_words("café 2.⏎c").collect::<Vec<_>>(), ["café", "2."]);
    assert!(Ask::Lines("- ⏎foo".into()).mark().is_none(), "no empty mark");
}

// FIND-56: the walk matches the rules with the path from the root of the repository, and a note of
// a notes repo outside it as `notes/…`.
#[test]
fn the_walk_names_a_note_of_the_notes_repo_as_notes() {
    let roots = [PathBuf::from("/r/repo"), PathBuf::from("/r/notes")];
    assert_eq!(worker::shown_of(&roots, Path::new("/r/repo/docs/a.md")), "docs/a.md");
    assert_eq!(worker::shown_of(&roots, Path::new("/r/notes/x/2026-a.md")), "notes/x/2026-a.md");
}


/// The next page that the worker sends: its number, the files by path and by text, and the end.
fn next_page(w: &Worker, root: &Path) -> (u64, Vec<String>, Vec<String>, bool) {
    let rel = |p: &PathBuf| p.strip_prefix(root).unwrap().display().to_string();
    loop {
        match w.wait(Duration::from_secs(5)) {
            Some(Out::Page { seq, paths, hits, end }) => return (seq, paths.iter().map(rel).collect(), hits.iter().map(|h| rel(&h.path)).collect(), end),
            Some(_) => {}
            None => panic!("no page"),
        }
    }
}

// FIND-62, FIND-66, FIND-74, FIND-40: the search of dir goes through the files in the order of the
// paths and stops at a full page of the mode in view; `more` goes on from the stop to the end; a
// newer query drops the pages of the older one.
#[test]
fn the_worker_searches_dir_by_pages() {
    let root = dir("pages", &[("a/b.md", "# B\n\nzebra\n"), ("a-c.md", "# C\n\nzebra\n"), ("b-zebra.md", "# Z\n"), ("d.md", "# D\n\nzebra\n")]);
    let w = Worker::start(Default::default(), walk);
    w.walk((vec![root.clone()], Vec::new(), root.join("no-plugins"), 1), None);
    let ask = || Ask::Text { query: "zebra".into(), regex: false };
    let docs = |want| DirAsk { view: 1, want };
    w.search(1, ask(), Some(docs(2)));
    assert_eq!(next_page(&w, &root), (1, vec![], vec!["a/b.md".into(), "a-c.md".into()], false), "a page of Docs in the order of the paths");
    w.more(1, 1, 2);
    assert_eq!(next_page(&w, &root), (1, vec!["b-zebra.md".into()], vec!["d.md".into()], true), "the next page, to the end");
    w.search(2, ask(), Some(docs(1)));
    w.search(3, ask(), Some(docs(1)));
    w.more(2, 1, 1);
    assert_eq!(next_page(&w, &root).0, 3, "only the last query");
    w.search(4, ask(), Some(docs(1)));
    assert_eq!(next_page(&w, &root).0, 4, "the old query sent no page before the next one");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-65, FIND-76: a page that the worker cannot serve for the query of now, as after a search of
// rank, is the end, so the panel does not wait for it.
#[test]
fn a_page_without_its_search_is_the_end() {
    let root = dir("pages-none", &[("a.md", "# A\n\nzebra\n")]);
    let w = Worker::start(Default::default(), walk);
    w.walk((vec![root.clone()], Vec::new(), root.join("no-plugins"), 1), None);
    w.search(1, Ask::Text { query: "zebra".into(), regex: false }, None);
    while !matches!(w.wait(Duration::from_secs(5)).expect("the hits of rank"), Out::Hits { seq: 1, .. }) {}
    w.more(1, 1, 2);
    assert_eq!(next_page(&w, &root), (1, vec![], vec![], true), "the end, at once");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-20, FIND-49, FIND-62: the query of the path and whether a mode must take the text of a file
// come from the ask, for the core and the worker alike; a query across lines that starts with `#`
// is text.
#[test]
fn the_ask_gives_the_path_query_and_the_text() {
    let lines = Ask::Lines(format!("#zebra{}x", crate::docs::search::NEW_LINE));
    assert!(lines.text() && lines.path_query().is_some());
    let id = Ask::Id { word: "FIND-1".into(), patterns: Vec::new() };
    assert!(!id.text() && id.path_query().is_none() && !Ask::Tag("t".into()).text());
    let re = Ask::Text { query: "a.c".into(), regex: true }.path_query().expect("a query of the path");
    assert!(re.matches("docs/abc.md") && !re.matches("docs/a-b.md"));
}
