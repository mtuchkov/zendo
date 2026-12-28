//! Flows of the file tree, the chat and the note pane, through keys and a test terminal.
use crate::common;
use crate::common::docs_mode;
use common::{app, ctrl, draw, key, repo, typ, until};
use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo::core::agent;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, fit, info, overlays, wake};
use zendo::core::docs;
use zendo::core::shared::agent::Event;
use zendo::core::shared::file_prompt::FilePrompt;
use zendo::core::shared::read_place;
use zendo::core::shared::state::Recap;
use zendo::core::shared::tree::{Kind, View as TreeView};
use zendo::core::shared::{FolderCount, Keep};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::Driver;
use zendo_test_support::test_folder;

const NOTE: &str = "docs/notes/2026-11-12-idea.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            NOTE,
            "# Idea\n\nThe first paragraph of the idea.\n\nThe second **bold** paragraph.\n\n| A | B |\n|---|---|\n| one | two |\n",
        ),
        ("docs/zendo/zendo.md", "# Zendo\n"),
        ("docs/zendo/notes.md", "# Notes\n"),
    ]
}

/// An app with the file tree open and in focus, every folder open (FILES-57), and the row of
/// `rel` selected.
fn in_tree(root: &Path, rel: &str) -> Driver {
    let mut a = app(root);
    a.toggle_tree();
    draw(&mut a, 140, 30);
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_expand_all());
    let at = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .position(|r| r.rel.ends_with(rel))
        .unwrap_or_else(|| panic!("{rel} in the tree"));
    a.tree(docs::Msg::tree_select_row(at));
    a
}

// FILES-14, FILES-16: `m` asks for a folder in the line of the status bar, and moves the file.
#[test]
fn m_moves_a_file_to_a_folder() {
    let root = repo("flow-move", &files());
    let mut a = in_tree(&root, "zendo/notes.md");
    key(&mut a, KeyCode::Char('m'));
    assert!(matches!(
        query::docs(&a).library_view().prompt,
        Some(FilePrompt::Move(..))
    ));
    let screen = draw(&mut a, 140, 30);
    assert!(
        screen[29].contains("MOVE") && screen[29].contains("docs/zendo"),
        "the last row: {}",
        screen[29]
    );
    (0..10).for_each(|_| key(&mut a, KeyCode::Backspace));
    typ(&mut a, "docs/old");
    key(&mut a, KeyCode::Enter);
    assert!(root.join("docs/old/notes.md").is_file() && !root.join("docs/zendo/notes.md").exists());
    let _ = fs::remove_dir_all(&root);
}

