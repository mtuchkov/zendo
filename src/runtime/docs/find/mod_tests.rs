use super::{Ask, CodeKinds, Hit, Path, PathBuf, TextFiles, Worker, pages, read, search, walk};
use crate::core::shared::find_grep::{DirAsk, Out};
use crate::core::shared::find_rules::FindRules;
use crate::text::find_member::{DEFAULT_ID, shown_of};
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::{env, fs, iter, panic, slice, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A folder of its own for each test, with the given files.
fn dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-grep-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    for (p, text) in files {
        let p = d.join(p);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    d
}

fn paths(hits: &[Hit], root: &Path) -> Vec<String> {
    hits.iter()
        .map(|h| h.path.strip_prefix(root).unwrap().display().to_string())
        .collect()
}

fn run(root: &Path, ask: &Ask) -> Vec<Hit> {
    let mut hits = search(
        &walk(&[root.to_path_buf()]),
        ask,
        &TextFiles::default(),
        &|| false,
    )
    .expect("not stopped");
    hits.sort_by(|a, b| a.path.cmp(&b.path));
    hits
}

// FIND-37: the text of markdown files, without regard to letter case, also outside ASCII; code is
// not searched for plain text.
#[test]
fn text_is_found_in_markdown_without_regard_to_case() {
    let root = dir(
        "text",
        &[
            ("docs/a.md", "# A\n\nThe Конфиг is here.\nконфиг again.\n"),
            ("src/a.rs", "// конфиг\n"),
            ("docs/b.md", "# B\n\nnothing\n"),
        ],
    );
    let hits = run(
        &root,
        &Ask::Text {
            query: "КОНФИГ".into(),
            regex: false,
        },
    );
    assert_eq!(paths(&hits, &root), vec!["docs/a.md"]);
    assert_eq!(hits[0].count, 2);
    assert_eq!(
        hits[0].snippets.iter().map(|s| s.line).collect::<Vec<_>>(),
        vec![2, 3],
        "0-based lines"
    );
    assert_eq!(hits[0].snippets[0].text, "The Конфиг is here.");
    let _ = fs::remove_dir_all(&root);
}

// FIND-45: a regular expression, without regard to letter case.
#[test]
fn a_regex_finds_text() {
    let root = dir(
        "regex",
        &[
            ("docs/a.md", "# A\n\nRetry after 30 s\n"),
            ("docs/b.md", "# B\n\nretry later\n"),
        ],
    );
    let hits = run(
        &root,
        &Ask::Text {
            query: "retry.*[0-9]+ s".into(),
            regex: true,
        },
    );
    assert_eq!(paths(&hits, &root), vec!["docs/a.md"]);
    let _ = fs::remove_dir_all(&root);
}

// FIND-32: an ID that starts with the word, as a whole ID, in markdown and in code; the whole ID
// marks the file as exact.
#[test]
fn an_id_is_found_by_its_start_in_docs_and_code() {
    let root = dir(
        "id",
        &[
            ("src/find.rs", "// (FIND-9, FIND-19)\n"),
            ("src/other.rs", "// FIND-19\n"),
            ("src/x.rs", "// XFIND-9 aFIND-9\n"),
            ("docs/find.md", "| FIND-9 | a row |\n"),
        ],
    );
    let id = |w: &str| Ask::Id {
        word: w.into(),
        patterns: vec![regex::Regex::new(DEFAULT_ID).unwrap()],
    };
    let hits = run(&root, &id("FIND-9"));
    assert_eq!(
        paths(&hits, &root),
        vec!["docs/find.md", "src/find.rs"],
        "not FIND-19 alone, not XFIND-9"
    );
    assert!(hits.iter().all(|h| h.exact));
    let hits = run(&root, &id("find-1"));
    assert_eq!(paths(&hits, &root), vec!["src/find.rs", "src/other.rs"]);
    assert!(hits.iter().all(|h| !h.exact), "FIND-19 is not FIND-1");
    let _ = fs::remove_dir_all(&root);
}

// FIND-34: an ID of any of the tag patterns.
#[test]
fn an_id_of_any_pattern_is_found() {
    let root = dir(
        "id-patterns",
        &[("src/a.rs", "// REQ_7\n"), ("src/b.rs", "// ADR-0011\n")],
    );
    let patterns = ["REQ_[0-9]+", "ADR-[0-9]{4}"]
        .map(|p| regex::Regex::new(p).unwrap())
        .to_vec();
    let hits = run(
        &root,
        &Ask::Id {
            word: "ADR-0011".into(),
            patterns: patterns.clone(),
        },
    );
    assert_eq!(paths(&hits, &root), vec!["src/b.rs"]);
    let hits = run(
        &root,
        &Ask::Id {
            word: "REQ_7".into(),
            patterns,
        },
    );
    assert_eq!(paths(&hits, &root), vec!["src/a.rs"]);
    let _ = fs::remove_dir_all(&root);
}

// FIND-33: a tag that starts with the word, outside headings; code has no tags.
#[test]
fn a_tag_is_found_by_its_start() {
    let root = dir(
        "tag",
        &[
            ("docs/a.md", "# A\n\nSome #todo here.\n"),
            ("docs/b.md", "# todo list\n\nnone\n"),
            ("src/a.rs", "// #todo\n"),
        ],
    );
    let hits = run(&root, &Ask::Tag("to".into()));
    assert_eq!(paths(&hits, &root), vec!["docs/a.md"]);
    let _ = fs::remove_dir_all(&root);
}

// FIND-40: a search stops when it is old.
#[test]
fn a_stopped_search_gives_nothing() {
    let root = dir("stop", &[("docs/a.md", "# A\n\nx\n")]);
    assert!(
        search(
            &walk(slice::from_ref(&root)),
            &Ask::Text {
                query: "x".into(),
                regex: false
            },
            &TextFiles::default(),
            &|| true
        )
        .is_none()
    );
    let _ = fs::remove_dir_all(&root);
}

/// The gate of the walk of `the_worker_answers_the_last_query_only`: the test holds it.
static GATE: Mutex<()> = Mutex::new(());

/// The walk of the files, after the test lets the gate go.
fn gated_walk(roots: &[PathBuf]) -> Vec<PathBuf> {
    drop(GATE.lock());
    walk(roots)
}

// FIND-36, FIND-40: the worker answers off the caller's thread; a newer query drops the older one.
// The walk waits for the gate until both queries are sent, so the worker meets query 1 only with
// query 2 behind it, whatever the time between the two.
#[test]
fn the_worker_answers_the_last_query_only() {
    let root = dir(
        "worker",
        &[
            ("docs/a.md", "# A\n\nalpha\n"),
            ("docs/b.md", "# B\n\nbeta\n"),
        ],
    );
    let gate = GATE.lock().unwrap();
    let w = Worker::start(Default::default(), gated_walk);
    w.walk(
        (vec![root.clone()], Vec::new(), root.join("no-plugins"), 1),
        None,
    );
    w.search(
        1,
        Ask::Text {
            query: "alpha".into(),
            regex: false,
        },
        None,
    );
    w.search(
        2,
        Ask::Text {
            query: "beta".into(),
            regex: false,
        },
        None,
    );
    drop(gate);
    let mut got = Vec::new();
    while let Some(out) = w.wait(waits::WITHIN) {
        let done = matches!(out, Out::Hits { seq: 2, .. });
        got.push(out);
        if done {
            break;
        }
    }
    assert!(
        got.iter()
            .any(|o| matches!(o, Out::Files { files, .. } if files.len() == 2)),
        "the list of files"
    );
    let hits: Vec<_> = got
        .iter()
        .filter_map(|o| {
            if let Out::Hits { seq, hits } = o {
                Some((*seq, hits.len()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(hits, vec![(2, 1)], "only the last query");
    let _ = fs::remove_dir_all(&root);
}

// WRITE-24, FIND-37: find walks no backup `name~~` of zendo, so its text gives no hit; the `name~`
// of another editor is a file of the user.
#[test]
fn find_shows_no_backup_of_zendo() {
    let root = dir(
        "backups",
        &[
            ("docs/a.md", "# A\n\nzebra\n"),
            ("docs/a.md~~", "# A\n\nzebra\n"),
            ("docs/b.md~", "# B\n"),
        ],
    );
    let walked: Vec<String> = walk(slice::from_ref(&root))
        .iter()
        .map(|p| p.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    assert_eq!(walked, ["docs/a.md", "docs/b.md~"]);
    let hits = run(
        &root,
        &Ask::Text {
            query: "zebra".into(),
            regex: false,
        },
    );
    assert_eq!(paths(&hits, &root), ["docs/a.md"]);
    let _ = fs::remove_dir_all(&root);
}

// FIND-67: the walk lists every file of a large tree, in the order of the paths component by
// component, with no limit on the number of files.
#[test]
fn the_walk_lists_every_file() {
    let names: Vec<String> = (0..300)
        .map(|i| format!("d{}/f{i:04}.md", i % 7))
        .chain(["a/b.md".into(), "a-c.md".into()])
        .collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "")).collect();
    let root = dir("walk-all", &files);
    let walked: Vec<String> = walk(slice::from_ref(&root))
        .iter()
        .map(|p| p.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    assert_eq!(walked.len(), names.len(), "every file");
    assert_eq!(
        walked.get(..2),
        Some(&["a/b.md".to_string(), "a-c.md".to_string()][..]),
        "a/b.md comes before a-c.md"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-67: the code of the walk has no limit on the number of files: a tree large enough to reach a
// limit would cost a test seconds, so the test reads the walk itself.
#[test]
fn the_code_of_the_walk_has_no_limit() {
    let src = include_str!("mod.rs");
    let start = src.find("pub fn walk(").expect("the walk");
    let body = &src[start..src[start..].find("\n}\n").map_or(src.len(), |e| start + e)];
    assert!(
        !body.contains(".take(") && !body.contains("MAX_FILES"),
        "no limit in the walk:\n{body}"
    );
}

// FIND-49, FIND-33, FIND-32: the text is searched in the markdown and the code files, a tag in the
// markdown files only, an ID in every file.
#[test]
fn each_ask_reads_its_files() {
    let root = dir(
        "reads",
        &[
            ("a.md", "# A\n\nzebra #tag REQ-1\n"),
            ("b.rs", "// zebra #tag REQ-1\n"),
            ("c.txt", "zebra #tag REQ-1\n"),
        ],
    );
    let syntaxes = [
        ("Rust", vec!["rs".to_string()]),
        ("Plain Text", vec!["txt".to_string()]),
    ];
    let code = CodeKinds::of(syntaxes.iter().map(|(n, e)| (*n, e.as_slice())));
    let files = walk(slice::from_ref(&root));
    let found = |ask: Ask| {
        let mut hits = search(
            &files,
            &ask,
            &TextFiles {
                code: code.clone(),
                ..Default::default()
            },
            &|| false,
        )
        .expect("not stopped");
        hits.sort_by(|a, b| a.path.cmp(&b.path));
        paths(&hits, &root)
    };
    assert_eq!(
        found(Ask::Text {
            query: "zebra".into(),
            regex: false
        }),
        ["a.md", "b.rs"]
    );
    assert_eq!(found(Ask::Tag("tag".into())), ["a.md"]);
    let patterns = vec![regex::Regex::new("[A-Z][A-Z0-9]*-[0-9]+").unwrap()];
    assert_eq!(
        found(Ask::Id {
            word: "REQ-1".into(),
            patterns
        }),
        ["a.md", "b.rs", "c.txt"]
    );
    let _ = fs::remove_dir_all(&root);
}

/// The next page that the worker sends: its number, the files by path and by text, the end, and
/// the places where it started and ended.
fn next_page(w: &Worker, root: &Path) -> (u64, Vec<String>, Vec<String>, bool, (usize, usize)) {
    let rel = |p: &PathBuf| p.strip_prefix(root).unwrap().display().to_string();
    loop {
        match w.wait(waits::WITHIN) {
            Some(Out::Page {
                seq,
                paths,
                hits,
                end,
                from,
                to,
                ..
            }) => {
                return (
                    seq,
                    paths.iter().map(rel).collect(),
                    hits.iter().map(|h| rel(&h.path)).collect(),
                    end,
                    (from, to),
                );
            }
            Some(_) => {}
            None => panic!("no page"),
        }
    }
}

// FIND-62, FIND-66, FIND-74, FIND-40: the search of dir goes through the files in the order of the
// paths and stops at a full page of the mode in view; `more` goes on from the place that the panel
// sends, the stop of the last page, to the end; a newer query drops the pages of the older one.
#[test]
fn the_worker_searches_dir_by_pages() {
    let root = dir(
        "pages",
        &[
            ("a/b.md", "# B\n\nzebra\n"),
            ("a-c.md", "# C\n\nzebra\n"),
            ("b-zebra.md", "# Z\n"),
            ("d.md", "# D\n\nzebra\n"),
        ],
    );
    let w = Worker::start(Default::default(), walk);
    w.walk(
        (vec![root.clone()], Vec::new(), root.join("no-plugins"), 1),
        None,
    );
    let ask = || Ask::Text {
        query: "zebra".into(),
        regex: false,
    };
    let docs = |want| DirAsk { view: 1, want };
    w.search(1, ask(), Some(docs(2)));
    assert_eq!(
        next_page(&w, &root),
        (
            1,
            vec![],
            vec!["a/b.md".into(), "a-c.md".into()],
            false,
            (0, 2)
        ),
        "a page of Docs in the order of the paths"
    );
    w.more(1, 1, 2, 0, 2);
    assert_eq!(
        next_page(&w, &root),
        (
            1,
            vec!["b-zebra.md".into()],
            vec!["d.md".into()],
            true,
            (2, 4)
        ),
        "the next page, to the end"
    );
    w.more(1, 1, 1, 0, 1);
    assert_eq!(
        next_page(&w, &root),
        (1, vec![], vec!["a-c.md".into()], false, (1, 2)),
        "a page from the place that the panel sends"
    );
    w.search(2, ask(), Some(docs(1)));
    w.search(3, ask(), Some(docs(1)));
    w.more(2, 1, 1, 0, 1);
    // The first page of query 2 can come when the worker took it before query 3; no page of it
    // comes after the page of query 3, and `more` of query 2 sends none.
    let seqs: Vec<u64> = iter::from_fn(|| Some(next_page(&w, &root).0))
        .take_while(|s| *s != 3)
        .collect();
    assert!(
        seqs.len() <= 1 && seqs.iter().all(|s| *s == 2),
        "at most the first page of query 2 before query 3: {seqs:?}"
    );
    w.search(4, ask(), Some(docs(1)));
    assert_eq!(
        next_page(&w, &root).0,
        4,
        "no page of an older query after the page of query 3"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-65, FIND-76: a page that the worker cannot serve for the query of now, as after a search of
// rank, is the end, so the panel does not wait for it.
#[test]
fn a_page_without_its_search_is_the_end() {
    let root = dir("pages-none", &[("a.md", "# A\n\nzebra\n")]);
    let w = Worker::start(Default::default(), walk);
    w.walk(
        (vec![root.clone()], Vec::new(), root.join("no-plugins"), 1),
        None,
    );
    w.search(
        1,
        Ask::Text {
            query: "zebra".into(),
            regex: false,
        },
        None,
    );
    while !matches!(
        w.wait(waits::WITHIN).expect("the hits of rank"),
        Out::Hits { seq: 1, .. }
    ) {}
    w.more(1, 1, 2, 0, 0);
    assert_eq!(
        next_page(&w, &root),
        (1, vec![], vec![], true, (0, 0)),
        "the end, at once"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-75, FIND-74: a mode change stops the `more` of the old mode: it sends no page, and the next
// `more` goes on from the place that the panel sends, where the last page stopped, so no file is
// left out.
#[test]
fn a_halted_more_sends_no_page() {
    let root = dir(
        "pages-halt",
        &[
            ("a/b.md", "# B\n\nzebra\n"),
            ("a-c.md", "# C\n\nzebra\n"),
            ("d.md", "# D\n\nzebra\n"),
        ],
    );
    let w = Worker::start(Default::default(), walk);
    w.walk(
        (vec![root.clone()], Vec::new(), root.join("no-plugins"), 1),
        None,
    );
    w.search(
        1,
        Ask::Text {
            query: "zebra".into(),
            regex: false,
        },
        Some(DirAsk { view: 1, want: 1 }),
    );
    assert_eq!(next_page(&w, &root).2, ["a/b.md"]);
    w.halt(1);
    w.more(1, 1, 1, 0, 1);
    w.more(1, 1, 1, 1, 1);
    let page = loop {
        match w.wait(waits::WITHIN).expect("a page") {
            Out::Page {
                fill, from, hits, ..
            } => {
                break (
                    fill,
                    from,
                    hits.iter()
                        .map(|h| h.path.strip_prefix(&root).unwrap().display().to_string())
                        .collect::<Vec<_>>(),
                );
            }
            _ => continue,
        }
    };
    assert_eq!(
        page,
        (Some(1), 1, vec!["a-c.md".to_string()]),
        "no page of the halted more, and no file left out"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-75, FIND-74: a page that stops in the middle, also after it read a chunk, gives nothing: the
// page from the same place has every file from there, and ends after the last file that it took.
#[test]
fn a_stopped_page_reads_again_from_its_place() {
    let names: Vec<String> = (0..300).map(|i| format!("f{i:03}.md")).collect();
    let mut files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "# F\n")).collect();
    files.extend([("a.md", "# A\n\nzebra\n"), ("zz/n.md", "# N\n\nzebra\n")]);
    let root = dir("pages-stopped", &files);
    let files: Vec<PathBuf> = walk(slice::from_ref(&root));
    let (roots, notes) = ([root.clone()], [root.join("zz")]);
    let ordered = pages::Ordered::of(&files, |p| shown_of(&roots, p));
    let (rules, text) = (FindRules::default(), TextFiles::default());
    let kinds = pages::Kinds {
        files: &files,
        roots: &roots,
        rules: &rules,
        text: &text,
        notes: &notes,
    };
    let pager = pages::Pager::new(
        1,
        Ask::Text {
            query: "zebra".into(),
            regex: false,
        },
    );
    // A page of Notes: the note is in the second chunk, so the page reads the first one whole.
    let notes_page = |stop: &(dyn Fn() -> bool + Sync)| {
        pager
            .next(&ordered, &kinds, (0, 0, 1), stop)
            .map(|page| (paths(&page.hits, &root), page.to))
    };
    let whole = notes_page(&|| false);
    assert_eq!(
        whole,
        Some((vec!["a.md".to_string(), "zz/n.md".to_string()], 302)),
        "the page ends after the note"
    );
    let mut late = false;
    for calls in (0..=400).step_by(20) {
        let n = AtomicUsize::new(0);
        if notes_page(&|| n.fetch_add(1, Ordering::SeqCst) >= calls).is_none() {
            late |= calls > 260;
            assert_eq!(
                notes_page(&|| false),
                whole,
                "the page after a stop after {calls} checks"
            );
        }
    }
    assert!(late, "a stop after the first chunk");
    let _ = fs::remove_dir_all(&root);
}

// ADR 0038: the close of the panel makes the worker forget the files of the walk.
#[test]
fn the_close_forgets_the_files() {
    let root = dir("close", &[("a.md", "# A\n\nzebra\n")]);
    let w = Worker::start(Default::default(), walk);
    w.walk(
        (vec![root.clone()], Vec::new(), root.join("no-plugins"), 1),
        None,
    );
    let hits = |w: &Worker, seq: u64| {
        w.search(
            seq,
            Ask::Text {
                query: "zebra".into(),
                regex: false,
            },
            None,
        );
        loop {
            if let Out::Hits { seq: s, hits } = w.wait(waits::WITHIN).expect("the hits")
                && s == seq
            {
                return hits.len();
            }
        }
    };
    assert_eq!(hits(&w, 1), 1);
    w.close(2);
    assert_eq!(hits(&w, 3), 0, "no file after the close");
    let _ = fs::remove_dir_all(&root);
}

// FIND-36, FIND-40: a reader that panics ends the search: the panic comes out of the search, which
// does not wait for the answer of that file for good.
#[test]
fn a_reader_that_panics_ends_the_search() {
    let files: Vec<PathBuf> = ["a.md", "b.md", "c.md"].map(PathBuf::from).to_vec();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let fails = |_: &mut grep_searcher::Searcher, p: &PathBuf| {
            if p.ends_with("b.md") {
                panic!("a reader fails")
            } else {
                None
            }
        };
        let out = panic::catch_unwind(AssertUnwindSafe(|| {
            read::run_readers(fails, &|| false, |r| r.read(files.iter()))
        }));
        let _ = tx.send(out.is_err());
    });
    assert_eq!(
        rx.recv_timeout(waits::WITHIN),
        Ok(true),
        "the panic comes out, and the search does not hang"
    );
}

// FIND-36, FIND-56: the walk sends the paths of the files in lower case as the rules match them, a
// note of the notes repo as `notes/…`, so the UI thread makes none of them.
#[test]
fn the_walk_sends_the_paths_in_lower_case() {
    let (root, notes) = (
        dir("lower", &[("Docs/A.md", "# A\n")]),
        dir("lower-notes", &[("X.md", "# X\n")]),
    );
    let w = Worker::start(Default::default(), walk);
    w.walk(
        (
            vec![root.clone(), notes.clone()],
            vec![notes.clone()],
            root.join("no-plugins"),
            1,
        ),
        None,
    );
    let lower = loop {
        if let Out::Files { lower, .. } = w.wait(waits::WITHIN).expect("the files of the walk") {
            break lower;
        }
    };
    assert_eq!(lower, ["docs/a.md", "notes/x.md"]);
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}
