//! Find: sort (docs/zendo/find-sort.md) and pages (docs/zendo/find-pages.md): the order of the list
//! and its limits. The search in the text runs on a worker: `settle_find` waits for it.
use crate::common;
use common::{app, draw, key, repo, typ, until};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{env, fs};
use zendo::core::app as core_app;
use zendo::core::app::query;
use zendo::core::app::{Focus, overlays};
use zendo::core::docs::find::FindMode;
use zendo::runtime::platform::Driver as App;
use zendo::setup::config::NotesRepo;
use zendo_test_support::test_folder;

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

/// Open a file as the user does, and let zendo see it.
fn open(a: &mut App, root: &Path, rel: &str) {
    a.focus_on(Focus::Note);
    a.open_file(root.join(rel));
    a.tick();
}

/// The paths of the list, relative to the repository.
fn listed(a: &App, root: &Path) -> Vec<String> {
    query::docs(a)
        .find_view()
        .rows
        .iter()
        .map(|i| i.path.strip_prefix(root).unwrap().display().to_string())
        .collect()
}

// FIND-61: rank cuts the matches by path of a mode after the sort, so a recent file whose path
// sorts after the limit still comes first, and the mode shows no more rows than the limit.
#[tokio::test]
async fn a_recent_file_is_not_cut_before_the_sort() {
    let names: Vec<String> = (0..60)
        .map(|i| format!("docs/a{i:02}.md"))
        .chain(["docs/z.md".to_string()])
        .collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "# A file\n")).collect();
    let root = repo("find-sort-cut", &files);
    let mut a = app(&root);
    open(&mut a, &root, "docs/z.md");
    open(&mut a, &root, "docs/a59.md");
    alt(&mut a, '/');
    typ(&mut a, "md");
    a.settle_find();
    let list = listed(&a, &root);
    assert_eq!(
        list.get(..2),
        Some(&["docs/a59.md".to_string(), "docs/z.md".to_string()][..]),
        "the recent files first, also after the limit of the paths"
    );
    let rest: Vec<String> = (0..48).map(|i| format!("docs/a{i:02}.md")).collect();
    assert_eq!(
        list.get(2..),
        Some(&rest[..]),
        "then by path, and the limit of the matches by path cuts the rest"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-61: in Code mode a file that is not text takes no place of the limit, also when its path
// sorts first.
#[tokio::test]
async fn a_file_that_is_not_text_takes_no_place_of_the_limit() {
    let names: Vec<String> = (0..51).map(|i| format!("src/c{i:02}.rs")).collect();
    let mut files: Vec<(&str, &str)> = names
        .iter()
        .map(|n| (n.as_str(), "fn main() {}\n"))
        .collect();
    files.push(("src/a.bin", "\0\0binary\0"));
    let root = repo("find-sort-binary", &files);
    let mut a = app(&root);
    alt(&mut a, '/');
    a.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    typ(&mut a, "src");
    a.settle_find();
    let want: Vec<String> = (0..50).map(|i| format!("src/c{i:02}.rs")).collect();
    assert_eq!(
        listed(&a, &root),
        want,
        "the binary file is no row and takes no place"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-61: only the files within the limit ask the runtime for their title, so a query that
// matches many code files reads no more of them than the limit.
#[tokio::test]
async fn only_the_files_within_the_limit_ask_for_their_title() {
    let names: Vec<String> = (0..120).map(|i| format!("src/c{i:03}.rs")).collect();
    let files: Vec<(&str, &str)> = names
        .iter()
        .map(|n| (n.as_str(), "fn main() {}\n"))
        .collect();
    let root = repo("find-sort-asked", &files);
    let mut a = app(&root);
    alt(&mut a, '/');
    a.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    typ(&mut a, "src");
    a.settle_find();
    assert_eq!(listed(&a, &root).len(), 50);
    let asked: BTreeSet<String> = a
        .titles_read()
        .iter()
        .map(|p| p.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    let want: BTreeSet<String> = (0..50).map(|i| format!("src/c{i:03}.rs")).collect();
    assert_eq!(
        asked, want,
        "the files within the limit ask, and no file after it"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The repository with `files`, and `settings` in the config of the test app.
fn with_settings(name: &str, files: &[(&str, &str)], settings: &str) -> (PathBuf, App) {
    let root = repo(name, files);
    fs::write(root.join("zendo-config.toml"), settings).unwrap();
    let a = app(&root);
    (root, a)
}

/// The line of the screen with the query and its buttons.
fn query_line(a: &mut App) -> String {
    draw(a, 140, 40)
        .into_iter()
        .find(|r| r.contains("[.*]"))
        .unwrap_or_default()
}

/// The order that the button after `[.*]` shows.
fn button(a: &mut App) -> &'static str {
    let line = query_line(a);
    match (line.contains("[.*] [rank]"), line.contains("[.*] [dir]")) {
        (true, false) => "rank",
        (false, true) => "dir",
        _ => panic!("no order button after [.*]: {line}"),
    }
}

/// A click on the order button.
fn click_order(a: &mut App) {
    draw(a, 140, 40);
    let r = a.screen().find_order().expect("the order button");
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: r.x + 1,
        row: r.y,
        modifiers: KeyModifiers::NONE,
    });
}

fn to_mode(a: &mut App, m: FindMode) {
    while query::docs(a).find_view().mode != m {
        key(a, KeyCode::Tab);
    }
}

/// The mode row of the panel.
fn mode_row(a: &mut App) -> String {
    draw(a, 140, 40)
        .into_iter()
        .find(|r| r.contains("Notes") && r.contains("All"))
        .unwrap_or_default()
}

// FIND-59, FIND-60: the open takes the order of the settings; a click on the button and
// `list.sort` switch it, run the search again and select the first row; the query and the mode
// keep it; the next open takes the settings again.
#[tokio::test]
async fn the_order_button_switches_and_selects_the_first_row() {
    let files = [
        ("b.md", "# B\n\nzebra\n\nzebra\n"),
        ("a/c.md", "# C\n\nzebra\n"),
    ];
    let (root, mut a) = with_settings("find-sort-button", &files, "[find]\nsort = \"dir\"\n");
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    assert_eq!(button(&mut a), "dir");
    assert_eq!(
        listed(&a, &root),
        vec!["a/c.md", "b.md"],
        "the order of the paths"
    );
    key(&mut a, KeyCode::Down);
    assert_eq!(query::docs(&a).find_view().sel, 1);
    click_order(&mut a);
    assert!(
        query::docs(&a).find_view().searching.is_some(),
        "the search runs again"
    );
    a.settle_find();
    assert_eq!(button(&mut a), "rank");
    assert_eq!(
        listed(&a, &root),
        vec!["b.md", "a/c.md"],
        "the most hits first"
    );
    assert_eq!(query::docs(&a).find_view().sel, 0, "the first row");
    typ(&mut a, " ");
    a.settle_find();
    assert_eq!(button(&mut a), "rank", "the query keeps the order");
    key(&mut a, KeyCode::Tab);
    assert_eq!(button(&mut a), "rank", "the mode keeps the order");
    alt(&mut a, 's');
    a.settle_find();
    assert_eq!(button(&mut a), "dir", "list.sort");
    key(&mut a, KeyCode::Esc);
    alt(&mut a, '/');
    a.settle_find();
    assert_eq!(button(&mut a), "dir", "the next open takes the settings");
    let _ = fs::remove_dir_all(&root);
}

/// The repository of the limits of rank: three files by path, `zebra-z.md` recent and `zebra-b.md`
/// with the most hits in its text, and two files by text only, `x.md` with more hits than `y.md`;
/// `limits` in `[find]`.
fn limited_by(name: &str, limits: &str) -> (PathBuf, App) {
    let five = "# B\n\nzebra\n\nzebra\n\nzebra\n\nzebra\n\nzebra\n";
    let files = [
        ("zebra-a.md", "# A\n"),
        ("zebra-b.md", five),
        ("zebra-z.md", "# Z\n"),
        ("x.md", "# X\n\nzebra\n\nzebra\n\nzebra\n"),
        ("y.md", "# Y\n\nzebra\n"),
    ];
    let (root, mut a) = with_settings(name, &files, &format!("[find]\n{limits}"));
    open(&mut a, &root, "zebra-z.md");
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    (root, a)
}

fn limited(name: &str) -> (PathBuf, App) {
    limited_by(name, "rank_by_path = 2\nrank_by_text = 1\n")
}

/// Select the last row of the list.
fn to_last(a: &mut App) {
    for _ in 0..query::docs(a).find_view().rows.len() {
        key(a, KeyCode::Down);
    }
}

// FIND-61, FIND-63, FIND-64: the limits of rank cut after the sort, and a file that the limit cut by
// path does not come back by its text; the counts show `+` and the last row searches more in the
// order of the paths.
#[tokio::test]
async fn rank_cuts_after_the_sort() {
    let (root, mut a) = limited("find-sort-rank-cut");
    assert_eq!(listed(&a, &root), vec!["zebra-z.md", "zebra-a.md", "x.md"]);
    let row = mode_row(&mut a);
    assert!(row.contains("Docs 3+") && row.contains("All 3+"), "{row}");
    let screen = draw(&mut a, 140, 40);
    assert!(
        screen
            .iter()
            .any(|l| l.contains("enter to search more in directory order")),
        "{screen:#?}"
    );
    to_last(&mut a);
    key(&mut a, KeyCode::Enter);
    a.settle_find();
    assert_eq!(button(&mut a), "dir");
    assert_eq!(query::docs(&a).find_view().sel, 0, "the first row");
    assert_eq!(
        listed(&a, &root),
        vec!["x.md", "y.md", "zebra-a.md", "zebra-b.md", "zebra-z.md"],
        "every match in the order of the paths"
    );
    let screen = draw(&mut a, 140, 40);
    assert!(
        !screen
            .iter()
            .any(|l| l.contains("to search more in directory order")),
        "dir has no limit of rank"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-61, FIND-63: the limit of the matches by path alone shows `+` and the row that searches more.
#[tokio::test]
async fn a_cut_by_path_alone_shows_more() {
    let (root, mut a) = limited_by(
        "find-sort-path-cut",
        "rank_by_path = 2\nrank_by_text = 50\n",
    );
    assert_eq!(
        listed(&a, &root),
        vec!["zebra-z.md", "zebra-a.md", "x.md", "y.md"]
    );
    let row = mode_row(&mut a);
    assert!(row.contains("Docs 4+") && row.contains("All 4+"), "{row}");
    assert!(query::docs(&a).find_view().more.is_some());
    let _ = fs::remove_dir_all(&root);
}

// FIND-63: a file past the limit that is neither markdown, nor code, nor included, and whose kind
// zendo has not read, does not make `+`.
#[tokio::test]
async fn a_file_of_no_known_text_past_the_limit_is_no_cut() {
    let (root, mut a) = with_settings(
        "find-sort-png-cut",
        &[
            ("src/a.rs", "fn main() {}\n"),
            ("src/b.png", "\u{1}PNG\0\0"),
        ],
        "[find]\nrank_by_path = 1\n",
    );
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Code);
    typ(&mut a, "src");
    a.settle_find();
    assert_eq!(listed(&a, &root), vec!["src/a.rs"]);
    let row = mode_row(&mut a);
    assert!(
        row.contains("Code 1 ") && query::docs(&a).find_view().more.is_none(),
        "{row}"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-62, FIND-75: dir lists the files up to a page of the mode in view, and asks for the titles of
// those files only; Code, with no file in that page, fills its page on the way to All.
#[tokio::test]
async fn dir_lists_one_page_of_the_mode_in_view() {
    let files = [
        ("a/b.md", "# B\n\nzebra\n"),
        ("a-c.md", "# C\n\nzebra\n"),
        ("d.md", "# D\n\nzebra\n"),
        ("e-zebra.txt", "zebra\n"),
    ];
    let (root, mut a) = with_settings(
        "find-sort-dir-page",
        &files,
        "[find]\nsort = \"dir\"\npage = 2\n",
    );
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["a/b.md", "a-c.md"],
        "a page of Docs"
    );
    let asked: BTreeSet<String> = a
        .titles_read()
        .iter()
        .map(|p| p.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    assert!(
        !asked.iter().any(|p| p == "d.md" || p == "e-zebra.txt"),
        "{asked:?}"
    );
    to_mode(&mut a, FindMode::Code);
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["e-zebra.txt"],
        "Code fills its page up to the end"
    );
    to_mode(&mut a, FindMode::All);
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["a/b.md", "a-c.md", "d.md", "e-zebra.txt"],
        "All shows every file up to the stop"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Files with their text.
type Files<'a> = &'a [(&'a str, &'a str)];

/// A repository with `files` and `settings` in its config, and a notes repo outside it with `notes`.
fn with_notes_repo(
    name: &str,
    (files, notes): (Files, Files),
    settings: &str,
) -> (PathBuf, PathBuf, App) {
    let root = repo(name, files);
    fs::write(root.join("zendo-config.toml"), settings).unwrap();
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-ui-{name}-repo-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (rel, text) in notes {
        fs::write(dir.join(rel), text).unwrap();
    }
    let a = App::new(core_app::Config {
        root: root.clone(),
        notes_dir: dir.clone(),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: Default::default(),
        offline: false,
        notes_repo: Some(NotesRepo {
            path: dir.clone(),
            machine: "m".into(),
            sync_seconds: 15,
        }),
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    })
    .unwrap();
    (root, dir, a)
}

// FIND-62, FIND-18: in dir a file `notes/x.md` of the repository and a note `x.md` of the notes repo
// have the same path to sort by, and both show.
#[tokio::test]
async fn dir_keeps_a_note_and_a_file_of_the_same_path() {
    let (root, notes, mut a) = with_notes_repo(
        "find-sort-dir-notes",
        (
            &[("notes/x-zebra.md", "# Doc\n")],
            &[("x-zebra.md", "# Note\n")],
        ),
        "[find]\nsort = \"dir\"\n",
    );
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::All);
    typ(&mut a, "zebra");
    a.settle_find();
    let got: Vec<PathBuf> = query::docs(&a)
        .find_view()
        .rows
        .iter()
        .map(|i| i.path.to_path_buf())
        .collect();
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got.contains(&root.join("notes/x-zebra.md")) && got.contains(&notes.join("x-zebra.md")),
        "{got:?}"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

// FIND-61, FIND-4: in rank a recent note of the notes repo outside the repository comes first among
// the matches by path, as a recent file of the repository does.
#[tokio::test]
async fn a_recent_note_of_the_notes_repo_comes_first() {
    let (root, notes, mut a) = with_notes_repo(
        "find-sort-recent-note",
        (
            &[("docs/x.md", "# X\n")],
            &[("a-zebra.md", "# A\n"), ("b-zebra.md", "# B\n")],
        ),
        "",
    );
    // The start can show a note, which counts as seen: b-zebra.md is opened last, after a-zebra.md.
    for name in ["a-zebra.md", "b-zebra.md"] {
        a.focus_on(Focus::Note);
        a.open_file(notes.join(name));
        a.tick();
    }
    until(&mut a, "the note is the most recent file", |a| {
        query::state(a)
            .recent
            .first()
            .is_some_and(|o| o.path.ends_with("b-zebra.md"))
    })
    .await;
    alt(&mut a, '/');
    to_mode(&mut a, FindMode::Notes);
    typ(&mut a, "zebra");
    a.settle_find();
    let got: Vec<PathBuf> = query::docs(&a)
        .find_view()
        .rows
        .iter()
        .map(|i| i.path.to_path_buf())
        .collect();
    assert_eq!(
        got,
        [notes.join("b-zebra.md"), notes.join("a-zebra.md")],
        "the recent note first"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

// FIND-70: the row that searches more has no preview and opens no file.
#[tokio::test]
async fn a_more_row_opens_no_file() {
    let (root, mut a) = limited("find-sort-more-row");
    draw(&mut a, 140, 40);
    to_last(&mut a);
    draw(&mut a, 140, 40);
    assert!(
        query::docs(&a)
            .find_view()
            .preview
            .and_then(|p| p.rows)
            .is_none()
            && query::docs(&a)
                .find_view()
                .preview
                .map(|p| p.note)
                .is_none(),
        "no preview"
    );
    key(&mut a, KeyCode::Enter);
    a.settle_find();
    assert!(
        query::overlays(&a).has(overlays::Overlay::Find),
        "the panel stays open"
    );
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join("zebra-z.md")),
        "no file opens"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-71: the filter of the file tree has `[.*]` and no order button, and `list.sort` does nothing
// there.
#[tokio::test]
async fn the_tree_filter_has_no_order_button() {
    let root = repo(
        "find-sort-tree-filter",
        &[("docs/a-1.md", "# A\n"), ("docs/b-2.md", "# B\n")],
    );
    let mut a = app(&root);
    alt(&mut a, 'b');
    draw(&mut a, 140, 40);
    key(&mut a, KeyCode::Char('`'));
    typ(&mut a, "a-");
    let line = query_line(&mut a);
    assert!(
        !line.contains("[rank]") && !line.contains("[dir]"),
        "{line}"
    );
    assert!(a.screen().find_order().is_none(), "no button to click");
    let rows = |a: &App| {
        query::docs(a)
            .tree_view()
            .rows
            .iter()
            .map(|r| r.rel.display().to_string())
            .collect::<Vec<_>>()
    };
    let before = rows(&a);
    alt(&mut a, 's');
    assert!(
        query::docs(&a).tree_view().filter.is_some(),
        "the filter stays"
    );
    assert_eq!(rows(&a), before, "list.sort does nothing");
    let _ = fs::remove_dir_all(&root);
}

// FIND-72, FIND-54: a file of two modes shows in All one time, as its first row in rank: by path,
// before the files with more hits in the text. A regression guard: the code of FIND-54 already did
// this before the order button came.
#[tokio::test]
async fn all_shows_the_first_row_of_a_file() {
    let files = [
        ("zebra.md", "# Z\n\nzebra\n"),
        ("x.md", "# X\n\nzebra\n\nzebra\n\nzebra\n"),
    ];
    let (root, mut a) = with_settings(
        "find-sort-all-first",
        &files,
        "[find.code]\ninclude = { glob = [\"z*.md\"] }\n",
    );
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    to_mode(&mut a, FindMode::Code);
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["zebra.md"],
        "the file is in Code too"
    );
    to_mode(&mut a, FindMode::All);
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["zebra.md", "x.md"],
        "one row, by path first"
    );
    assert!(
        query::docs(&a).find_view().rows[0].snippets.is_empty(),
        "the row by path shows no text"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-68: while the order is dir, a row marks the match in its path and shows up to two lines of
// the matches in its text.
#[tokio::test]
async fn a_dir_row_marks_the_path_and_shows_the_text() {
    let files = [
        ("a/b.md", "# B\n\nzebra\n"),
        ("a-c.md", "# C\n\nzebra\n"),
        ("zebra.md", "# Z\n\nzebra 1\n\nzebra 2\n\nzebra 3\n"),
    ];
    let (root, mut a) = with_settings("find-sort-dir-row", &files, "[find]\nsort = \"dir\"\n");
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["a/b.md", "a-c.md", "zebra.md"],
        "the order of the paths, folder by folder"
    );
    let items = query::docs(&a).find_view().rows;
    assert!(
        items[0].path_hits.is_empty() && items[0].snippets.len() == 1,
        "a match in the text only"
    );
    assert_eq!(items[2].path_hits, vec![(0, 5)], "the match in the path");
    assert_eq!(items[2].snippets.len(), 2, "up to two lines of the text");
    let screen = draw(&mut a, 140, 40);
    assert!(
        screen.iter().any(|l| l.contains("zebra 1"))
            && !screen.iter().any(|l| l.contains("zebra 3")),
        "{screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-13, FIND-59: on a narrow panel the buttons stay inside the query line after the prompt and
// do not cover each other; the order button goes first when the line has no room for it.
#[tokio::test]
async fn the_buttons_fit_a_narrow_panel() {
    let root = repo("find-sort-narrow", &[("a.md", "# A\n")]);
    let mut a = app(&root);
    alt(&mut a, '/');
    let mut only_regex = false;
    for w in 8u16..=40 {
        let lines = draw(&mut a, w, 30);
        let (regex, order) = (a.screen().find_regex(), a.screen().find_order());
        only_regex |= regex.is_some() && order.is_none();
        if w == 40 {
            assert!(regex.is_some() && order.is_some(), "40: both buttons");
        }
        // A line with no room has no button.
        let Some(y) = regex.or(order).map(|r| usize::from(r.y)) else {
            continue;
        };
        let line: Vec<char> = lines[y].chars().collect();
        let slash = line
            .iter()
            .position(|c| *c == '/')
            .unwrap_or_else(|| panic!("{w}: the prompt is covered: {:?}", lines[y]));
        for r in [regex, order].into_iter().flatten() {
            assert!(
                usize::from(r.x) > slash + 1 && r.right() <= w,
                "{w}: {r:?} covers the prompt or leaves the line: {:?}",
                lines[y]
            );
        }
        if let (Some(r), Some(o)) = (regex, order) {
            assert!(r.right() < o.x, "{w}: the buttons overlap: {:?}", lines[y]);
        }
    }
    assert!(
        only_regex,
        "a width with room for [.*] only shows [.*] without the order button"
    );
    let _ = fs::remove_dir_all(&root);
}