// FILES-18: `f4` starts with the folder of the selection; `tab` completes a folder name.
#[test]
fn f4_starts_in_the_folder_of_the_selection_and_tab_completes() {
    let root = repo("flow-new", &files());
    let mut a = in_tree(&root, "zendo/notes.md");
    key(&mut a, KeyCode::F(4));
    assert_eq!(
        query::docs(&a).library_view().prompt.cloned(),
        Some(FilePrompt::NewFolder("docs/zendo/".into()))
    );
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::F(3));
    (0..11).for_each(|_| key(&mut a, KeyCode::Backspace));
    typ(&mut a, "docs/zen");
    key(&mut a, KeyCode::Tab);
    assert_eq!(
        query::docs(&a).library_view().prompt.cloned(),
        Some(FilePrompt::NewFile("docs/zendo/".into()))
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-18, FILES-19 (issue #80): `f3` on a folder and a name with `.md` make a file from the
// template of the folder, and the tree shows it as a file, not as a folder.
#[test]
fn f3_with_a_markdown_name_makes_a_file_not_a_folder() {
    let mut with_template = files();
    with_template.push((
        "project-structure.toml",
        "[project]\nname = \"t\"\n[[entry]]\npath = \"docs/zendo\"\nmain = true\ntemplate = \"docs/spec.md\"\n",
    ));
    with_template.push(("docs/spec.md", "# Title\n\n## Requirements\n"));
    let root = repo("flow-new-md", &with_template);
    let mut a = in_tree(&root, "docs/zendo");
    key(&mut a, KeyCode::F(3));
    assert_eq!(
        query::docs(&a).library_view().prompt.cloned(),
        Some(FilePrompt::NewFile("docs/zendo/".into()))
    );
    typ(&mut a, "at-spec.md");
    key(&mut a, KeyCode::Enter);
    let made = root.join("docs/zendo/at-spec.md");
    assert!(made.is_file(), "{} is a file", made.display());
    let text = fs::read_to_string(&made).unwrap();
    assert!(
        text.contains("# At spec\n") && text.contains("## Requirements"),
        "{text}"
    );
    a.tree(docs::Msg::tree_scan_again());
    a.settle();
    let tree = query::docs(&a).tree_view();
    let row = tree
        .rows
        .iter()
        .find(|r| r.rel == Path::new("docs/zendo/at-spec.md"));
    assert_eq!(
        row.map(|r| r.kind.clone()),
        Some(Kind::File),
        "the row of the new file"
    );
    let _ = fs::remove_dir_all(&root);
}

/// An app with the text view of the tree, which shows every folder (FILES-17), and the folder
/// `rel` selected.
fn on_folder(root: &Path, rel: &str) -> Driver {
    reselect(app(root), rel)
}

/// The app `a` with the text view of the tree in focus, and the folder `rel` selected.
fn reselect(a: Driver, rel: &str) -> Driver {
    reselect_in(a, rel, TreeView::Text)
}

/// The app `a` with the view `view` of the tree in focus, and the folder `rel` selected.
fn reselect_in(mut a: Driver, rel: &str, view: TreeView) -> Driver {
    if !query::state(&a).tree {
        a.toggle_tree();
    }
    a.settle();
    a.tree(docs::Msg::tree_show_view(view));
    a.tree(docs::Msg::tree_scan_again());
    a.settle();
    draw(&mut a, 140, 30);
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal(rel.into()));
    let tree = query::docs(&a).tree_view();
    let picked = tree
        .rows
        .get(tree.sel)
        .map(|r| (r.rel.clone(), r.kind.clone()));
    assert!(
        matches!(&picked, Some((at, Kind::Dir { .. })) if at == Path::new(rel)),
        "the tree selects the folder {rel}: {picked:?}"
    );
    a
}

// FILES-126 (issue #80): `delete` on an empty folder asks, and `y` deletes the folder.
#[test]
fn delete_and_yes_delete_an_empty_folder() {
    let root = repo("flow-del-dir", &files());
    fs::create_dir_all(root.join("docs/zendo/at-spec.md")).unwrap();
    let mut a = on_folder(&root, "docs/zendo/at-spec.md");
    key(&mut a, KeyCode::Delete);
    assert_eq!(
        query::docs(&a).library_view().prompt.cloned(),
        Some(FilePrompt::DeleteFolder {
            rel: "docs/zendo/at-spec.md".into(),
            keep: Some(Keep::Trash)
        })
    );
    key(&mut a, KeyCode::Char('y'));
    assert!(
        !root.join("docs/zendo/at-spec.md").exists(),
        "the folder is gone"
    );
    assert!(root.join("docs/zendo/zendo.md").is_file());
    let _ = fs::remove_dir_all(&root);
}

/// The first question on the folder `docs/zendo`, which holds `inner/` and `picture.bin` too, and
/// its `y`, on a clock that moves only when the test lets time pass.
fn asked_twice(name: &str) -> (PathBuf, Driver) {
    let root = repo(name, &files());
    fs::create_dir_all(root.join("docs/zendo/inner")).unwrap();
    fs::write(root.join("docs/zendo/picture.bin"), [0u8, 159, 146, 150]).unwrap();
    let mut a = on_folder(&root, "docs/zendo");
    a.freeze();
    key(&mut a, KeyCode::Delete);
    key(&mut a, KeyCode::Char('y'));
    (root, a)
}

fn second_question(a: &Driver) -> Option<FolderCount> {
    match query::docs(a).library_view().prompt {
        Some(FilePrompt::DeleteAll { count, .. }) => *count,
        _ => None,
    }
}

// FILES-127, FILES-133 (issue #80): a folder with files asks a second question with its count;
// a `y` within 2 s of it is dropped and starts the wait again, and a `y` 2 s after the last one
// deletes the folder with all that it holds.
#[test]
fn a_folder_with_files_asks_twice_and_goes_whole() {
    let (root, mut a) = asked_twice("flow-del-full");
    let count = second_question(&a).expect("the second question");
    assert_eq!((count.files, count.folders, count.hidden), (3, 1, 1));
    let screen = draw(&mut a, 140, 30);
    assert!(
        screen[29].contains("DELETE ALL")
            && screen[29].contains("zendo/ holds 3 files and 1 folder, 1 not shown in the tree"),
        "the last row: {}",
        screen[29]
    );
    // VIEW-11: the `y` of the key hint comes at a wake.
    let wake_at = |a: &Driver| {
        let timers = wake::timers(a);
        timers
            .into_iter()
            .find(|(name, _)| *name == "delete question")
            .and_then(|(_, at)| at)
    };
    assert!(
        wake_at(&a).is_some(),
        "the y of the question waits for a wake"
    );
    a.pass(Duration::from_millis(1999));
    key(&mut a, KeyCode::Char('y'));
    assert!(root.join("docs/zendo/zendo.md").is_file(), "a y too early");
    assert!(second_question(&a).is_some(), "the question stays");
    // The early `y` starts the wait again (FILES-133).
    a.pass(Duration::from_millis(1999));
    assert!(wake_at(&a).is_some(), "the y still waits");
    a.pass(Duration::from_millis(1));
    assert!(wake_at(&a).is_none(), "the wake came");
    let screen = draw(&mut a, 140, 30);
    assert!(
        screen[29].contains("delete all? y / n"),
        "the last row: {}",
        screen[29]
    );
    key(&mut a, KeyCode::Char('y'));
    assert!(!root.join("docs/zendo").exists(), "the folder is gone");
    assert!(root.join(NOTE).is_file(), "the files beside stay");
    let _ = fs::remove_dir_all(&root);
}

// FILES-127 (issue #80): in the docs view, which shows markdown files, the count names a code file
// in the folder as not shown in the tree; the text view shows it.
#[test]
fn the_count_follows_the_view_of_the_tree() {
    let root = repo("flow-del-view", &files());
    fs::write(root.join("docs/zendo/run.rs"), "fn main() {}\n").unwrap();
    for (view, hidden) in [(TreeView::Docs, 1), (TreeView::Text, 0)] {
        let mut a = reselect_in(app(&root), "docs/zendo", view);
        a.freeze();
        key(&mut a, KeyCode::Delete);
        key(&mut a, KeyCode::Char('y'));
        let count = second_question(&a).expect("the second question");
        assert_eq!((count.files, count.hidden), (3, hidden), "{view:?}");
    }
    let _ = fs::remove_dir_all(&root);
}

// FILES-133 (issue #80): with the help open over a ready second question, a held `y` closes the
// help and its next press, which a terminal sends for a held key, does not delete the folder.
#[test]
fn a_held_yes_that_closes_the_help_keeps_the_folder() {
    let (root, mut a) = asked_twice("flow-del-help");
    assert!(second_question(&a).is_some(), "the second question");
    a.pass(Duration::from_secs(2));
    key(&mut a, KeyCode::F(1));
    assert!(
        query::overlays(&a).has(overlays::Overlay::Help),
        "the help opens over the question"
    );
    key(&mut a, KeyCode::Char('y'));
    assert!(
        !query::overlays(&a).has(overlays::Overlay::Help),
        "y closes the help"
    );
    key(&mut a, KeyCode::Char('y'));
    assert!(
        root.join("docs/zendo/zendo.md").is_file(),
        "the folder stays"
    );
    assert!(second_question(&a).is_some(), "the question stays");
    let _ = fs::remove_dir_all(&root);
}

/// New text in the note `docs/zendo/notes.md`, the delete of `docs/zendo`, its first `y` and the
/// wait of 2 s of the second question, in which the save after a pause of 1.5 s runs. Where
/// `locked`, the folder has no write right, so that the save fails.
fn typed_then_delete(root: &Path, locked: bool) -> Driver {
    let mut a = app(root);
    a.open_file(root.join("docs/zendo/notes.md"));
    a.focus_on(Focus::Note);
    a.freeze();
    draw(&mut a, 140, 30);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    typ(&mut a, "more ");
    let mut a = reselect(a, "docs/zendo");
    if locked {
        fs::set_permissions(root.join("docs/zendo"), Permissions::from_mode(0o555)).unwrap();
    }
    key(&mut a, KeyCode::Delete);
    key(&mut a, KeyCode::Char('y'));
    a.pass(Duration::from_secs(2));
    key(&mut a, KeyCode::Char('y'));
    a
}

// FILES-129 (issue #80): a folder with a file whose text no save could write stays whole, and the
// status bar names the file.
#[test]
fn a_folder_with_unsaved_text_stays() {
    // Setup: a folder with no write right that an interrupted run left gets it back, so that the
    // setup of `repo` removes it.
    let left = env::temp_dir().join(format!("zendo-ui-flow-del-unsaved-{}", test_folder::tag()));
    let _ = fs::set_permissions(left.join("docs/zendo"), Permissions::from_mode(0o755));
    let root = repo("flow-del-unsaved", &files());
    let a = typed_then_delete(&root, true);
    fs::set_permissions(root.join("docs/zendo"), Permissions::from_mode(0o755)).unwrap();
    assert!(
        root.join("docs/zendo/zendo.md").is_file(),
        "the folder stays"
    );
    let said = query::status(&a).view().said.unwrap_or_default();
    assert!(
        said.contains("unsaved text in docs/zendo/notes.md"),
        "{said}"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-130, FILES-133 (issue #80): text that the save writes while the second question waits
// changes the folder: nothing is deleted, the folder is counted again and the question asks again,
// and says why.
#[test]
fn text_saved_in_the_wait_counts_the_folder_again() {
    let root = repo("flow-del-saved", &files());
    let mut a = typed_then_delete(&root, false);
    let text = fs::read_to_string(root.join("docs/zendo/notes.md")).unwrap();
    assert!(text.contains("more "), "the save wrote the text: {text}");
    assert!(
        root.join("docs/zendo/zendo.md").is_file(),
        "the folder stays"
    );
    assert!(second_question(&a).is_some(), "the question asks again");
    // The question says why, in the line of the status bar that it takes.
    let screen = draw(&mut a, 140, 30);
    assert!(
        screen[29].contains("zendo/ changed since the question and holds"),
        "the last row: {}",
        screen[29]
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-11: `esc` in the name filter shows the tree with the match selected.
#[test]
fn esc_in_the_filter_keeps_the_match_selected() {
    let root = repo("flow-find", &files());
    let mut a = in_tree(&root, "zendo/zendo.md");
    key(&mut a, KeyCode::Char('/'));
    typ(&mut a, "notes");
    key(&mut a, KeyCode::Down);
    let picked = query::docs(&a).tree_view().rows[query::docs(&a).tree_view().sel]
        .rel
        .clone();
    key(&mut a, KeyCode::Esc);
    assert!(query::docs(&a).tree_view().filter.is_none());
    assert_eq!(
        query::docs(&a).tree_view().rows[query::docs(&a).tree_view().sel].rel,
        picked
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-15: `a` in the tree adds the file to the chat; the focus stays in the tree.
#[tokio::test]
async fn a_in_the_tree_adds_the_file_to_the_chat() {
    let root = repo("flow-attach", &files());
    let mut a = in_tree(&root, "zendo/zendo.md");
    key(&mut a, KeyCode::Char('a'));
    assert_eq!(query::focus(&a), Focus::Tree);
    assert!(
        common::input::chips(&a)
            .last()
            .is_some_and(|label| common::input::chip_file(&a, label).is_some())
    );
    assert!(
        common::input::text(&a).contains("endo/zendo.md"),
        "{}",
        common::input::text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-22: the width keys change the text column and keep it for the repository.
#[test]
fn the_width_keys_change_the_text_column() {
    let root = repo("flow-width", &files());
    let mut a = app(&root);
    let w = info::column_width(&a);
    a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
    assert_eq!(info::column_width(&a), w + 4);
    a.on_key(KeyEvent::new(KeyCode::Char('-'), KeyModifiers::ALT));
    a.on_key(KeyEvent::new(KeyCode::Char('-'), KeyModifiers::ALT));
    assert_eq!(info::column_width(&a), w - 4);
    assert_eq!(
        info::column_width(&app(&root)),
        w - 4,
        "kept for the repository"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-22, CLAUDE-23: `@` and a part of a name add a file chip; the arrows and backspace take it whole.
#[tokio::test]
async fn at_adds_a_file_chip_that_moves_and_goes_as_one() {
    let root = repo("flow-at", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "see @zend");
    assert!(
        common::input::at_hits(&a).is_some_and(|hits| hits[0].ends_with("zendo/zendo.md")),
        "{:?}",
        common::input::at_hits(&a)
    );
    key(&mut a, KeyCode::Tab);
    let text = common::input::text(&a);
    assert!(text.starts_with("see ⟦endo/zendo.md⟧ "), "{text}");
    key(&mut a, KeyCode::Left);
    key(&mut a, KeyCode::Left);
    assert_eq!(
        common::input::cursor(&a).1,
        4,
        "one left over the space, one over the whole chip"
    );
    key(&mut a, KeyCode::Right);
    key(&mut a, KeyCode::Backspace);
    assert_eq!(common::input::text(&a), "see  ");
    assert!(common::input::chips(&a).is_empty());
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-42, CLAUDE-41, CLAUDE-61: a paste of many lines is a chip that starts with the text and
// says its lines; it brings the text as context. A short paste is text.
#[tokio::test]
async fn a_pasted_text_is_a_chip_that_starts_with_its_text() {
    let root = repo("flow-paste", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "why");
    a.on_paste("fn main() {\n    panic!(\"no\");\n}\n".into());
    assert_eq!(common::input::text(&a), "why ⟦fn main() { pan… · 3 lines⟧ ");
    let ctx = common::input::chip_text(&a, &common::input::chips(&a)[0]).unwrap_or_default();
    // The source line names no label: a label has marks (CLAUDE-61).
    assert!(
        ctx.starts_with("Text that the user pasted:") && ctx.contains("    panic!(\"no\");"),
        "{ctx}"
    );
    key(&mut a, KeyCode::Backspace);
    key(&mut a, KeyCode::Backspace);
    assert!(
        common::input::chips(&a).is_empty(),
        "backspace removes the chip as one unit"
    );
    a.on_paste("short".into());
    assert_eq!(common::input::text(&a), "why short");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-20, CLAUDE-41, CLAUDE-42: xterm and GNOME Terminal send each line end of a paste as `\r`
// (issue #77). The chip says the true number of lines and holds the lines of the paste.
#[tokio::test]
async fn a_paste_with_carriage_returns_is_a_chip_of_its_lines() {
    let root = repo("flow-paste-cr", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    let lines = [
        "# Loopback entries; do not change.",
        "# For historical reasons, localhost precedes localhost.localdomain:",
        "127.0.0.1   localhost localhost.localdomain localhost4 localhost4.localdomain4",
        "::1         localhost localhost.localdomain localhost6 localhost6.localdomain6",
    ];
    a.on_paste(format!("{}\r", lines.join("\r")));
    assert_eq!(common::input::text(&a), "⟦# Loopback entr… · 4 lines⟧ ");
    let ctx = common::input::chip_text(&a, &common::input::chips(&a)[0]).unwrap_or_default();
    let quoted: Vec<String> = lines.iter().map(|l| format!("> {l}")).collect();
    assert_eq!(
        ctx,
        format!("Text that the user pasted:\n{}", quoted.join("\n")),
        "the chip holds the lines of the paste and nothing else"
    );
    a.on_paste("first\r\nsecond".into());
    let text = common::input::text(&a);
    assert!(
        text.ends_with("⟦first second · 2 lines⟧ "),
        "a Windows line end is one line end: {text}"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-25, NOTE-27: ctrl-shift-s shows the arrow and puts the chip of the place in the input; the end of the answer removes it.
#[tokio::test]
async fn say_marks_the_place_until_the_answer_ends() {
    let root = repo("flow-say", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    ctrl_shift(&mut a, 's');
    assert_eq!(
        common::input::text(&a),
        "⟦write here :3⟧ ",
        "a chip with the line of the mark"
    );
    assert!(
        common::input::chip_text(&a, &common::input::chips(&a)[0])
            .is_some_and(|c| c.contains("line 3"))
    );
    a.focus_on(Focus::Note);
    let screen = draw(&mut a, 120, 30);
    let row = screen
        .iter()
        .find(|r| r.contains("The first paragraph"))
        .unwrap();
    assert!(
        row.find('→').unwrap() < row.find("The first").unwrap(),
        "the arrow is left of the line: {row}"
    );
    a.focus_on(Focus::Claude);
    typ(&mut a, "an idea");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the answer at the mark", |a| {
        query::docs(a).say_mark().is_none()
    })
    .await;
    ctrl(&mut a, 'h');
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Esc);
    assert!(query::docs(&a).say_mark().is_none(), "esc in the note");
    let _ = fs::remove_dir_all(&root);
}

/// The note pane shows the mark of "say it here" at the line "The first paragraph", and the chat
/// input holds its chip.
fn say_at_the_first_paragraph(a: &mut Driver) {
    a.focus_on(Focus::Note);
    let at = common::shown(a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    ctrl_shift(a, 's');
    assert!(query::docs(a).say_mark().is_some(), "the mark is on");
}

/// No turn runs in the thread of the mark, and no question waits.
fn idle(a: &Driver) -> bool {
    let key = info::key(a);
    query::agent(a)
        .threads()
        .get(&key)
        .is_some_and(|t| t.busy().is_none() && t.queue().is_empty())
}

// NOTE-25, NOTE-27: the mark waits for the answer to its own question: the end of a turn that ran
// before the user sent that question leaves the mark, and the end of the answer removes it.
#[tokio::test]
async fn say_keeps_the_mark_while_an_earlier_turn_ends() {
    let root = repo("flow-say-earlier", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "what is in it");
    key(&mut a, KeyCode::Enter);
    say_at_the_first_paragraph(&mut a);
    until(&mut a, "the end of the earlier turn", idle).await;
    assert!(
        query::docs(&a).say_mark().is_some(),
        "the end of the earlier turn leaves the mark"
    );
    a.focus_on(Focus::Claude);
    typ(&mut a, "an idea");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the answer at the mark", idle).await;
    assert!(
        query::docs(&a).say_mark().is_none(),
        "the end of the answer at the mark removes it"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-27: when the agent exits, no answer can end the mark: the mark goes with the agent.
#[tokio::test]
async fn say_ends_the_mark_when_the_agent_exits() {
    let root = repo("flow-say-exit", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    say_at_the_first_paragraph(&mut a);
    a.on_agent(Event::Exited {
        text: "agent stopped".into(),
    });
    assert!(query::docs(&a).say_mark().is_none());
    let _ = fs::remove_dir_all(&root);
}

// NOTE-28, NOTE-30: write mode keeps the char of the cursor, shows only its line as source, and a
// table keeps its borders but for the row of the cursor.
#[test]
fn write_mode_keeps_the_char_and_shows_only_the_cursor_line_as_source() {
    let root = repo("flow-write", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The second bold"))
        .unwrap();
    let col = "The second ".len();
    a.reader(docs::Msg::read_place(row, col));
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    let line = &query::docs(&a).edit_lines()[query::docs(&a).edit_cursor().0];
    assert_eq!(
        &line[query::docs(&a).edit_cursor().1..query::docs(&a).edit_cursor().1 + 4],
        "bold",
        "{line}"
    );
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen
            .iter()
            .any(|r| r.contains("The second **bold** paragraph.")),
        "the cursor line is source"
    );
    assert!(
        screen.iter().any(|r| r.contains("│ one │ two │")),
        "the table keeps its borders"
    );
    let (row, col) = (
        query::docs(&a)
            .edit_lines()
            .iter()
            .position(|l| l.starts_with("| one"))
            .unwrap(),
        query::docs(&a).edit_cursor().1,
    );
    a.editor(docs::Msg::editor_cursor(row, col));
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen.iter().any(|r| r.contains("| one | two |"))
            && screen.iter().any(|r| r.contains("│ A   │ B   │")),
        "only the row of the cursor is source"
    );
    let row = query::docs(&a)
        .edit_lines()
        .iter()
        .position(|l| l.starts_with("The second"))
        .unwrap();
    a.editor(docs::Msg::editor_cursor(row, "The second **".len()));
    key(&mut a, KeyCode::Esc);
    draw(&mut a, 120, 30);
    assert_eq!(
        &common::shown(&a, read_place::Pass::Front).text[query::docs(&a).read_cursor().0]
            [query::docs(&a).read_cursor().1..query::docs(&a).read_cursor().1 + 4],
        "bold"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-29: typing past the text column breaks the line at a word, in the file.
#[test]
fn typing_past_the_column_breaks_the_line() {
    let root = repo("flow-wrap", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    a.editor(docs::Msg::editor_cursor(
        query::docs(&a).edit_cursor().0,
        usize::MAX,
    ));
    typ(
        &mut a,
        " And it goes on with more words, so many that the line is longer than the text column.",
    );
    key(&mut a, KeyCode::Esc);
    let text = fs::read_to_string(root.join(NOTE)).unwrap();
    let longest = text.lines().map(|l| l.chars().count()).max().unwrap();
    assert!(
        longest <= fit::text_width(&a),
        "{longest} > {}: {text}",
        fit::text_width(&a)
    );
    assert!(text.contains("The first paragraph of the idea. And it goes on"));
    let _ = fs::remove_dir_all(&root);
}

// NOTE-31: write mode wraps a paragraph as read mode does, and keeps the head of the note (title,
// date, recap) where read mode has it. Only the line of the cursor shows as source.
#[test]
fn write_mode_wraps_as_read_mode_and_keeps_the_head() {
    let long = "# Wrap\n\nA zendo is the hall where Zen practitioners sit for zazen, seated meditation.\nDeep thinking about the architecture of a project feels much the same: you sit\nwith a problem until it settles. zendo is a minimal, distraction-free place for\nthat work.\n";
    let root = repo("flow-wrap-same", &[("docs/notes/2026-11-12-wrap.md", long)]);
    let rel = "docs/notes/2026-11-12-wrap.md";
    let recap = Recap {
        text: "- Decides: the hall.".into(),
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    common::saved(&root, |s| s.file(rel).recap = Some(recap));
    let mut a = app(&root);
    let read = draw(&mut a, 100, 30);
    let row = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("A zendo is"))
        .unwrap();
    a.reader(docs::Msg::read_place(row, 0));
    key(&mut a, KeyCode::Char('i'));
    let write = draw(&mut a, 100, 30);
    let trim = |s: &Vec<String>| {
        s.iter()
            .map(|l| l.trim_end().to_string())
            .collect::<Vec<_>>()
    };
    let (read, write) = (trim(&read), trim(&write));
    let at = |screen: &Vec<String>, s: &str| screen.iter().position(|l| l.contains(s));
    assert_eq!(
        at(&read, "Wrap"),
        at(&write, "Wrap"),
        "the title stays in place"
    );
    assert!(at(&write, "RECAP").is_some(), "write mode keeps the recap");
    assert_eq!(at(&read, "RECAP"), at(&write, "RECAP"));
    // The lines after the cursor line wrap as in read mode: no row ends with a lone word.
    let after = |screen: &Vec<String>| {
        screen
            .iter()
            .skip_while(|l| !l.contains("Deep thinking"))
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(
        after(&write)
            .iter()
            .all(|l| l.split_whitespace().count() > 2),
        "{:#?}",
        after(&write)
    );
    let _ = fs::remove_dir_all(&root);
}

fn ctrl_shift(app: &mut Driver, c: char) {
    app.on_key(KeyEvent::new(
        KeyCode::Char(c.to_ascii_uppercase()),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    ));
}

// NOTE-25, NOTE-18: say here, ask and add to chat work in write mode too.
#[tokio::test]
async fn say_and_add_to_chat_work_in_write_mode() {
    let root = repo("flow-write-keys", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    ctrl_shift(&mut a, 's');
    assert!(
        common::input::text(&a).starts_with("⟦write here :3⟧"),
        "{}",
        common::input::text(&a)
    );
    a.focus_on(Focus::Note);
    let screen = draw(&mut a, 120, 30);
    let row = screen
        .iter()
        .find(|r| r.contains("The first paragraph"))
        .unwrap();
    assert!(
        row.find('→').unwrap() < row.find("The first").unwrap(),
        "the arrow in write mode: {row}"
    );
    a.editor(docs::Msg::editor_end_say());
    a.composer(agent::Msg::input_take_text);
    a.composer(agent::Msg::input_clear_chips);
    ctrl_shift(&mut a, 'a');
    let label = common::input::chips(&a).pop().expect("the line as a chip");
    assert!(label.contains("The first parag"), "{label}");
    assert!(
        common::input::chip_text(&a, &label)
            .unwrap_or_default()
            .contains("> The first paragraph of the idea.")
    );
    let _ = fs::remove_dir_all(&root);
}

// The status bar names the four cursor keys and the four select keys at once.
#[test]
fn the_status_bar_names_hjkl() {
    let root = repo("flow-hints", &files());
    // With a structure file: no warning takes the room of the hints.
    fs::write(
        root.join("project-structure.toml"),
        "[project]\nname = \"x\"\n",
    )
    .unwrap();
    let mut a = app(&root);
    let screen = draw(&mut a, 160, 30);
    let bar = screen.iter().rev().find(|r| r.contains("READ")).unwrap();
    assert!(
        bar.contains("h/j/k/l cursor") && bar.contains("^⇧h/j/k/l select"),
        "{bar}"
    );
    // The keys that work in every terminal come first.
    for hint in ["alt-s say here", "alt-a to chat", "alt-b files", "c chat"] {
        assert!(bar.contains(hint), "{hint}: {bar}");
    }
    key(&mut a, KeyCode::Char('i'));
    let screen = draw(&mut a, 160, 30);
    let bar = screen.iter().rev().find(|r| r.contains("WRITE")).unwrap();
    for hint in ["^g chat", "alt-a to chat", "alt-s say here", "alt-b files"] {
        assert!(bar.contains(hint), "{hint}: {bar}");
    }
    let _ = fs::remove_dir_all(&root);
}

// NOTE-17: alt-shift and h or l selects a word in read mode, and in the chat input.
#[tokio::test]
async fn alt_shift_selects_words_in_read_mode_and_the_chat() {
    let root = repo("flow-words", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    let col = 0;
    a.reader(docs::Msg::read_place(row, col));
    let alt_shift = KeyModifiers::ALT | KeyModifiers::SHIFT;
    a.on_key(KeyEvent::new(KeyCode::Char('L'), alt_shift));
    a.on_key(KeyEvent::new(KeyCode::Char('L'), alt_shift));
    assert_eq!(
        query::docs(&a).read_cursor().1,
        "The first ".len(),
        "two words to the right"
    );
    a.on_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
    assert_eq!(
        a.clip(),
        Some("The first p"),
        "the selection ends on the cursor char"
    );
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "one two");
    a.on_key(KeyEvent::new(KeyCode::Char('H'), alt_shift));
    assert_eq!(common::input::selection(&a).as_deref(), Some("two"));
    let _ = fs::remove_dir_all(&root);
}

// NOTE-18, PANES: ctrl-shift-c or ctrl-g in write mode saves and opens the chat pane beside the text.
#[tokio::test]
async fn ctrl_shift_c_opens_the_chat_in_write_mode() {
    let root = repo("flow-write-chat", &files());
    let mut a = app(&root);
    draw(&mut a, 140, 30);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 140, 30);
    ctrl_shift(&mut a, 'c');
    let screen = draw(&mut a, 140, 30);
    assert!(query::agent(&a).chat_shown(), "the chat is open");
    assert_eq!(query::focus(&a), Focus::Claude);
    assert!(
        screen.iter().any(|r| r.contains("The first paragraph")),
        "the text stays: {screen:#?}"
    );
    assert!(
        screen.iter().rev().any(|r| r.contains("AGENT")),
        "the chat pane: {screen:#?}"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(query::focus(&a), Focus::Note, "esc goes back to the text");
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "still writing");
    assert!(
        !query::agent(&a).chat_shown(),
        "esc with an empty input closes the chat"
    );
    ctrl(&mut a, 'g');
    assert!(
        query::agent(&a).chat_shown() && query::focus(&a) == Focus::Claude,
        "ctrl-g opens it in any terminal"
    );
    let _ = fs::remove_dir_all(&root);
}
