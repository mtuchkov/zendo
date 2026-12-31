//! The tabs of the note pane (docs/zendo/panes/tabs.md): a link opens a tab, a second open shows
//! it, each agent session has its own tabs, and the keys and a click change the active tab.
use crate::common;
use crate::common::docs_mode;
use crate::common::file_act;
use common::waits::tick_until;
use common::{after_a_pause, app, config, draw, key, make_repo, saved, typ};
use ratatui::backend::TestBackend;
use ratatui::style::Color;
#[cfg(unix)]
use std::fs::Permissions;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, process};
use zendo::core::app as core_app;
use zendo::core::app::cursor_map;
use zendo::core::app::note_tabs::colors;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, info, note_tabs, overlays};
use zendo::core::docs;
use zendo::core::shared::read_place;
use zendo::core::shared::saved_tabs as tabs_saved;
use zendo::core::shared::state::LastDoc;
use zendo::core::shared::tab_row::Whose;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;
use zendo::setup::state::load as load_state;
use zendo_test_support::test_folder;

/// A repository of this test in a folder of its own, without what an earlier run left: `a.md`
/// links to `b.md` and to `outside.md`, a file out of the repository. The link to `outside.md` is
/// a markdown link to its absolute path: the screen shows only its text, which stays on one row
/// whatever the length of the temporary folder, where a bare path would wrap.
fn scratch(name: &str) -> PathBuf {
    let d = test_folder::temp(&format!("zendo-doc-tabs-{name}"));
    make_repo(&d.join("repo"));
    fs::write(d.join("outside.md"), "# Outside\n").unwrap();
    let a = format!(
        "# A\n\nsee docs/b.md and [outside.md]({})\n",
        d.join("outside.md").display()
    );
    for (p, text) in [
        ("docs/a.md", a.as_str()),
        ("docs/b.md", "# B\n\nbee\n"),
        ("docs/c.md", "# C\n"),
    ] {
        fs::create_dir_all(d.join("repo").join(p).parent().unwrap()).unwrap();
        fs::write(d.join("repo").join(p), text).unwrap();
    }
    d
}

fn on_a(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join("docs/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    draw(&mut a, 120, 30);
    a
}

/// A ctrl-click on the char `at` of `text` on the screen.
fn ctrl_click(a: &mut App, text: &str, at: usize) {
    let rows = draw(a, 120, 30);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers: KeyModifiers::CONTROL,
        });
    }
    a.tick();
}

/// The key of agent session `n`, `F6` to `F10`, as the user presses it after a pause on the clock
/// of the driver: the model settles in the step of the key, before the screen follows the session
/// at the answer of the look (TABS-3).
fn session_key(a: &mut App, n: u8) {
    after_a_pause(a, Duration::from_millis(300));
    key(a, KeyCode::F(6 + n));
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
    a.tick();
}

fn tabs(a: &App) -> (Vec<String>, usize) {
    let t = note_tabs::tabs_view(a).unwrap_or_default();
    (t.paths, t.active)
}

/// The paths of the tabs of agent session 0 that the next start reads, after `a` ends. The driver
/// of a test writes each save before its step returns, with no timing. The first assertion says
/// what it sees, the state file without the tabs of the model, apart from a wrong path after the
/// restart; it names the causes that can give it and asserts none (B4B-290).
fn saved_tabs(a: App, root: &Path) -> Vec<String> {
    let paths = |tabs: Option<&tabs_saved::Saved>| {
        tabs.map(|t| {
            t.docs
                .iter()
                .map(|d| d.path.clone())
                .collect::<Vec<String>>()
        })
        .unwrap_or_default()
    };
    let (model, file) = (
        paths(query::state(&a).session_tabs.get(&0)),
        paths(load_state(root).session_tabs.get(&0)),
    );
    assert_eq!(
        file,
        model,
        "the state file lacks the last tabs of the model: the last change asked for no save, or the write of the state failed (FAIL-1); the status bar: {:?}",
        query::status(&a).view().said
    );
    drop(a);
    tabs(&app(root)).0
}

fn current(a: &App) -> String {
    query::docs(a)
        .library_view()
        .current
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

// TABS-1, TABS-2, TABS-5: a link opens a tab right of the active one; a second open shows it; the
// tab row shows the file names.
#[tokio::test]
async fn a_link_opens_a_tab_and_a_second_open_shows_it() {
    let d = scratch("open");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    let rows = draw(&mut a, 120, 30);
    assert!(
        rows[1].contains(" a.md ") && rows[1].contains(" b.md "),
        "{}",
        rows[1]
    );
    alt(&mut a, ',');
    assert!(current(&a).ends_with("docs/a.md"));
    ctrl_click(&mut a, "docs/b.md", 2);
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into(), "docs/b.md".into()], 1),
        "no new tab"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-3: each agent session has its own tabs.
