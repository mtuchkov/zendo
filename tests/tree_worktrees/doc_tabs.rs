//! The tabs of the note pane (docs/zendo/panes/tabs.md): a link opens a tab, a second open shows
//! it, each agent session has its own tabs, and the keys and a click change the active tab.
use crate::common;
use common::waits::tick_until;
use common::{after_a_pause, app, config, draw, key, make_repo, saved, typ};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::path::{Path, PathBuf};
use zendo::core::app::{Focus, Mode};
use zendo::runtime::Driver as App;

/// A repository of this test in a folder of its own, without what an earlier run left: `a.md`
/// links to `b.md` and to `outside`, a file out of the repository.
fn scratch(name: &str) -> PathBuf {
    let d = zendo::runtime::test_folder::temp(&format!("zendo-doc-tabs-{name}"));
    make_repo(&d.join("repo"));
    std::fs::write(d.join("outside.md"), "# Outside\n").unwrap();
    let a = format!(
        "# A\n\nsee docs/b.md and {}\n",
        d.join("outside.md").display()
    );
    for (p, text) in [
        ("docs/a.md", a.as_str()),
        ("docs/b.md", "# B\n\nbee\n"),
        ("docs/c.md", "# C\n"),
    ] {
        std::fs::create_dir_all(d.join("repo").join(p).parent().unwrap()).unwrap();
        std::fs::write(d.join("repo").join(p), text).unwrap();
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
    after_a_pause(a, std::time::Duration::from_millis(300));
    key(a, KeyCode::F(6 + n));
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
    a.tick();
}

fn tabs(a: &App) -> (Vec<String>, usize) {
    let t = zendo::core::app::note_tabs::tabs(a)
        .cloned()
        .unwrap_or_default();
    (t.docs().iter().map(|d| d.path.clone()).collect(), t.index())
}

/// The paths of the tabs of agent session 0 that the next start reads, after `a` ends. The driver
/// of a test writes each save before its step returns, with no timing. The first assertion says
/// what it sees, the state file without the tabs of the model, apart from a wrong path after the
/// restart; it names the causes that can give it and asserts none (B4B-290).
fn saved_tabs(a: App, root: &Path) -> Vec<String> {
    let paths = |tabs: Option<&zendo::core::tabs::saved::Saved>| {
        tabs.map(|t| {
            t.docs
                .iter()
                .map(|d| d.path.clone())
                .collect::<Vec<String>>()
        })
        .unwrap_or_default()
    };
    let (model, file) = (
        paths(a.state.session_tabs.get(&0)),
        paths(zendo::setup::state::State::load(root).session_tabs.get(&0)),
    );
    assert_eq!(
        file,
        model,
        "the state file lacks the last tabs of the model: the last change asked for no save, or the write of the state failed (FAIL-1); the status bar: {:?}",
        a.status.view().said
    );
    drop(a);
    tabs(&app(root)).0
}

fn current(a: &App) -> String {
    a.docs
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-3: each agent session has its own tabs.
#[tokio::test]
async fn each_session_has_its_own_tabs() {
    let d = scratch("sessions");
    let root = d.join("repo");
    let _ = std::fs::remove_dir_all(root.join(".git"));
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4, TABS-8, TABS-9, TABS-10: the file tree changes the active tab; `alt-.`, `alt-,`, `alt-w`
// and a click change the tabs; the last tab does not close.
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
        (vec!["docs/a.md".into(), "docs/c.md".into()], 1),
        "the open changes the active tab"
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
    assert_eq!(tabs(&a), (vec!["docs/a.md".into()], 0));
    alt(&mut a, 'w');
    assert_eq!(tabs(&a).0.len(), 1, "the last tab stays");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-6: a tab of a file outside the repository has the danger color of the theme.
#[tokio::test]
async fn a_tab_outside_the_repository_has_the_danger_color() {
    let d = scratch("outside");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "outside.md", 2);
    assert!(current(&a).ends_with("outside.md"));
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    t.draw(|f| a.draw(f)).unwrap();
    let buf = t.backend().buffer().clone();
    let x = (0..119)
        .find(|&x| buf[(x, 1)].symbol() == "o" && buf[(x + 1, 1)].symbol() == "u")
        .expect("the tab");
    let theme = *zendo::core::app::info::theme(&a);
    assert_eq!(buf[(x, 1)].bg, theme.danger, "the active tab outside");
    // An inactive tab outside: the danger ink on the page, told apart from the active one.
    alt(&mut a, ',');
    t.draw(|f| a.draw(f)).unwrap();
    let buf = t.backend().buffer().clone();
    let x = (0..119)
        .find(|&x| buf[(x, 1)].symbol() == "o" && buf[(x + 1, 1)].symbol() == "u")
        .expect("the tab");
    assert_eq!(
        (buf[(x, 1)].fg, buf[(x, 1)].bg),
        (theme.danger, theme.bg),
        "the inactive tab outside"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-11: a change of the tab in write mode saves the document.
#[tokio::test]
async fn a_change_of_the_tab_saves_the_document() {
    let d = scratch("save");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    typ(&mut a, "zz");
    alt(&mut a, ',');
    assert!(
        std::fs::read_to_string(root.join("docs/b.md"))
            .unwrap()
            .contains("zz")
    );
    assert!(current(&a).ends_with("docs/a.md"));
    let _ = std::fs::remove_dir_all(&d);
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
    let _ = std::fs::remove_dir_all(&d);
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
    std::fs::set_permissions(&docs, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(docs.join("probe"), "x").is_ok() {
        // root writes into a read-only folder: the save cannot fail here.
        std::fs::set_permissions(&docs, std::fs::Permissions::from_mode(0o755)).unwrap();
        return eprintln!("skipped: a read-only folder does not stop this user");
    }
    alt(&mut a, ',');
    std::fs::set_permissions(&docs, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        a.status
            .view()
            .said
            .is_some_and(|f| f.contains("not saved")),
        "the failure is said"
    );
    assert_eq!(tabs(&a).1, 0, "the tab changed");
    assert!(
        !std::fs::read_to_string(root.join("docs/b.md"))
            .unwrap()
            .contains("zz"),
        "the file keeps its text"
    );
    let _ = std::fs::remove_dir_all(&d);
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
        a.overlays.has(zendo::core::app::overlays::Overlay::Help),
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-11: a new note with no text has nothing to save: the tab changes.
#[tokio::test]
async fn an_empty_new_note_does_not_hold_the_tab() {
    let d = scratch("empty-new");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    typ(&mut a, "x");
    key(&mut a, KeyCode::Backspace);
    alt(&mut a, ',');
    assert_eq!(tabs(&a).1, 0, "the tab changes");
    assert!(current(&a).ends_with("docs/a.md"));
    let _ = std::fs::remove_dir_all(&d);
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
    let view = a.docs.writer().view();
    (
        zendo::core::app::fit::shown(a, zendo::core::editor::Pass::Front).text[view.row()]
            .trim()
            .to_string(),
        view.col(),
    )
}

// TABS-8, TABS-16: each tab keeps its document, its first row on the screen and its cursor, also
// when the user leaves it in write mode.
#[tokio::test]
async fn each_tab_keeps_its_place() {
    let d = scratch("places");
    let root = d.join("repo");
    std::fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    std::fs::write(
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
    let (b_place, b_scroll) = (at_cursor(&mut a), a.docs.writer().view().scroll());
    alt(&mut a, ',');
    for _ in 0..20 {
        key(&mut a, KeyCode::Char('j'));
    }
    place(&mut a, "ant line ", 2);
    let a_place = at_cursor(&mut a);
    alt(&mut a, '.');
    assert!(current(&a).ends_with("docs/b.md"));
    assert_eq!(
        (at_cursor(&mut a), a.docs.writer().view().scroll()),
        (b_place.clone(), b_scroll),
        "b keeps its place"
    );
    alt(&mut a, ',');
    assert_eq!(at_cursor(&mut a), a_place, "a keeps its place");
    // Write mode: the cursor of the editor is the place that the tab keeps.
    alt(&mut a, '.');
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Down);
    alt(&mut a, ',');
    alt(&mut a, '.');
    let n: usize = b_place
        .0
        .split_whitespace()
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    let (text, _) = at_cursor(&mut a);
    assert!(
        text.starts_with(&format!("bee line {} ", n + 1)),
        "the place of write mode: {text}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-8, TABS-11: a tab key that changes no tab keeps write mode.
#[tokio::test]
async fn a_tab_key_with_one_tab_keeps_write_mode() {
    let d = scratch("one-tab-write");
    let root = d.join("repo");
    let mut a = on_a(&root);
    key(&mut a, KeyCode::Char('i'));
    alt(&mut a, '.');
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    let _ = std::fs::remove_dir_all(&d);
}

/// The screen place of the tab mark `mark` on the tab row.
fn mark_at(a: &mut App, mark: char) -> Option<(u16, u16)> {
    let rows = draw(a, 60, 30);
    let x = rows[1].find(mark)?;
    Some((rows[1][..x].chars().count() as u16, 1))
}

// TABS-4, TABS-5: the active tab holds what the note pane shows, also while the tree has the
// focus; the tab row shows also one tab, with the name of the document on the screen.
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
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/c.md".into()], 1));
    alt(&mut a, ',');
    alt(&mut a, '.');
    assert!(
        current(&a).ends_with("docs/c.md"),
        "the tab keeps the document of the tree"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-3, TABS-4: back in a session, the note pane shows its active tab, also one that the tree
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-12, TABS-18: a click on a mark of the tab row makes the nearest hidden tab active.
#[tokio::test]
async fn a_click_on_a_mark_shows_the_hidden_tab() {
    let d = scratch("marks");
    let root = d.join("repo");
    for i in 0..8 {
        std::fs::write(root.join(format!("docs/long-name-{i}.md")), "# x\n").unwrap();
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-17: the thirteenth tab of a link closes the tab unused the longest.
#[tokio::test]
async fn at_most_twelve_tabs_open() {
    let d = scratch("limit");
    let root = d.join("repo");
    for i in 0..13 {
        std::fs::write(root.join(format!("docs/n{i}.md")), "# x\n").unwrap();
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-12, TABS-18: a tab wider than the pane leaves room for both marks.
#[tokio::test]
async fn a_wide_tab_leaves_room_for_the_marks() {
    let d = scratch("wide");
    let root = d.join("repo");
    let long = format!("docs/{}.md", "w".repeat(80));
    std::fs::write(root.join(&long), "# x\n").unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.open_in_tab(root.join(&long), None);
    a.open_in_tab(root.join("docs/c.md"), None);
    alt(&mut a, ',');
    let row = draw(&mut a, 60, 30)[1].clone();
    assert!(row.contains('‹') && row.contains('›'), "{row}");
    let _ = std::fs::remove_dir_all(&d);
}

// FILES-51, TABS-19: a tab whose document is missing only in the checkout of the session stays;
// the document on the screen goes into a tab of its own.
#[tokio::test]
async fn a_tab_of_a_document_missing_in_the_session_stays() {
    let d = scratch("missing");
    let root = d.join("repo");
    let _ = std::fs::remove_dir_all(root.join(".git"));
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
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
    std::fs::remove_file(root.join(".worktrees/1/docs/b.md")).unwrap();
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4: the tab of a deleted document takes the next document of the tree.
#[tokio::test]
async fn the_tab_of_a_deleted_document_takes_the_next_one() {
    let d = scratch("deleted");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    std::fs::remove_file(root.join("docs/b.md")).unwrap();
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/c.md".into()], 1));
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4, TABS-16: the tree opens a document that another tab holds: that tab is active, at its
// place.
#[tokio::test]
async fn the_tree_shows_the_tab_that_holds_the_document_at_its_place() {
    let d = scratch("held");
    let root = d.join("repo");
    std::fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    for _ in 0..30 {
        key(&mut a, KeyCode::Char('j'));
    }
    a.tick();
    let (row, scroll) = (
        a.docs.writer().view().row(),
        a.docs.writer().view().scroll(),
    );
    assert!(row > 0);
    alt(&mut a, ',');
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/b.md"));
    a.tick();
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    assert_eq!(
        (
            a.docs.writer().view().row(),
            a.docs.writer().view().scroll()
        ),
        (row, scroll),
        "the place of the tab"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4, FIND-11: find opens a line of a document that another tab holds: the tab is active, and
// the cursor stays on the line of find.
#[tokio::test]
async fn find_keeps_its_line_in_the_tab_that_holds_the_document() {
    let d = scratch("held-find");
    let root = d.join("repo");
    std::fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    for _ in 0..30 {
        key(&mut a, KeyCode::Char('j'));
    }
    a.tick();
    alt(&mut a, ',');
    // As find opens a result: the file, then the row of its line.
    a.open_file(root.join("docs/b.md"));
    a.reader(zendo::core::editor::read::Msg::Jump(60));
    a.tick();
    assert_eq!(tabs(&a).1, 1);
    assert_eq!(a.docs.writer().view().row(), 60, "the line of find");
    // A result on the first line.
    alt(&mut a, ',');
    a.open_file(root.join("docs/b.md"));
    a.reader(zendo::core::editor::read::Msg::Jump(0));
    a.tick();
    assert_eq!(
        (tabs(&a).1, a.docs.writer().view().row()),
        (1, 0),
        "the first line of find"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-13: an active index past the end in the state file does not hold the place still.
#[tokio::test]
async fn an_active_index_past_the_end_lets_the_cursor_move() {
    let d = scratch("index");
    let root = d.join("repo");
    std::fs::write(root.join("docs/b.md"), format!("# B\n\n{}", long("bee"))).unwrap();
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
    assert!(a.docs.writer().view().row() > 0, "the cursor moved");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4, TABS-16: `]` steps to a note that another tab holds: that tab is active, at its place.
#[tokio::test]
async fn the_next_note_shows_the_tab_that_holds_it_at_its_place() {
    let d = scratch("next-note");
    let root = d.join("repo");
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    std::fs::write(
        root.join("docs/notes/2026-12-01-one.md"),
        format!("# One\n\n{}", long("one")),
    )
    .unwrap();
    std::fs::write(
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
    let row = a.docs.writer().view().row();
    assert!(row > 0, "the cursor moved in one.md");
    alt(&mut a, ',');
    assert!(current(&a).ends_with("two.md"), "{}", current(&a));
    // The notes list loads on a worker, and its order can change while it loads: one of `]` and
    // `[` steps to one.md.
    tick_until(&mut a, "the notes list has both notes", |a| {
        a.docs.titles().len() == 2
    });
    for k in [']', '['] {
        if !current(&a).ends_with("one.md") {
            key(&mut a, KeyCode::Char(k));
            a.tick();
        }
    }
    assert!(current(&a).ends_with("one.md"), "{}", current(&a));
    assert_eq!(
        (tabs(&a).1, a.docs.writer().view().row()),
        (1, row),
        "the tab of one.md, at its place"
    );
    let _ = std::fs::remove_dir_all(&d);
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-5: a tab that is not active has the color of a button of an agent session that the chat
// does not show: the second accent.
#[tokio::test]
async fn an_inactive_tab_has_the_color_of_an_inactive_session_button() {
    let d = scratch("colors");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/b.md"), None);
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    t.draw(|f| a.draw(f)).unwrap();
    let buf = t.backend().buffer().clone();
    let at = |s: &str| {
        (0..118)
            .find(|&x| (0..s.len()).all(|k| buf[(x + k as u16, 1)].symbol() == &s[k..k + 1]))
            .expect(s)
    };
    let theme = *zendo::core::app::info::theme(&a);
    assert_eq!(
        (buf[(at("a.md"), 1)].bg, buf[(at("a.md"), 1)].fg),
        (theme.acc2, theme.bg),
        "inactive"
    );
    assert_eq!(buf[(at("b.md"), 1)].bg, theme.acc, "active");
    let _ = std::fs::remove_dir_all(&d);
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
    a.step(zendo::core::app::float::open_float);
    draw(&mut a, 120, 30);
    let float = a.docs.writer().float().map(|f| f.rect).expect("the float");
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
    assert!(a.docs.writer().float().is_some(), "the float stays");
    assert_eq!(tabs(&a).0.len(), 3, "no tab closed");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-14, FILES-53: a rename in zendo changes the path of the tab that had the file; the tab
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
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some("docs/b.md".into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-14, FILES-53 (B4A-1): a rename in the checkout of one session renames the tabs and the last
// document of the sessions whose checkout holds the file, not those of a session whose file of the
// same name did not move.
#[tokio::test]
async fn a_rename_in_a_worktree_keeps_the_tabs_of_the_main_checkout() {
    let d = scratch("rename-worktree");
    let root = d.join("repo");
    let _ = std::fs::remove_dir_all(root.join(".git"));
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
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
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some(".worktrees/1/docs/b.md".into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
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
    // FILES-53 (B4A-11): the last document of session 0 is the file of the main checkout, which
    // did not move; that of session 1 follows its file.
    let last = |a: &App, n: usize| a.state.session_docs.get(&n).map(|d| d.path.clone());
    assert_eq!(
        (last(&a, 0).as_deref(), last(&a, 1).as_deref()),
        (Some("docs/b.md"), Some("docs/z.md"))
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-14, FIND-8 (B4B-223): a rename of a folder in zendo changes the paths of the tabs and of
// the recent files under it, as the editor follows its document.
#[tokio::test]
async fn a_rename_of_a_folder_changes_the_paths_of_its_tabs() {
    let d = scratch("rename-folder");
    let root = d.join("repo");
    for name in ["docs/f/x.md", "docs/f/y.md"] {
        std::fs::create_dir_all(root.join(name).parent().unwrap()).unwrap();
        std::fs::write(root.join(name), "# X\n").unwrap();
    }
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/f/x.md"), None);
    a.tick();
    a.open_in_tab(root.join("docs/f/y.md"), None);
    a.tick();
    assert_eq!(tabs(&a).0, ["docs/a.md", "docs/f/x.md", "docs/f/y.md"]);
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some("docs/f".into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
    for _ in 0..20 {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "g");
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(
        root.join("docs/g/y.md").is_file(),
        "the folder has its new name"
    );
    assert_eq!(tabs(&a).0, ["docs/a.md", "docs/g/x.md", "docs/g/y.md"]);
    let recent: Vec<String> = a.state.recent.iter().map(|o| o.path.clone()).collect();
    assert!(
        !recent.iter().any(|p| p.starts_with("docs/f/"))
            && recent.iter().any(|p| p == "docs/g/y.md"),
        "{recent:?}"
    );
    assert_eq!(
        saved_tabs(a, &root),
        ["docs/a.md", "docs/g/x.md", "docs/g/y.md"],
        "the state file has the new paths"
    );
    let _ = std::fs::remove_dir_all(&d);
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
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    d
}

/// The ink and the background of the tab `name` in the tab row, and the theme.
fn tab_colors(a: &mut App, name: &str) -> (ratatui::style::Color, ratatui::style::Color) {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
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
    let theme = *zendo::core::app::info::theme(&a);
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-21: a tab of a file of another checkout has the danger color, also when the folder of that
// checkout is in the checkout of the session: a worktree is no submodule.
#[tokio::test]
async fn a_tab_of_a_file_of_another_checkout_has_the_danger_color() {
    let d = with_others("other-checkout");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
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
    let _ = std::fs::remove_dir_all(&d);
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
    let theme = *zendo::core::app::info::theme(&a);
    assert_eq!(tabs(&a).0, ["docs/a.md", "target/gen.md"]);
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.foreign, theme.bg),
        "the inactive tab of an ignored file"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-14, TABS-22: a tab whose file gets a name that git ignores takes the foreign color.
#[tokio::test]
async fn a_tab_of_a_file_renamed_to_an_ignored_name_has_the_foreign_color() {
    let d = with_others("foreign-rename");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    assert_eq!(
        tab_colors(&mut a, "b.md").1,
        theme.acc,
        "the active tab of the checkout"
    );
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some("docs/b.md".into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-6, TABS-22: a path through `..` gives the tab of its file: in the checkout the key of the
// file and its color, out of the repository the danger color.
#[tokio::test]
async fn a_tab_of_a_path_through_dot_dot_has_the_color_of_its_file() {
    let d = with_others("dot-dot");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-6, FILES-49: a note of a notes folder outside the repository keeps the plain colors.
#[tokio::test]
async fn a_tab_of_a_notes_folder_outside_the_repository_has_the_plain_colors() {
    let d = with_others("notes-outside");
    let root = d.join("repo");
    std::fs::create_dir_all(d.join("notes")).unwrap();
    std::fs::write(d.join("notes/n.md"), "# Note\n").unwrap();
    let mut a = App::new(zendo::core::app::Config {
        notes_dir: d.join("notes"),
        ..config(&root)
    })
    .unwrap();
    a.open_file(root.join("docs/a.md"));
    a.tick();
    let theme = *zendo::core::app::info::theme(&a);
    a.open_in_tab(d.join("notes/n.md"), None);
    a.tick();
    assert!(current(&a).ends_with("notes/n.md"));
    assert_eq!(
        tab_colors(&mut a, "n.md").1,
        theme.acc,
        "the active tab of a note"
    );
    let _ = std::fs::remove_dir_all(&d);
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
        std::fs::create_dir_all(root.join(p).parent().unwrap()).unwrap();
        std::fs::write(root.join(p), text).unwrap();
    }
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
    let note = root.join(".worktrees/1/docs/notes/spec.md");
    a.files(zendo::core::library::Msg::KeepAsIs(note.clone()));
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
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: the class follows the disk: a tab of an ignored file whose file goes and comes back
// takes the foreign color again when a look finds it.
#[tokio::test]
async fn the_class_follows_the_disk() {
    let d = with_others("disk");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    assert_eq!(tab_colors(&mut a, "gen.md"), (theme.foreign, theme.bg));
    std::fs::remove_file(root.join("target/gen.md")).unwrap();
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
    std::fs::write(root.join("target/gen.md"), "# Gen\n").unwrap();
    a.look();
    a.tick();
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.foreign, theme.bg),
        "the file came back"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4, TABS-22: while the float is open, the tab row shows the document behind it in its active
// tab, though no tab holds it yet: that tab has the color of its file too. The screen behind the
// float is dim, so the test reads the class that the tab row draws.
#[tokio::test]
async fn a_tab_behind_the_float_has_the_color_of_its_file() {
    let d = with_others("float");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.step(zendo::core::app::float::open_float);
    a.open_file(root.join("target/gen.md"));
    a.tick();
    assert!(a.docs.writer().float().is_some(), "the float stays");
    assert!(
        draw(&mut a, 120, 30)[1].starts_with(" gen.md "),
        "the tab row shows the document behind the float"
    );
    assert_eq!(tabs(&a).0, ["docs/a.md"], "no tab holds it yet");
    let whose = zendo::core::app::note_tabs::colors::whose(&a, "target/gen.md");
    assert_eq!(
        whose,
        zendo::core::tabs::whose::Whose::Foreign,
        "the active tab behind the float"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: an edit of `.gitignore` shows in the colors after the walk of the tree that it starts:
// a tab of a file that git ignores no more has the plain colors.
#[tokio::test]
async fn a_rule_of_git_that_goes_takes_the_foreign_color_away() {
    let d = with_others("rule-goes");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    assert_eq!(tab_colors(&mut a, "gen.md"), (theme.foreign, theme.bg));
    // The source of the tree, which runs while the tree shows, walks the whole tree again after a
    // change of the rules of git.
    a.step(zendo::core::app::modes::toggle_tree);
    a.tick();
    std::fs::write(root.join(".gitignore"), "*.gen.md\n").unwrap();
    let walks = a.docs.tree_view().walks;
    a.tree(zendo::core::tree::Msg::ScanAgain);
    a.tick();
    assert!(a.docs.tree_view().walks > walks, "the walk came");
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.bg, theme.acc2),
        "git ignores the file no more"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-1, TABS-2, TABS-13: tabs that a state file keeps with `.` or `..` in their paths take the
// path of their file at the start: two tabs of one file are one, and a link to it shows that tab.
#[tokio::test]
async fn saved_tabs_with_dot_dot_take_the_path_of_their_file() {
    let d = scratch("saved-dot-dot");
    let root = d.join("repo");
    saved(&root, |s| {
        let doc = |path: &str| zendo::setup::state::LastDoc {
            path: path.into(),
            ..Default::default()
        };
        let docs = vec![doc("docs/a.md"), doc("docs/x/../b.md"), doc("docs/./b.md")];
        s.session_tabs.insert(
            0,
            zendo::core::tabs::saved::Saved {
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
    assert_eq!(
        a.state.session_docs.get(&0).map(|d| d.path.as_str()),
        Some("docs/b.md")
    );
    a.open_in_tab(root.join("docs/b.md"), None);
    a.tick();
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into(), "docs/b.md".into()], 1),
        "the link shows the tab"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-22: with the tree hidden, an edit of the `.gitignore` that a tab depends on shows in the
// colors once a look stamps the edited file: a tab of a file that git ignores no more is plain.
#[tokio::test]
async fn an_edit_of_a_rule_file_shows_with_the_tree_hidden() {
    let d = with_others("rule-edit");
    let root = d.join("repo");
    let mut a = on_a(&root);
    let theme = *zendo::core::app::info::theme(&a);
    a.open_in_tab(root.join("target/gen.md"), None);
    a.tick();
    alt(&mut a, ',');
    a.look();
    a.tick();
    assert!(!a.state.tree, "the tree is hidden");
    assert_eq!(tab_colors(&mut a, "gen.md"), (theme.foreign, theme.bg));
    let walks = a.docs.tree_view().walks;
    std::fs::write(root.join(".gitignore"), "*.gen.md\n").unwrap();
    a.look();
    a.tick();
    assert_eq!(a.docs.tree_view().walks, walks, "no walk of the tree");
    assert_eq!(
        tab_colors(&mut a, "gen.md"),
        (theme.bg, theme.acc2),
        "git ignores the file no more"
    );
    let _ = std::fs::remove_dir_all(&d);
}
