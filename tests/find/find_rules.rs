//! Find: the rules of `[find]` in the settings (docs/zendo/find-code.md): exclude and include for
//! all modes and for one mode. The search in the text runs on a worker: `settle_find` waits for it.

use crate::common;
use common::{app, config, draw, key, repo, typ, until};
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use proptest::{collection, sample};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs};
use tokio::runtime::Builder;
use zendo::core::app as core_app;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, SPEC_BUTTON};
use zendo::core::docs;
use zendo::core::shared::find_mode::FindMode;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::platform::Driver as App;
use zendo::setup::config::NotesRepo;
use zendo_test_support::test_folder;

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

/// The paths of the list, without the config of the test app, which is in the repository.
fn listed(a: &App, root: &Path) -> Vec<String> {
    let view = query::docs(a).find_view();
    let paths = view
        .rows
        .iter()
        .map(|i| i.path.strip_prefix(root).unwrap().display().to_string());
    paths.filter(|p| p != "zendo-config.toml").collect()
}

fn to_mode(a: &mut App, m: FindMode) {
    while query::docs(a).find_view().mode != m {
        key(a, KeyCode::Tab);
    }
}

/// Replace the query with `q` and wait for the search.
fn query(a: &mut App, q: &str) {
    while !query::docs(a).find_view().query.is_empty() {
        key(a, KeyCode::Backspace);
    }
    typ(a, q);
    a.settle_find();
}

/// The repository with `files`, and `rules` in the config of the test app.
fn with_rules(name: &str, files: &[(&str, &str)], rules: &str) -> (PathBuf, App) {
    let root = repo(name, files);
    fs::write(root.join("zendo-config.toml"), rules).unwrap();
    let a = app(&root);
    (root, a)
}