#[tokio::test]
async fn each_session_has_its_own_tabs() {
    let d = scratch("sessions");
    let root = d.join("repo");
    let _ = fs::remove_dir_all(root.join(".git"));
    let git = |args: &[&str]| {
        let out = process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "docs"]);
    git(&["worktree", "add", "-q", ".worktrees/1", "-b", "agent1"]);
    let mut a = on_a(&root);
    session_key(&mut a, 1);
    a.look();
    a.tick();
    assert!(
        current(&a).contains(".worktrees/1/docs/a.md"),
        "{}",
        current(&a)
    );
    ctrl_click(&mut a, "docs/b.md", 2);
    assert!(
        current(&a).contains(".worktrees/1/docs/b.md"),
        "the version of the session: {}",
        current(&a)
    );
    assert_eq!(tabs(&a).0.len(), 2);
    session_key(&mut a, 2);
    a.look();
    a.tick();
    assert_eq!(
        tabs(&a).0,
        ["docs/b.md"],
        "session 2 has the open document only"
    );
    session_key(&mut a, 1);
    a.look();
    a.tick();
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    assert!(
        current(&a).contains(".worktrees/1/docs/b.md"),
        "{}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-1, TABS-8, TABS-9, TABS-10: the file tree opens a tab; `alt-.`, `alt-,`, `alt-w` and a click
// change the tabs; the last tab does not close.
#[tokio::test]
async fn the_keys_and_a_click_change_the_tabs() {
    let d = scratch("keys");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert_eq!(
        tabs(&a),
        (
            vec!["docs/a.md".into(), "docs/b.md".into(), "docs/c.md".into()],
            2
        ),
        "the open opens a tab"
    );
    alt(&mut a, '.');
    assert!(current(&a).ends_with("docs/a.md"), "around the end");
    let rows = draw(&mut a, 120, 30);
    let x = rows[1]
        .find(" c.md ")
        .map(|i| rows[1][..i].chars().count() + 2)
        .expect("the tab of c.md");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: 1,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert!(current(&a).ends_with("docs/c.md"), "the click");
    alt(&mut a, 'w');
    alt(&mut a, 'w');
    assert_eq!(tabs(&a), (vec!["docs/a.md".into()], 0));
    alt(&mut a, 'w');
    assert_eq!(tabs(&a).0.len(), 1, "the last tab stays");
    let _ = fs::remove_dir_all(&d);
}

// TABS-6: a tab of a file outside the repository has the danger color of the theme.
#[tokio::test]
async fn a_tab_outside_the_repository_has_the_danger_color() {
    let d = scratch("outside");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.freeze();
    ctrl_click(&mut a, "outside.md", 2);
    assert!(current(&a).ends_with("outside.md"));
    let (paths, index) = tabs(&a);
    assert!(
        paths.len() == 2 && paths[1].ends_with("outside.md") && index == 1,
        "the tabs after the click on the link outside: {paths:?}, active {index}"
    );
    let theme = *info::theme(&a);
    assert_eq!(
        tab_colors(&mut a, "outside.md").1,
        theme.danger,
        "the active tab outside"
    );
    // An inactive tab outside: the danger ink on the page, told apart from the active one.
    alt(&mut a, ',');
    assert_eq!(tabs(&a).1, 0, "the active tab after alt+,: {:?}", tabs(&a));
    assert_eq!(
        tab_colors(&mut a, "outside.md"),
        (theme.danger, theme.bg),
        "the inactive tab outside"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-11: a change of the tab in write mode saves the document.
#[tokio::test]
async fn a_change_of_the_tab_saves_the_document() {
    let d = scratch("save");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    typ(&mut a, "zz");
    alt(&mut a, ',');
    assert!(
        fs::read_to_string(root.join("docs/b.md"))
            .unwrap()
            .contains("zz")
    );
    assert!(current(&a).ends_with("docs/a.md"));
    let _ = fs::remove_dir_all(&d);
}

// TABS-13: the tabs stay after zendo quits.
#[tokio::test]
async fn the_tabs_stay_after_a_restart() {
    let d = scratch("restart");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    drop(a);
    let a = app(&root);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    let _ = fs::remove_dir_all(&d);
}

// TABS-11, FAIL-1, FAIL-2: a tab change whose save fails: the tab changes at once, the
// flash line says that the document is not saved, and the file keeps what it had.
#[cfg(unix)]
#[tokio::test]
async fn a_failed_save_at_a_tab_change_is_said() {
    use std::os::unix::fs::PermissionsExt;
    let d = scratch("save-fails");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    let docs = root.join("docs");
    fs::set_permissions(&docs, Permissions::from_mode(0o555)).unwrap();
    if fs::write(docs.join("probe"), "x").is_ok() {
        // root writes into a read-only folder: the save cannot fail here.
        fs::set_permissions(&docs, Permissions::from_mode(0o755)).unwrap();
        return eprintln!("skipped: a read-only folder does not stop this user");
    }
    alt(&mut a, ',');
    fs::set_permissions(&docs, Permissions::from_mode(0o755)).unwrap();
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|f| f.contains("not saved")),
        "the failure is said"
    );
    assert_eq!(tabs(&a).1, 0, "the tab changed");
    assert!(
        !fs::read_to_string(root.join("docs/b.md"))
            .unwrap()
            .contains("zz"),
        "the file keeps its text"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-8, PANES-47: a click on the help over the tab row changes no tab.
#[tokio::test]
async fn a_click_on_the_help_changes_no_tab() {
    let d = scratch("help");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    let rows = draw(&mut a, 120, 30);
    let x = rows[1]
        .find(" a.md ")
        .map(|i| rows[1][..i].chars().count() + 2)
        .expect("the tab of a.md");
    a.on_key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE));
    draw(&mut a, 120, 30);
    assert!(
        query::overlays(&a).has(overlays::Overlay::Help),
        "the help is open"
    );
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: 1,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert_eq!(tabs(&a).1, 1);
    let _ = fs::remove_dir_all(&d);
}

// TABS-11: a new note with no text has nothing to save: the tab changes.
#[tokio::test]
async fn an_empty_new_note_does_not_hold_the_tab() {
    let d = scratch("empty-new");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    a.editor(docs::Msg::editor_write_new());
    typ(&mut a, "x");
    key(&mut a, KeyCode::Backspace);
    alt(&mut a, ',');
    assert_eq!(tabs(&a).1, 0, "the tab changes");
    assert!(current(&a).ends_with("docs/a.md"));
    let _ = fs::remove_dir_all(&d);
}

/// A long document: 80 lines of words.
fn long(name: &str) -> String {
    (1..=80)
        .map(|i| format!("{name} line {i} with words\n\n"))
        .collect()
}

/// Put the read cursor on the char `at` of the last row on the screen with `text`, with a plain
/// click.
fn place(a: &mut App, text: &str, at: usize) {
    let rows = draw(a, 120, 30);
    let y = rows
        .iter()
        .rposition(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        });
    }
    a.tick();
}

/// The text of the read cursor row and its char.
fn at_cursor(a: &mut App) -> (String, usize) {
    draw(a, 120, 30);
    let (row, col) = query::docs(a).read_cursor();
    (
        common::shown(a, read_place::Pass::Front).text[row]
            .trim()
            .to_string(),
        col,
    )
}

// TABS-8, TABS-25: each tab keeps the state of the view of its document: its first row on the
// screen, its cursor, its selection, and write mode with the cursor of the editor.
#[tokio::test]
async fn each_tab_keeps_the_state_of_its_view() {
    let d = scratch("places");
    let root = d.join("repo");
    fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    fs::write(
        root.join("docs/a.md"),
        format!("# A\n\nsee docs/b.md\n\n{}", long("ant")),
    )
    .unwrap();
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    for _ in 0..40 {
        key(&mut a, KeyCode::Char('j'));
    }
    place(&mut a, "bee line ", 4);
    let (b_place, b_scroll) = (at_cursor(&mut a), query::docs(&a).read_scroll());
    alt(&mut a, ',');
    for _ in 0..20 {
        key(&mut a, KeyCode::Char('j'));
    }
    place(&mut a, "ant line ", 2);
    let a_place = at_cursor(&mut a);
    alt(&mut a, '.');
    assert!(current(&a).ends_with("docs/b.md"));
    assert_eq!(
        (at_cursor(&mut a), query::docs(&a).read_scroll()),
        (b_place.clone(), b_scroll),
        "b keeps its place"
    );
    alt(&mut a, ',');
    assert_eq!(at_cursor(&mut a), a_place, "a keeps its place");
    // Write mode: the cursor of the editor is the place that the tab keeps.
    alt(&mut a, '.');
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Down);
    let edit = query::docs(&a).edit_cursor();
    alt(&mut a, ',');
    assert_eq!(docs_mode(query::docs(&a)), Mode::Read, "a is in read mode");
    a.reader(docs::Msg::read_select());
    key(&mut a, KeyCode::Char('j'));
    key(&mut a, KeyCode::Char('j'));
    let selection = query::docs(&a).read_selection();
    assert!(selection.is_some(), "a selection in a");
    alt(&mut a, '.');
    a.tick();
    assert_eq!(
        (docs_mode(query::docs(&a)), query::docs(&a).edit_cursor()),
        (Mode::Write, edit),
        "b comes back in write mode at the cursor of the editor"
    );
    alt(&mut a, ',');
    assert_eq!(
        (docs_mode(query::docs(&a)), query::docs(&a).read_selection()),
        (Mode::Read, selection),
        "a comes back in read mode with its selection"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-11, TABS-25, FILES-54: a tab in write mode comes back at the cursor of the editor, also when
// the user leaves it for a document of the tree or for another agent session.
#[tokio::test]
async fn a_tab_in_write_mode_keeps_its_cursor_on_each_way_out() {
    let d = scratch("write-cursor");
    let root = d.join("repo");
    fs::write(root.join("docs/a.md"), format!("# A\n\n{}", long("ant"))).unwrap();
    let mut a = on_a(&root);
    key(&mut a, KeyCode::Char('i'));
    for _ in 0..20 {
        key(&mut a, KeyCode::Down);
    }
    let edit = query::docs(&a).edit_cursor();
    assert!(edit.0 >= 20, "{edit:?}");
    a.open_file(root.join("docs/b.md"));
    a.tick();
    alt(&mut a, ',');
    a.tick();
    let now = |a: &App| (docs_mode(query::docs(a)), query::docs(a).edit_cursor());
    assert_eq!(now(&a), (Mode::Write, edit), "back from the tree");
    session_key(&mut a, 2);
    a.look();
    a.tick();
    a.open_file(root.join("docs/b.md"));
    a.tick();
    session_key(&mut a, 0);
    a.look();
    a.tick();
    assert!(current(&a).ends_with("docs/a.md"));
    assert_eq!(now(&a), (Mode::Write, edit), "back from a session");
    let _ = fs::remove_dir_all(&d);
}

// TABS-8, TABS-11: a tab key that changes no tab keeps write mode.
#[tokio::test]
async fn a_tab_key_with_one_tab_keeps_write_mode() {
    let d = scratch("one-tab-write");
    let root = d.join("repo");
    let mut a = on_a(&root);
    key(&mut a, KeyCode::Char('i'));
    alt(&mut a, '.');
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    let _ = fs::remove_dir_all(&d);
}

/// The screen place of the tab mark `mark` on the tab row.
fn mark_at(a: &mut App, mark: char) -> Option<(u16, u16)> {
    let rows = draw(a, 60, 30);
    let x = rows[1].find(mark)?;
    Some((rows[1][..x].chars().count() as u16, 1))
}

// TABS-5, TABS-24: the tab row shows also one tab; a document that the tree opens while the tree
// has the focus names its own tab at once, and the tab keeps it.
#[tokio::test]
async fn the_active_tab_holds_what_the_note_pane_shows() {
    let d = scratch("container");
    let root = d.join("repo");
    let mut a = on_a(&root);
    assert!(draw(&mut a, 120, 30)[1].contains(" a.md "), "one tab shows");
    ctrl_click(&mut a, "docs/b.md", 2);
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/c.md"));
    assert!(
        draw(&mut a, 120, 30)[1].contains(" c.md "),
        "the name follows at once"
    );
    a.tick();
    assert_eq!(
        tabs(&a),
        (
            vec!["docs/a.md".into(), "docs/b.md".into(), "docs/c.md".into()],
            2
        )
    );
    alt(&mut a, ',');
    alt(&mut a, '.');
    assert!(
        current(&a).ends_with("docs/c.md"),
        "the tab keeps the document of the tree"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-3, TABS-24: back in a session, the note pane shows its active tab, also one that the tree
// filled while it had the focus.
#[tokio::test]
async fn a_session_comes_back_to_its_active_tab() {
    let d = scratch("container-session");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    session_key(&mut a, 2);
    a.tick();
    session_key(&mut a, 0);
    a.tick();
    assert!(current(&a).ends_with("docs/c.md"), "{}", current(&a));
    let _ = fs::remove_dir_all(&d);
}

// TABS-12, TABS-18: a click on a mark of the tab row makes the nearest hidden tab active.
#[tokio::test]
async fn a_click_on_a_mark_shows_the_hidden_tab() {
    let d = scratch("marks");
    let root = d.join("repo");
    for i in 0..8 {
        fs::write(root.join(format!("docs/long-name-{i}.md")), "# x\n").unwrap();
    }
    let mut a = on_a(&root);
    for i in 0..8 {
        a.open_in_tab(root.join(format!("docs/long-name-{i}.md")), None);
    }
    let press = |a: &mut App, (x, y): (u16, u16)| {
        for kind in [
            MouseEventKind::Down(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),
        ] {
            a.on_mouse(MouseEvent {
                kind,
                column: x,
                row: y,
                modifiers: KeyModifiers::NONE,
            });
        }
    };
    // The nearest hidden tab on a side: the first tab from the active one that the row does not show.
    let shown =
        |row: &str, path: &str| row.contains(&format!(" {} ", path.rsplit('/').next().unwrap()));
    let row = draw(&mut a, 60, 30)[1].clone();
    let (paths, active) = tabs(&a);
    let nearest = (0..active)
        .rev()
        .find(|i| !shown(&row, &paths[*i]))
        .expect("a hidden tab on the left");
    let at = mark_at(&mut a, '‹').expect("the mark on the left");
    press(&mut a, at);
    assert_eq!(tabs(&a).1, nearest, "the nearest hidden tab on the left");
    let row = draw(&mut a, 60, 30)[1].clone();
    let (paths, active) = tabs(&a);
    let nearest = (active + 1..paths.len())
        .find(|i| !shown(&row, &paths[*i]))
        .expect("a hidden tab on the right");
    let at = mark_at(&mut a, '›').expect("the mark on the right");
    press(&mut a, at);
    assert_eq!(tabs(&a).1, nearest, "the nearest hidden tab on the right");
    let _ = fs::remove_dir_all(&d);
}

// TABS-17: the thirteenth tab of a link closes the tab unused the longest.
#[tokio::test]
async fn at_most_twelve_tabs_open() {
    let d = scratch("limit");
    let root = d.join("repo");
    for i in 0..13 {
        fs::write(root.join(format!("docs/n{i}.md")), "# x\n").unwrap();
    }
    let mut a = on_a(&root);
    for i in 0..13 {
        a.open_in_tab(root.join(format!("docs/n{i}.md")), None);
    }
    assert_eq!(tabs(&a).0.len(), 12);
    assert!(
        !tabs(&a).0.contains(&"docs/a.md".to_string()),
        "a.md was unused the longest"
    );
    assert!(current(&a).ends_with("docs/n12.md"));
    let _ = fs::remove_dir_all(&d);
}

// TABS-17, FAIL-1: the opens of the tree close the tab unused the longest, but never a tab whose
// text is not saved: the save of `a.md` failed when the user left it.
#[cfg(unix)]
#[tokio::test]
async fn a_tab_with_unsaved_text_stays_over_twelve_tabs() {
    use std::os::unix::fs::PermissionsExt;
    let d = scratch("limit-unsaved");
    let root = d.join("repo");
    let docs = root.join("docs");
    for i in 0..13 {
        fs::write(docs.join(format!("n{i}.md")), "# x\n").unwrap();
    }
    let mut a = on_a(&root);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    fs::set_permissions(&docs, Permissions::from_mode(0o555)).unwrap();
    if fs::write(docs.join("probe"), "x").is_ok() {
        // root writes into a read-only folder: the save cannot fail here.
        fs::set_permissions(&docs, Permissions::from_mode(0o755)).unwrap();
        return eprintln!("skipped: a read-only folder does not stop this user");
    }
    for i in 0..13 {
        a.open_file(docs.join(format!("n{i}.md")));
        a.tick();
    }
    fs::set_permissions(&docs, Permissions::from_mode(0o755)).unwrap();
    let (paths, _) = tabs(&a);
    assert_eq!(paths.len(), 12, "{paths:?}");
    assert!(
        paths.contains(&"docs/a.md".to_string()),
        "the tab with unsaved text stays: {paths:?}"
    );
    assert!(!paths.contains(&"docs/n0.md".to_string()), "{paths:?}");
    let _ = fs::remove_dir_all(&d);
}

// TABS-12, TABS-18: a tab wider than the pane leaves room for both marks.
#[tokio::test]
async fn a_wide_tab_leaves_room_for_the_marks() {
    let d = scratch("wide");
    let root = d.join("repo");
    let long = format!("docs/{}.md", "w".repeat(80));
    fs::write(root.join(&long), "# x\n").unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.open_in_tab(root.join(&long), None);
    a.open_in_tab(root.join("docs/c.md"), None);
    alt(&mut a, ',');
    let row = draw(&mut a, 60, 30)[1].clone();
    assert!(row.contains('‹') && row.contains('›'), "{row}");
    let _ = fs::remove_dir_all(&d);
}

// FILES-51, TABS-19: a tab whose document is missing only in the checkout of the session stays;
// the document on the screen goes into a tab of its own.
#[tokio::test]
async fn a_tab_of_a_document_missing_in_the_session_stays() {
    let d = scratch("missing");
    let root = d.join("repo");
    let _ = fs::remove_dir_all(root.join(".git"));
    let git = |args: &[&str]| {
        let out = process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "docs"]);
    git(&["worktree", "add", "-q", ".worktrees/1", "-b", "agent1"]);
    let mut a = on_a(&root);
    session_key(&mut a, 1);
    a.look();
    a.tick();
    a.open_in_tab(root.join(".worktrees/1/docs/b.md"), None);
    fs::remove_file(root.join(".worktrees/1/docs/b.md")).unwrap();
    session_key(&mut a, 2);
    a.tick();
    session_key(&mut a, 1);
    a.look();
    a.tick();
    assert!(
        tabs(&a).0.contains(&"docs/b.md".to_string()),
        "{:?}",
        tabs(&a).0
    );
    // B4A-3: while the active tab is missing only in the session, another document from the tree
    // goes into a tab of its own, and the tab of the missing document stays.
    a.focus_on(Focus::Tree);
    a.open_file(root.join(".worktrees/1/docs/c.md"));
    a.tick();
    let (names, _) = tabs(&a);
    assert!(
        names.contains(&"docs/b.md".to_string()) && names.contains(&"docs/c.md".to_string()),
        "{names:?}"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-26: the file of a tab deleted outside zendo keeps its tab, which says that the file is not
// there; a file from the tree opens a tab of its own.
#[tokio::test]
async fn a_file_gone_outside_keeps_its_tab() {
    let d = scratch("deleted");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    fs::remove_file(root.join("docs/b.md")).unwrap();
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    let names = vec!["docs/a.md".into(), "docs/b.md".into(), "docs/c.md".into()];
    assert_eq!(tabs(&a), (names.clone(), 2));
    alt(&mut a, ',');
    a.tick();
    assert_eq!(tabs(&a), (names, 1), "the tab of the gone file stays");
    let rows = draw(&mut a, 120, 30);
    assert!(
        rows.iter().any(|r| r.contains("is not there")),
        "the tab says that its file is not there: {rows:#?}"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-29: a file has one tab in a workspace, whatever path names it: a link through `.` and
// `..`, and a symbolic link to it, show the tab of the file.
#[cfg(unix)]
#[tokio::test]
async fn a_file_has_one_tab_whatever_its_path() {
    use std::os::unix::fs::symlink;
    let d = scratch("one-tab-each-file");
    let root = d.join("repo");
    fs::write(
        root.join("docs/b.md"),
        "# B\n\nsee ./docs/../docs/a.md here\n",
    )
    .unwrap();
    symlink(root.join("docs/a.md"), root.join("link.md")).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    ctrl_click(&mut a, "./docs/../docs/a.md", 4);
    let names = vec!["docs/a.md".to_string(), "docs/b.md".to_string()];
    assert_eq!(tabs(&a), (names.clone(), 0), "the link through `..`");
    alt(&mut a, '.');
    a.open_file(root.join("link.md"));
    a.tick();
    a.tick();
    assert_eq!(tabs(&a), (names, 0), "the symbolic link");
    let _ = fs::remove_dir_all(&d);
}

// TABS-2, TABS-29: a link to a line, through another path of a file that has a tab, shows that tab
// at the line of the link, also at the first line, not at the place where the user left it; a link
// with no line shows the place.
#[cfg(unix)]
#[tokio::test]
async fn another_path_of_a_file_opens_its_tab_at_the_line() {
    use std::os::unix::fs::symlink;
    let d = scratch("one-tab-line");
    let root = d.join("repo");
    fs::write(root.join("docs/a.md"), format!("# A\n\n{}", long("ant"))).unwrap();
    symlink(root.join("docs/a.md"), root.join("link.md")).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    let line_of = |a: &mut App| {
        draw(a, 120, 30);
        cursor_map::read_cursor(a).map(|(line, _)| line)
    };
    // The first line, as the path of the tab opens it.
    a.open_in_tab(root.join("docs/a.md"), Some(1));
    a.tick();
    let first = line_of(&mut a);
    assert!(first < Some(10), "{first:?}");
    alt(&mut a, '.');
    for (line, want) in [(Some(30), Some(29)), (None, Some(29)), (Some(1), first)] {
        a.open_in_tab(root.join("link.md"), line);
        a.tick();
        a.tick();
        assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 0));
        assert_eq!(line_of(&mut a), want, "the link to {line:?}");
        alt(&mut a, '.');
    }
    let _ = fs::remove_dir_all(&d);
}

// TABS-24 (issue #85): the tab row, the saved tabs and the note pane name the same file, also for
// a large document and for a file that cannot be read.
#[tokio::test]
async fn a_tab_names_the_document_on_the_screen() {
    let d = scratch("names");
    let root = d.join("repo");
    let line = "- a line of a long document, long enough for its bytes to count fast\n";
    let large = line.repeat((10 << 20) / line.len() + 100);
    fs::write(root.join("docs/large.md"), large).unwrap();
    fs::write(root.join("docs/data.md"), [0xff, 0xfe, 0x00, 0x41]).unwrap();
    let mut a = on_a(&root);
    for (name, file) in [
        ("docs/large.md", " large.md "),
        ("docs/data.md", " data.md "),
    ] {
        a.open_file(root.join(name));
        a.tick();
        let row = draw(&mut a, 120, 30)[1].clone();
        let (paths, active) = tabs(&a);
        let saved = query::state(&a)
            .session_tabs
            .get(&0)
            .cloned()
            .unwrap_or_default();
        assert_eq!(
            (
                paths.get(active).map(String::as_str),
                saved.docs.get(saved.active).map(|d| d.path.as_str()),
                current(&a).ends_with(name),
                row.contains(file)
            ),
            (Some(name), Some(name), true, true),
            "{row}"
        );
    }
    let _ = fs::remove_dir_all(&d);
}

// TABS-11, TABS-30: a tab left in write mode is saved; another program changes its file while
// another tab shows; back on the tab, write mode holds the change from outside.
#[tokio::test]
async fn a_tab_in_write_mode_sees_a_change_from_outside() {
    let d = scratch("write-outside");
    let root = d.join("repo");
    let mut a = on_a(&root);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(usize::MAX, usize::MAX));
    typ(&mut a, " mine");
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    let saved = fs::read_to_string(root.join("docs/a.md")).unwrap();
    // The hard wrap of write mode can move the typed word to a row of its own: the link line of
    // `scratch` is long, so the test looks for the word, not for its space.
    assert!(
        saved.contains("mine"),
        "the change of the tab saves: {saved}"
    );
    fs::write(root.join("docs/a.md"), format!("{saved}outside\n")).unwrap();
    a.look();
    alt(&mut a, ',');
    a.tick();
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    let text = query::docs(&a).edit_text();
    assert!(
        text.contains("mine") && text.lines().any(|l| l == "outside"),
        "{text}"
    );
    let _ = fs::remove_dir_all(&d);
}

/// The paths of the tabs of agent session `n`.
fn tabs_of(a: &App, n: usize) -> Vec<String> {
    query::docs(a)
        .tabs_view(n)
        .map(|t| t.paths)
        .unwrap_or_default()
}

// TABS-33: a delete in zendo closes the tab of the file in each workspace whose checkout holds it;
// a workspace whose last tab holds the file keeps that tab, which says that the file is not there.
#[tokio::test]
async fn a_delete_in_zendo_closes_the_tab_in_each_workspace() {
    let d = scratch("delete-each");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    session_key(&mut a, 1);
    a.tick();
    a.open_in_tab(root.join("docs/a.md"), None);
    assert_eq!(tabs_of(&a, 1), ["docs/b.md", "docs/a.md"]);
    session_key(&mut a, 2);
    a.tick();
    a.open_in_tab(root.join("docs/c.md"), None);
    alt(&mut a, ',');
    alt(&mut a, 'w');
    assert_eq!(tabs_of(&a, 2), ["docs/c.md"]);
    session_key(&mut a, 0);
    a.tick();
    file_act(&mut a, "docs/b.md", 'd');
    key(&mut a, KeyCode::Char('y'));
    assert!(!root.join("docs/b.md").exists(), "the tree deleted b.md");
    file_act(&mut a, "docs/c.md", 'd');
    key(&mut a, KeyCode::Char('y'));
    a.tick();
    assert_eq!(tabs_of(&a, 0), ["docs/a.md"], "workspace 1");
    assert_eq!(tabs_of(&a, 1), ["docs/a.md"], "workspace 2");
    assert_eq!(
        tabs_of(&a, 2),
        ["docs/c.md"],
        "the last tab of workspace 3 stays"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-2, TABS-25: the tree opens a document that another tab holds: that tab is active, at its
// place.
#[tokio::test]
async fn the_tree_shows_the_tab_that_holds_the_document_at_its_place() {
    let d = scratch("held");
    let root = d.join("repo");
    fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    for _ in 0..30 {
        key(&mut a, KeyCode::Char('j'));
    }
    a.tick();
    let (row, scroll) = (
        query::docs(&a).read_cursor().0,
        query::docs(&a).read_scroll(),
    );
    assert!(row > 0);
    alt(&mut a, ',');
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/b.md"));
    a.tick();
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    assert_eq!(
        (
            query::docs(&a).read_cursor().0,
            query::docs(&a).read_scroll()
        ),
        (row, scroll),
        "the place of the tab"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-2, FIND-11: find opens a line of a document that another tab holds: the tab is active, and
// the cursor stays on the line of find.
#[tokio::test]
async fn find_keeps_its_line_in_the_tab_that_holds_the_document() {
    let d = scratch("held-find");
    let root = d.join("repo");
    fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    for _ in 0..30 {
        key(&mut a, KeyCode::Char('j'));
    }
    a.tick();
    alt(&mut a, ',');
    // As find opens a result: the file, then the row of its line.
    a.open_file(root.join("docs/b.md"));
    a.reader(docs::Msg::read_jump(60));
    a.tick();
    assert_eq!(tabs(&a).1, 1);
    assert_eq!(query::docs(&a).read_cursor().0, 60, "the line of find");
    // A result on the first line.
    alt(&mut a, ',');
    a.open_file(root.join("docs/b.md"));
    a.reader(docs::Msg::read_jump(0));
    a.tick();
    assert_eq!(
        (tabs(&a).1, query::docs(&a).read_cursor().0),
        (1, 0),
        "the first line of find"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-1, TABS-28: each open of a document that no tab holds opens a tab right of the active
// one: from the tree, from find (`alt-/`, its name, `enter`), from the notes list (`o`, `enter`)
// and by a link; a move of the cursor of the tree opens none and keeps the document.
#[tokio::test]
async fn every_open_of_a_new_document_opens_a_tab() {
    let d = scratch("every-open");
    let root = d.join("repo");
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::write(root.join("docs/notes/d.md"), "# D\n\nsee docs/e.md\n").unwrap();
    fs::write(root.join("docs/e.md"), "# E\n").unwrap();
    let mut a = on_a(&root);
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    key(&mut a, KeyCode::Char('j'));
    key(&mut a, KeyCode::Char('j'));
    a.tick();
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into()], 0),
        "a move of the tree"
    );
    assert!(current(&a).ends_with("docs/a.md"), "{}", current(&a));
    a.open_file(root.join("docs/b.md"));
    a.tick();
    alt(&mut a, '/');
    typ(&mut a, "c.md");
    a.settle_find();
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(current(&a).ends_with("docs/c.md"), "find: {}", current(&a));
    a.focus_on(Focus::Tree);
    key(&mut a, KeyCode::Char('o'));
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(
        current(&a).ends_with("docs/notes/d.md"),
        "notes: {}",
        current(&a)
    );
    a.focus_on(Focus::Note);
    ctrl_click(&mut a, "docs/e.md", 2);
    let names = [
        "docs/a.md",
        "docs/b.md",
        "docs/c.md",
        "docs/notes/d.md",
        "docs/e.md",
    ];
    assert_eq!(tabs(&a), (names.map(String::from).to_vec(), 4));
    assert!(current(&a).ends_with("docs/e.md"), "{}", current(&a));
    let _ = fs::remove_dir_all(&d);
}

// TABS-13: an active index past the end in the state file does not hold the place still.
#[tokio::test]
async fn an_active_index_past_the_end_lets_the_cursor_move() {
    let d = scratch("index");
    let root = d.join("repo");
    fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    // The state file of an earlier run, with the index past the end: the next start reads it.
    drop(a);
    saved(&root, |state| {
        state.session_tabs.get_mut(&0).unwrap().active = 9
    });
    let mut a = app(&root);
    a.focus_on(Focus::Note);
    a.tick();
    draw(&mut a, 120, 30);
    assert!(current(&a).ends_with("docs/b.md"), "{}", current(&a));
    for _ in 0..5 {
        key(&mut a, KeyCode::Char('j'));
        a.tick();
    }
    assert!(query::docs(&a).read_cursor().0 > 0, "the cursor moved");
    let _ = fs::remove_dir_all(&d);
}

// TABS-2, TABS-25: `]` steps to a note that another tab holds: that tab is active, at its place.
#[tokio::test]
async fn the_next_note_shows_the_tab_that_holds_it_at_its_place() {
    let d = scratch("next-note");
    let root = d.join("repo");
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::write(
        root.join("docs/notes/2026-12-01-one.md"),
        format!("# One\n\n{}", long("one")),
    )
    .unwrap();
    fs::write(
        root.join("docs/notes/2026-12-02-two.md"),
        format!("# Two\n\n{}", long("two")),
    )
    .unwrap();
    let mut a = app(&root);
    a.open_file(root.join("docs/notes/2026-12-02-two.md"));
    a.focus_on(Focus::Note);
    a.tick();
    a.open_in_tab(root.join("docs/notes/2026-12-01-one.md"), None);
    draw(&mut a, 120, 30);
    for _ in 0..30 {
        key(&mut a, KeyCode::Char('j'));
    }
    a.tick();
    let row = query::docs(&a).read_cursor().0;
    assert!(row > 0, "the cursor moved in one.md");
    alt(&mut a, ',');
    assert!(current(&a).ends_with("two.md"), "{}", current(&a));
    // The notes list loads on a worker, and its order can change while it loads: one of `]` and
    // `[` steps to one.md.
    tick_until(&mut a, "the notes list has both notes", |a| {
        query::docs(a).titles().len() == 2
    });
    for k in [']', '['] {
        if !current(&a).ends_with("one.md") {
            key(&mut a, KeyCode::Char(k));
            a.tick();
        }
    }
    assert!(current(&a).ends_with("one.md"), "{}", current(&a));
    assert_eq!(
        (tabs(&a).1, query::docs(&a).read_cursor().0),
        (1, row),
        "the tab of one.md, at its place"
    );
    let _ = fs::remove_dir_all(&d);
}

/// A click on the `×` of the tab of `name` on the tab row.
fn close_tab(a: &mut App, name: &str) {
    let rows = draw(a, 120, 30);
    let at = rows[1]
        .find(&format!(" {name} ×"))
        .unwrap_or_else(|| panic!("{name}: {}", rows[1]));
    let x = rows[1][..at].chars().count() + name.chars().count() + 2;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: 1,
            modifiers: KeyModifiers::NONE,
        });
    }
    a.tick();
}

// TABS-20: a click on `×` closes that tab; a single tab has no `×`.
#[tokio::test]
async fn a_click_on_the_cross_closes_the_tab() {
    let d = scratch("cross");
    let root = d.join("repo");
    let mut a = on_a(&root);
    assert!(!draw(&mut a, 120, 30)[1].contains('×'), "one tab: no cross");
    a.open_in_tab(root.join("docs/b.md"), None);
    a.open_in_tab(root.join("docs/c.md"), None);
    close_tab(&mut a, "a.md");
    assert_eq!(tabs(&a), (vec!["docs/b.md".into(), "docs/c.md".into()], 1));
    assert!(current(&a).ends_with("docs/c.md"), "the active tab stays");
    close_tab(&mut a, "c.md");
    assert_eq!(tabs(&a).0, ["docs/b.md"]);
    assert!(current(&a).ends_with("docs/b.md"), "the neighbour shows");
    let _ = fs::remove_dir_all(&d);
}

// TABS-5: a tab that is not active has the color of a button of an agent session that the chat
// does not show: the second accent.
#[tokio::test]
async fn an_inactive_tab_has_the_color_of_an_inactive_session_button() {
    let d = scratch("colors");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    let mut t = ratatui::Terminal::new(TestBackend::new(120, 30)).unwrap();
    t.draw(|f| a.draw(f)).unwrap();
    let buf = t.backend().buffer().clone();
    let at = |s: &str| {
        (0..118)
            .find(|&x| (0..s.len()).all(|k| buf[(x + k as u16, 1)].symbol() == &s[k..k + 1]))
            .expect(s)
    };
    let theme = *info::theme(&a);
    assert_eq!(
        (buf[(at("a.md"), 1)].bg, buf[(at("a.md"), 1)].fg),
        (theme.acc2, theme.bg),
        "inactive"
    );
    assert_eq!(buf[(at("b.md"), 1)].bg, theme.acc, "active");
    let _ = fs::remove_dir_all(&d);
}

// TABS-20, FLOAT: a click on the float over the tab row closes no tab.
#[tokio::test]
async fn a_click_on_the_float_closes_no_tab() {
    let d = scratch("float-cross");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.open_in_tab(root.join("docs/c.md"), None);
    let rows = draw(&mut a, 120, 30);
    let at = rows[1].find(" c.md ×").unwrap();
    let x = (rows[1][..at].chars().count() + "c.md".len() + 2) as u16;
    // `alt-n`: a new note in a float.
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));

    draw(&mut a, 120, 30);
    let float = query::docs(&a)
        .float_rect_in(read_place::Pass::Front)
        .expect("the float");
    assert!(
        float.x <= x && x < float.right() && float.y <= 1,
        "the cross is under the float: {x}, {float:?}"
    );
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: 1,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert!(query::docs(&a).float_open(), "the float stays");
    assert_eq!(tabs(&a).0.len(), 3, "no tab closed");
    let _ = fs::remove_dir_all(&d);
}

// TABS-14: a rename in zendo changes the path of the tab that had the file; the tab
// stays where it was, and the state file keeps the new path.
#[tokio::test]
async fn a_rename_in_zendo_changes_the_path_of_its_tab() {
    let d = scratch("rename");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.open_in_tab(root.join("docs/c.md"), None);
    assert_eq!(
        tabs(&a),
        (
            vec!["docs/a.md".into(), "docs/b.md".into(), "docs/c.md".into()],
            2
        )
    );
    file_act(&mut a, "docs/b.md", 'r');
    for _ in 0..20 {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "z.md");
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(
        root.join("docs/z.md").is_file(),
        "the file has its new name"
    );
    assert_eq!(
        tabs(&a),
        (
            vec!["docs/a.md".into(), "docs/z.md".into(), "docs/c.md".into()],
            2
        )
    );
    assert_eq!(
        saved_tabs(a, &root),
        ["docs/a.md", "docs/z.md", "docs/c.md"],
        "the state file has the new path"
    );
    let _ = fs::remove_dir_all(&d);
}

/// Rename the file `rel` of the tree to `name` in its folder, as the user does (`r`, the name,
/// `enter`), with no tick after the key.
fn rename_to(a: &mut App, rel: &str, name: &str) {
    file_act(a, rel, 'r');
    for _ in 0..30 {
        key(a, KeyCode::Backspace);
    }
    typ(a, name);
    key(a, KeyCode::Enter);
}

// TABS-14: the tab of a renamed file shows its new name in the same step in which the tree shows
// it, with the state of the tab: no tick comes between them.
#[tokio::test]
async fn a_rename_changes_the_tab_in_one_step() {
    let d = scratch("rename-one-step");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    rename_to(&mut a, "docs/b.md", "z.md");
    assert!(
        root.join("docs/z.md").is_file(),
        "the file has its new name"
    );
    let rows = draw(&mut a, 120, 30);
    let tree = rows.iter().skip(2).any(|r| r.contains("z.md"));
    assert_eq!(
        (rows[1].contains(" z.md "), tree, tabs(&a).0),
        (
            true,
            true,
            vec!["docs/a.md".to_string(), "docs/z.md".into()]
        ),
        "{rows:#?}"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-32: a rename in zendo onto the path of a tab whose file is not there closes that tab and
// keeps the tab of the moved file, active where the closed tab was.
#[tokio::test]
async fn a_move_onto_a_gone_file_keeps_one_tab() {
    let d = scratch("move-onto-gone");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.open_in_tab(root.join("docs/c.md"), None);
    a.tick();
    fs::remove_file(root.join("docs/b.md")).unwrap();
    a.look();
    rename_to(&mut a, "docs/a.md", "b.md");
    a.tick();
    assert!(root.join("docs/b.md").is_file(), "a.md has the name b.md");
    assert_eq!(
        tabs(&a),
        (vec!["docs/b.md".to_string(), "docs/c.md".into()], 1)
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-32, FAIL-1: a rename in zendo onto the path of a tab whose text is not saved, as its save
// failed, is refused and says why; the file keeps its name.
#[cfg(unix)]
#[tokio::test]
async fn a_move_onto_a_tab_with_unsaved_text_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let d = scratch("move-onto-unsaved");
    let root = d.join("repo");
    let docs = root.join("docs");
    let mut a = on_a(&root);
    a.open_in_tab(docs.join("b.md"), None);
    a.tick();
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    fs::set_permissions(&docs, Permissions::from_mode(0o555)).unwrap();
    if fs::write(docs.join("probe"), "x").is_ok() {
        // root writes into a read-only folder: the save cannot fail here.
        fs::set_permissions(&docs, Permissions::from_mode(0o755)).unwrap();
        return eprintln!("skipped: a read-only folder does not stop this user");
    }
    alt(&mut a, ',');
    fs::set_permissions(&docs, Permissions::from_mode(0o755)).unwrap();
    fs::remove_file(docs.join("b.md")).unwrap();
    a.look();
    rename_to(&mut a, "docs/c.md", "b.md");
    a.tick();
    assert!(
        docs.join("c.md").is_file() && !docs.join("b.md").exists(),
        "the move is refused"
    );
    let said = query::status(&a).view().said.unwrap_or_default();
    assert!(said.contains("not saved"), "{said}");
    let _ = fs::remove_dir_all(&d);
}

// TABS-14 (B4A-1): a rename in the checkout of one session renames the tabs and the last
// document of the sessions whose checkout holds the file, not those of a session whose file of the
// same name did not move.
#[tokio::test]
async fn a_rename_in_a_worktree_keeps_the_tabs_of_the_main_checkout() {
    let d = scratch("rename-worktree");
    let root = d.join("repo");
    let _ = fs::remove_dir_all(root.join(".git"));
    let git = |args: &[&str]| {
        let out = process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "docs"]);
    git(&["worktree", "add", "-q", ".worktrees/1", "-b", "agent1"]);
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    session_key(&mut a, 1);
    a.look();
    a.tick();
    a.open_in_tab(root.join(".worktrees/1/docs/b.md"), None);
    a.tick();
    file_act(&mut a, ".worktrees/1/docs/b.md", 'r');
    for _ in 0..60 {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "z.md");
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(
        root.join(".worktrees/1/docs/z.md").exists()
            && root.join("docs/b.md").exists()
            && !root.join("docs/z.md").exists(),
        "the file of session 1 moved"
    );
    assert!(
        tabs(&a).0.contains(&"docs/z.md".to_string()),
        "session 1 follows its file: {:?}",
        tabs(&a).0
    );
    // TABS-14 (B4A-11): the tab of session 0 holds the file of the main checkout, which did not
    // move; the tab of session 1 follows its file.
    assert!(
        tabs_of(&a, 0).contains(&"docs/b.md".to_string())
            && tabs_of(&a, 1).contains(&"docs/z.md".to_string()),
        "{:?} {:?}",
        tabs_of(&a, 0),
        tabs_of(&a, 1)
    );
    session_key(&mut a, 0);
    a.look();
    a.tick();
    let (names, _) = tabs(&a);
    assert!(
        names.contains(&"docs/b.md".to_string()) && !names.contains(&"docs/z.md".to_string()),
        "the tabs of session 0: {names:?}"
    );
    assert!(!current(&a).ends_with("docs/z.md"), "{}", current(&a));
    let _ = fs::remove_dir_all(&d);
}

/// A repository of `scratch` with files that its checkout holds but does not own, and a file of
/// another checkout in it: `target/gen.md`, which git ignores, as each `*.gen.md`; `sub/s.md` of a submodule, whose
/// `.git` file points into `.git/modules/sub`; and `nested/n.md` of a worktree, whose `.git` file
/// points into `.git/worktrees/nested`.
fn with_others(name: &str) -> PathBuf {
    let d = scratch(name);
    let files = [
        (".gitignore", "/target\n*.gen.md\n"),
        ("target/gen.md", "# Gen\n"),
        (".git/modules/sub/HEAD", "ref: refs/heads/main\n"),
        ("sub/.git", "gitdir: ../.git/modules/sub\n"),
        ("sub/s.md", "# S\n"),
        (".git/worktrees/nested/commondir", "../..\n"),
        ("nested/.git", "gitdir: ../.git/worktrees/nested\n"),
        ("nested/n.md", "# N\n"),
    ];
    for (p, text) in files {
        let path = d.join("repo").join(p);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    d
}

/// The ink and the background of the tab `name` in the tab row, and the theme.
fn tab_colors(a: &mut App, name: &str) -> (Color, Color) {
    let mut t = ratatui::Terminal::new(TestBackend::new(120, 30)).unwrap();
    t.draw(|f| a.draw(f)).unwrap();
    let buf = t.backend().buffer().clone();
    let row: String = (0..120).map(|x| buf[(x, 1)].symbol()).collect();
    let at = row
        .find(&format!(" {name}"))
        .unwrap_or_else(|| panic!("the tab {name}: {row}"));
    let x = row[..at].chars().count() as u16 + 1;
    (buf[(x, 1)].fg, buf[(x, 1)].bg)
}

// TABS-22, TABS-23: a tab of a file that git ignores, or of a file of a submodule, has the foreign
// color: as its background while it is active, as its ink while it is not; a tab of the checkout
// keeps the plain colors.
#[tokio::test]
async fn a_tab_of_an_ignored_file_or_of_a_submodule_has_the_foreign_color() {
    let d = with_others("foreign");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    assert!(current(&a).ends_with("target/gen.md"));
    assert_eq!(
        tab_colors(&mut a, "gen.md").1,
        theme.foreign,
        "the active tab of an ignored file"
    );
    a.open_in_tab(root.join("sub/s.md"), None);
    a.tick();
    assert_eq!(
        tab_colors(&mut a, "s.md").1,
        theme.foreign,
        "the active tab of a file of a submodule"
    );
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.foreign, theme.bg),
        "the inactive tab of an ignored file"
    );
    assert_eq!(
        tab_colors(&mut a, "a.md").1,
        theme.acc2,
        "a tab of the checkout"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-21: a tab of a file of another checkout has the danger color, also when the folder of that
// checkout is in the checkout of the session: a worktree is no submodule.
#[tokio::test]
async fn a_tab_of_a_file_of_another_checkout_has_the_danger_color() {
    let d = with_others("other-checkout");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("nested/n.md"), None);
    a.tick();
    assert!(current(&a).ends_with("nested/n.md"));
    assert_eq!(tab_colors(&mut a, "n.md").1, theme.danger, "the active tab");
    alt(&mut a, ',');
    assert_eq!(
        tab_colors(&mut a, "n.md"),
        (theme.danger, theme.bg),
        "the inactive tab"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-13, TABS-22: the tabs of a restart ask again whose files they show: an ignored file keeps
// the foreign color.
#[tokio::test]
async fn the_foreign_color_stays_after_a_restart() {
    let d = with_others("foreign-restart");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    drop(a);
    let mut a = app(&root);
    a.tick();
    let theme = *info::theme(&a);
    assert_eq!(tabs(&a).0, ["docs/a.md", "target/gen.md"]);
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.foreign, theme.bg),
        "the inactive tab of an ignored file"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-14, TABS-22: a tab whose file gets a name that git ignores takes the foreign color.
#[tokio::test]
async fn a_tab_of_a_file_renamed_to_an_ignored_name_has_the_foreign_color() {
    let d = with_others("foreign-rename");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    assert_eq!(
        tab_colors(&mut a, "b.md").1,
        theme.acc,
        "the active tab of the checkout"
    );
    file_act(&mut a, "docs/b.md", 'r');
    for _ in 0..20 {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "b.gen.md");
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(
        root.join("docs/b.gen.md").is_file(),
        "the file has its new name"
    );
    assert_eq!(tabs(&a).0, ["docs/a.md", "docs/b.gen.md"]);
    assert_eq!(
        tab_colors(&mut a, "b.gen.md").1,
        theme.foreign,
        "the active tab of the renamed file"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-6, TABS-22: a path through `..` gives the tab of its file: in the checkout the key of the
// file and its color, out of the repository the danger color.
#[tokio::test]
async fn a_tab_of_a_path_through_dot_dot_has_the_color_of_its_file() {
    let d = with_others("dot-dot");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("docs/../target/gen.md"), None);
    a.tick();
    assert_eq!(tabs(&a).0, ["docs/a.md", "target/gen.md"]);
    assert_eq!(
        tab_colors(&mut a, "gen.md").1,
        theme.foreign,
        "an ignored file"
    );
    a.open_in_tab(root.join("docs/../../outside.md"), None);
    a.tick();
    assert_eq!(
        tab_colors(&mut a, "outside.md").1,
        theme.danger,
        "a file out of the repository"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-6, FILES-49: a note of a notes folder outside the repository keeps the plain colors.
#[tokio::test]
async fn a_tab_of_a_notes_folder_outside_the_repository_has_the_plain_colors() {
    let d = with_others("notes-outside");
    let root = d.join("repo");
    fs::create_dir_all(d.join("notes")).unwrap();
    fs::write(d.join("notes/n.md"), "# Note\n").unwrap();
    let mut a = App::new(core_app::Config {
        notes_dir: d.join("notes"),
        ..config(&root)
    })
    .unwrap();
    a.open_file(root.join("docs/a.md"));
    a.tick();
    let theme = *info::theme(&a);
    a.open_in_tab(d.join("notes/n.md"), None);
    a.tick();
    assert!(current(&a).ends_with("notes/n.md"));
    assert_eq!(
        tab_colors(&mut a, "n.md").1,
        theme.acc,
        "the active tab of a note"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-21, SPEC-11: a note that shows as it is from the worktree of another session, as the note
// of a spec task, has the danger color, though its key is a path of the checkout.
#[tokio::test]
async fn a_note_shown_as_it_is_from_another_checkout_has_the_danger_color() {
    let d = with_others("as-is");
    let root = d.join("repo");
    for (p, text) in [
        (".git/worktrees/1/commondir", "../..\n"),
        (".worktrees/1/.git", "gitdir: ../../.git/worktrees/1\n"),
        (".worktrees/1/docs/notes/spec.md", "# Spec\n"),
    ] {
        fs::create_dir_all(root.join(p).parent().unwrap()).unwrap();
        fs::write(root.join(p), text).unwrap();
    }
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    let note = root.join(".worktrees/1/docs/notes/spec.md");
    a.files(docs::Msg::library_keep_as_is(note.clone()));
    a.open_file(note);
    a.tick();
    assert!(
        current(&a).ends_with(".worktrees/1/docs/notes/spec.md"),
        "{}",
        current(&a)
    );
    assert_eq!(
        tab_colors(&mut a, "spec.md").1,
        theme.danger,
        "the active tab"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-22: the class follows the disk: a tab of an ignored file whose file goes and comes back
// takes the foreign color again when a look finds it.
#[tokio::test]
async fn the_class_follows_the_disk() {
    let d = with_others("disk");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    assert_eq!(tab_colors(&mut a, "gen.md"), (theme.foreign, theme.bg));
    fs::remove_file(root.join("target/gen.md")).unwrap();
    a.look();
    a.tick();
    assert_eq!(
        tabs(&a).0,
        ["docs/a.md", "target/gen.md"],
        "the inactive tab stays"
    );
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.bg, theme.acc2),
        "a file that is not there tells nothing"
    );
    fs::write(root.join("target/gen.md"), "# Gen\n").unwrap();
    a.look();
    a.tick();
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.foreign, theme.bg),
        "the file came back"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-1, TABS-22: while the float is open, a document that opens behind it opens its tab, and the
// tab has the color of its file. The screen behind the float is dim, so the test reads the class
// that the tab row draws.
#[tokio::test]
async fn a_tab_behind_the_float_has_the_color_of_its_file() {
    let d = with_others("float");
    let root = d.join("repo");
    let mut a = on_a(&root);
    // `alt-n`: a new note in a float.
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));

    a.open_file(root.join("target/gen.md"));
    a.tick();
    assert!(query::docs(&a).float_open(), "the float stays");
    assert!(
        draw(&mut a, 120, 30)[1].contains(" gen.md "),
        "the tab row shows the document behind the float"
    );
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into(), "target/gen.md".into()], 1)
    );
    let whose = colors::whose(&a, "target/gen.md");
    assert_eq!(whose, Whose::Foreign, "the active tab behind the float");
    let _ = fs::remove_dir_all(&d);
}

// TABS-22: an edit of `.gitignore` shows in the colors after the walk of the tree that it starts:
// a tab of a file that git ignores no more has the plain colors.
#[tokio::test]
async fn a_rule_of_git_that_goes_takes_the_foreign_color_away() {
    let d = with_others("rule-goes");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    assert_eq!(tab_colors(&mut a, "gen.md"), (theme.foreign, theme.bg));
    // The source of the tree, which runs while the tree shows, walks the whole tree again after a
    // change of the rules of git.
    a.toggle_tree();
    a.tick();
    fs::write(root.join(".gitignore"), "*.gen.md\n").unwrap();
    let walks = query::docs(&a).tree_view().walks;
    a.tree(docs::Msg::tree_scan_again());
    a.tick();
    assert!(query::docs(&a).tree_view().walks > walks, "the walk came");
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.bg, theme.acc2),
        "git ignores the file no more"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-1, TABS-2, TABS-13: tabs that a state file keeps with `.` or `..` in their paths take the
// path of their file at the start: two tabs of one file are one, and a link to it shows that tab.
#[tokio::test]
async fn saved_tabs_with_dot_dot_take_the_path_of_their_file() {
    let d = scratch("saved-dot-dot");
    let root = d.join("repo");
    saved(&root, |s| {
        let doc = |path: &str| LastDoc {
            path: path.into(),
            ..Default::default()
        };
        let docs = vec![doc("docs/a.md"), doc("docs/x/../b.md"), doc("docs/./b.md")];
        s.session_tabs.insert(
            0,
            tabs_saved::Saved {
                docs,
                active: 2,
                ..Default::default()
            },
        );
        s.session_docs.insert(0, doc("docs/x/../b.md"));
    });
    let mut a = app(&root);
    a.tick();
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into(), "docs/b.md".into()], 1),
        "one tab of b.md, the active one"
    );
    assert!(
        query::state(&a).session_docs.is_empty(),
        "the last document of an older zendo is a tab now (FILES-50)"
    );
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into(), "docs/b.md".into()], 1),
        "the link shows the tab"
    );
    let _ = fs::remove_dir_all(&d);
}

// TABS-22: with the tree hidden, an edit of the `.gitignore` that a tab depends on shows in the
// colors once a look stamps the edited file: a tab of a file that git ignores no more is plain.
#[tokio::test]
async fn an_edit_of_a_rule_file_shows_with_the_tree_hidden() {
    let d = with_others("rule-edit");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    a.look();
    a.tick();
    assert!(!query::state(&a).tree, "the tree is hidden");
    assert_eq!(tab_colors(&mut a, "gen.md"), (theme.foreign, theme.bg));
    let walks = query::docs(&a).tree_view().walks;
    fs::write(root.join(".gitignore"), "*.gen.md\n").unwrap();
    a.look();
    a.tick();
    assert_eq!(
        query::docs(&a).tree_view().walks,
        walks,
        "no walk of the tree"
    );
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.bg, theme.acc2),
        "git ignores the file no more"
    );
    let _ = fs::remove_dir_all(&d);
}