// FIND-51: an include of a mode searches a file there by path and by text; an exclude keeps a file
// out of the mode.
#[tokio::test]
async fn include_and_exclude_change_a_mode() {
    let rules = "[find.code]\ninclude = { ext = [\"avsc\"] }\nexclude = { glob = [\"gen/**\"] }\n";
    let (root, mut a) = with_rules(
        "find-rules-mode",
        &[("s.avsc", "zebra\n"), ("gen/g.rs", "zebra\n")],
        rules,
    );
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Code);
    query(&mut a, "zebra");
    assert_eq!(
        listed(&a, &root),
        ["s.avsc"],
        "the include by text, not the excluded file"
    );
    query(&mut a, "g.rs");
    assert!(
        listed(&a, &root).is_empty(),
        "the excluded file not by path either"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-52: `[find] exclude` hides a file in every mode, also in the recent files.
#[tokio::test]
async fn a_global_exclude_hides_a_file_in_every_mode() {
    let rules = "[find]\nexclude = { glob = [\"vendor/**\"] }\n";
    let (root, mut a) = with_rules(
        "find-rules-global",
        &[
            ("vendor/v.md", "# V\n\nzebra\n"),
            ("vendor/v.rs", "zebra\n"),
            ("docs/a.md", "# A\n"),
            ("docs/b.md", "# B\n\nzebra vendor\n"),
        ],
        rules,
    );
    for f in ["vendor/v.md", "docs/a.md"] {
        a.focus_on(Focus::Note);
        a.open_file(root.join(f));
        a.tick();
    }
    alt(&mut a, '/');
    a.settle_find();
    query(&mut a, "zebra");
    assert_eq!(
        listed(&a, &root),
        ["docs/b.md"],
        "a file that no rule names shows"
    );
    for m in [
        FindMode::Docs,
        FindMode::Code,
        FindMode::All,
        FindMode::Notes,
    ] {
        to_mode(&mut a, m);
        for q in ["", "zebra", "vendor"] {
            query(&mut a, q);
            assert!(
                listed(&a, &root).iter().all(|p| !p.starts_with("vendor/")),
                "{m:?} {q:?}: {:?}",
                listed(&a, &root)
            );
        }
    }
    let _ = fs::remove_dir_all(&root);
}

// FIND-53, FIND-54: a markdown file that an include of Code names is in Docs and in Code, and All
// shows it one time.
#[tokio::test]
async fn a_file_in_two_modes_shows_in_each_and_once_in_all() {
    let rules = "[find.code]\ninclude = { glob = [\"docs/api.md\"] }\n";
    let (root, mut a) = with_rules(
        "find-rules-two",
        &[("docs/api.md", "# API\n\nzebra\n"), ("docs/b.md", "# B\n")],
        rules,
    );
    alt(&mut a, '/');
    for q in ["zebra", "api"] {
        query(&mut a, q);
        for m in [FindMode::Docs, FindMode::Code, FindMode::All] {
            to_mode(&mut a, m);
            assert_eq!(listed(&a, &root), ["docs/api.md"], "{m:?} {q:?}");
        }
        to_mode(&mut a, FindMode::Docs);
    }
    let _ = fs::remove_dir_all(&root);
}

// FIND-55: the first rule that matches wins: `[find] exclude`, the exclude of the mode, the include
// of the mode, the default.
#[tokio::test]
async fn the_first_rule_wins() {
    let rules = "[find]\nexclude = { ext = [\"lock\"] }\n[find.code]\ninclude = { ext = [\"lock\", \"avsc\", \"dat\"] }\nexclude = { ext = [\"avsc\"] }\n";
    let (root, mut a) = with_rules(
        "find-rules-order",
        &[
            ("a.lock", "zebra\n"),
            ("b.avsc", "zebra\n"),
            ("c.rs", "zebra\n"),
            ("d.dat", "zebra\n"),
        ],
        rules,
    );
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Code);
    query(&mut a, "zebra");
    assert_eq!(
        listed(&a, &root),
        ["c.rs", "d.dat"],
        "the include of d.dat, not a.lock or b.avsc"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-56: an `ext` of a rule matches the longest end of the name, and a glob the whole path from
// the root of the repository; a note of the notes repo matches as `notes/…`.
#[tokio::test]
async fn a_rule_matches_a_long_extension_and_a_note() {
    let rules = "[find.code]\nexclude = { ext = [\"pb.txt\"], glob = [\"*.rs\"] }\n";
    let (root, mut a) = with_rules(
        "find-rules-match",
        &[
            ("a.pb.txt", "x\n"),
            ("b.txt", "x\n"),
            ("top.rs", "x\n"),
            ("src/deep.rs", "x\n"),
        ],
        rules,
    );
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Code);
    query(&mut a, ".");
    assert_eq!(
        listed(&a, &root),
        ["b.txt", "src/deep.rs"],
        "`*` stays in one folder"
    );
    let _ = fs::remove_dir_all(&root);
    // A note of a notes repo outside the repository.
    let root = repo("find-rules-match-notes", &[("docs/a.md", "# A\n")]);
    fs::write(
        root.join("zendo-config.toml"),
        "[find.notes]\nexclude = { glob = [\"notes/x/**\"] }\n",
    )
    .unwrap();
    let notes = test_folder::own(
        env::temp_dir().join(format!("zendo-ui-find-rules-notes-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&notes);
    fs::create_dir_all(notes.join("x")).unwrap();
    fs::write(notes.join("x/2026-12-11-a.md"), "# A\n\nzebra\n").unwrap();
    fs::write(notes.join("2026-12-11-b.md"), "# B\n\nzebra\n").unwrap();
    let mut cfg = config(&root);
    (cfg.notes_dir, cfg.notes_repo) = (
        notes.clone(),
        Some(NotesRepo {
            path: notes.clone(),
            machine: "m".into(),
            sync_seconds: 15,
        }),
    );
    let mut a = App::new(cfg).unwrap();
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Notes);
    for q in ["zebra", "2026"] {
        query(&mut a, q);
        let got: Vec<_> = query::docs(&a)
            .find_view()
            .rows
            .iter()
            .map(|i| i.path.to_path_buf())
            .collect();
        assert_eq!(
            got,
            [notes.join("2026-12-11-b.md")],
            "{q}: notes/x/** leaves out x/2026-12-11-a.md"
        );
    }
    let _ = fs::remove_dir_all(&notes);
    let _ = fs::remove_dir_all(&root);
}

// FIND-57: the panel reads the rules of `[find]` again at each open.
#[tokio::test]
async fn a_new_rule_counts_at_the_next_open() {
    let (root, mut a) = with_rules("find-rules-reread", &[("a.rs", "zebra\n")], "");
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Code);
    query(&mut a, "zebra");
    assert_eq!(listed(&a, &root), ["a.rs"]);
    key(&mut a, KeyCode::Esc);
    fs::write(
        root.join("zendo-config.toml"),
        "[find]\nexclude = { ext = [\"rs\"] }\n",
    )
    .unwrap();
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Code);
    query(&mut a, "zebra");
    assert!(listed(&a, &root).is_empty(), "the new exclude counts");
    let _ = fs::remove_dir_all(&root);
}

// FIND-58: a file that an include puts in Notes mode is no note: the notes by age do not list it,
// `?` does not list it among the notes, and it has no note to spec.
#[tokio::test]
async fn an_included_file_is_not_a_note() {
    let rules = "[find.notes]\ninclude = { glob = [\"ideas/**\"] }\n";
    let notes = [
        ("docs/notes/2026-12-10-m.md", "# M\n"),
        ("docs/notes/2026-12-11-n.md", "# N\n"),
    ];
    let (root, mut a) = with_rules(
        "find-rules-note",
        &[notes[0], notes[1], ("ideas/i.md", "# I\n\nzebra\n")],
        rules,
    );
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Notes);
    a.settle_find();
    let list = listed(&a, &root);
    assert!(
        !list.is_empty() && list.iter().all(|p| p.starts_with("docs/notes/")),
        "the notes by age only, not ideas/i.md: {list:?}"
    );
    query(&mut a, "zebra");
    assert_eq!(listed(&a, &root), ["ideas/i.md"], "in Notes mode by text");
    query(&mut a, "? zebra");
    assert!(
        !listed(&a, &root).contains(&"ideas/i.md".to_string()),
        "`?` asks about the notes, not ideas/i.md"
    );
    key(&mut a, KeyCode::Esc);
    a.focus_on(Focus::Note);
    a.open_file(root.join("ideas/i.md"));
    until(&mut a, "ideas/i.md shows", |a| {
        query::docs(a)
            .note_facts()
            .is_some_and(|n| n.path == root.join("ideas/i.md"))
    })
    .await;
    a.editor(docs::Msg::editor_mode(Mode::Read));
    let screen = draw(&mut a, 120, 40);
    assert!(
        !screen.iter().any(|l| l.contains(SPEC_BUTTON)),
        "no note to spec:\n{}",
        screen.join("\n")
    );
    key(&mut a, KeyCode::Char('s'));
    let asked = query::agent(&a)
        .threads()
        .values()
        .flat_map(|t| t.items.iter())
        .any(|i| matches!(i, core_app::Item::User(_)));
    assert!(!asked, "`s` sends no task for the included file");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// The modes of the list, the files of each.
fn lists(a: &mut App, root: &Path) -> Vec<(FindMode, Vec<String>)> {
    [
        FindMode::Notes,
        FindMode::Docs,
        FindMode::Code,
        FindMode::All,
    ]
    .into_iter()
    .map(|m| {
        to_mode(a, m);
        (m, listed(a, root))
    })
    .collect()
}

static CASE: AtomicUsize = AtomicUsize::new(0);

proptest::proptest! {
    // Each case starts an app: a few cases with a fixed seed; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 6,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // FIND-53, FIND-54: for any files, rules, query and order, each mode shows the files that its
    // rules take and the query finds; All shows the union of Notes, Docs and Code, each file one
    // time. The page and the limits of rank are above the number of files, so both orders show all.
    #[test]
    fn a_file_in_two_modes_shows_once_in_all(
        files in collection::btree_set(sample::select(FILES.to_vec()), 1..6),
        rules in collection::vec(sample::select(RULES.to_vec()), 0..3),
        q in sample::select(vec!["zebra", "a", "md"]),
        order in sample::select(vec!["dir", "rank"]),
    ) {
        let mut tables = BTreeSet::new();
        let rules: Vec<&str> = rules.into_iter().filter(|r| tables.insert(r.split(']').next().unwrap_or(""))).collect();
        let toml = with_order(&rules, order);
        let files: Vec<(&str, &str)> = files.iter().map(|f| (*f, "# T\n\nzebra\n")).collect();
        let n = CASE.fetch_add(1, Ordering::SeqCst);
        let rt = Builder::new_multi_thread().enable_all().build().unwrap();
        let lists = rt.block_on(async {
            let (root, mut a) = with_rules(&format!("find-rules-prop-{n}"), &files, &toml);
            alt(&mut a, '/');
            query(&mut a, q);
            let sorted = query::docs(&a).find_view().order;
            let lists = lists(&mut a, &root);
            let _ = fs::remove_dir_all(&root);
            (sorted, lists)
        });
        let (sorted, lists) = lists;
        proptest::prop_assert_eq!(sorted, order, "the order of the settings");
        let set = |m: usize| -> BTreeSet<String> { files.iter().map(|(f, _)| *f).filter(|f| shown(f, m, &rules, q)).map(str::to_string).collect() };
        let union: BTreeSet<String> = (0..3).flat_map(set).collect();
        for (m, list) in &lists {
            let got: BTreeSet<String> = list.iter().cloned().collect();
            proptest::prop_assert_eq!(got.len(), list.len(), "{:?} lists each file one time: {:?}", m, lists);
            let want = if *m == FindMode::All { union.clone() } else { set([FindMode::Notes, FindMode::Docs, FindMode::Code].iter().position(|x| x == m).unwrap()) };
            proptest::prop_assert_eq!(got, want, "{:?} {:?} {:?}", m, rules, q);
        }
    }
}

/// The generated rules under a table `[find]` with the order `order`, and a page and limits of rank
/// above the number of files (FIND-59, FIND-61, FIND-62).
fn with_order(rules: &[&str], order: &str) -> String {
    let n = FILES.len() + 1;
    let top =
        format!("[find]\nsort = \"{order}\"\npage = {n}\nrank_by_path = {n}\nrank_by_text = {n}\n");
    let find = rules
        .iter()
        .filter_map(|r| r.strip_prefix("[find]\n"))
        .collect::<String>();
    let rest = rules
        .iter()
        .filter(|r| !r.starts_with("[find]\n"))
        .copied()
        .collect::<String>();
    format!("{top}{find}{rest}")
}

/// The files of the generated repositories.
const FILES: [&str; 6] = [
    "a/x.md",
    "a/y.rs",
    "b/z.md",
    "b/w.txt",
    "docs/notes/2026-12-11-n.md",
    "c.toml",
];

/// The generated rules; of two rules of one table the first counts.
const RULES: [&str; 5] = [
    "[find]\nexclude = { glob = [\"a/**\"] }\n",
    "[find.code]\ninclude = { ext = [\"md\"] }\n",
    "[find.docs]\ninclude = { ext = [\"rs\"] }\n",
    "[find.docs]\nexclude = { glob = [\"b/**\"] }\n",
    "[find.notes]\ninclude = { glob = [\"b/**\"] }\n",
];

/// The mode `m` (0 Notes, 1 Docs, 2 Code) shows the file `f` for the query `q`, as FIND-49 to
/// FIND-55 say, computed apart from the code of zendo.
fn shown(f: &str, m: usize, rules: &[&str], q: &str) -> bool {
    let on = |i: usize| rules.contains(&RULES[i]);
    let md = f.ends_with(".md");
    let kind = if md && f.starts_with("docs/notes/") {
        0
    } else if md {
        1
    } else {
        2
    };
    let out = (on(0) && f.starts_with("a/")) || (m == 1 && on(3) && f.starts_with("b/"));
    let include = (m == 2 && on(1) && md)
        || (m == 1 && on(2) && f.ends_with(".rs"))
        || (m == 0 && on(4) && f.starts_with("b/"));
    let takes = if out {
        None
    } else if include {
        Some(true)
    } else {
        (m == kind).then_some(m != 2 || f.ends_with(".rs") || f.ends_with(".toml"))
    };
    let by_path = f.to_lowercase().contains(q);
    let by_text = "# T\n\nzebra\n".contains(q);
    takes.is_some_and(|text| by_path || (text && by_text))
}
