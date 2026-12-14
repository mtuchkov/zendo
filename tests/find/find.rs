//! Find (docs/zendo/find.md): `alt-/` and `/` open the find panel; with an empty query it lists the
//! recent files, with a query the files by path and then by text; the preview shows the selection.
//! The search in the text runs on a worker: `settle_find` waits for it.

use crate::common;
use common::{app, draw, draw_at, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::{Path, PathBuf};
use zendo::core::app::{Focus, Mode};
use zendo::runtime::Driver as App;

const A: &str = "docs/a.md";
const B: &str = "docs/b.md";
const C: &str = "docs/c.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (A, "# Alpha\n\nThe first file.\n"),
        (B, "# Beta\n\nThe second file.\n"),
        (C, "# Gamma\n\nThe third file.\n"),
        ("docs/notes/2026-11-12-idea.md", "# Idea\n\nA note.\n"),
    ]
}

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
    a.docs
        .find_view()
        .rows
        .iter()
        .map(|i| i.path.strip_prefix(root).unwrap().display().to_string())
        .collect()
}

fn find_app(name: &str) -> (PathBuf, App) {
    let root = repo(name, &files());
    let a = app(&root);
    (root, a)
}

/// The file of the preview `ticket` came, as the runtime tells it.
fn preview(
    ticket: zendo::core::app::Ticket,
    note: Option<Box<zendo::docs::notes::Note>>,
) -> zendo::core::app::Msg {
    zendo::core::app::Msg::Docs(zendo::core::docs::News::Find(
        zendo::core::find::News::Preview {
            ticket,
            note,
            kept: None,
        },
    ))
}

// FIND-3, TICKET-5: the preview is of the selected row. The runtime reads its file; an answer
// for a row that the selection left is dropped, and the last preview shows until the next comes.
#[tokio::test]
async fn the_preview_takes_the_answer_for_the_selected_row() {
    use zendo::core::app::{Cmd, Msg};
    let (root, mut a) = find_app("find-preview-late");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    open(&mut a, &root, C);
    alt(&mut a, '/');
    a.settle_find();
    let first = a
        .docs
        .find_view()
        .preview
        .map(|p| p.note)
        .map(|n| n.title.clone())
        .expect("the preview of the first row");
    // One step alone, without the runtime: the selection moves, and the model asks for a file.
    let at = zendo::runtime::clock::now();
    let down = Msg::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    let asked = |commands: Vec<Cmd>| {
        commands.into_iter().find_map(|c| {
            if let Cmd::Docs(zendo::core::docs::Cmd::Find(zendo::core::find::Cmd::Preview {
                ticket,
                path,
                ..
            })) = c
            {
                Some((ticket, path))
            } else {
                None
            }
        })
    };
    let (old, _) = asked(a.commands_of(down, at)).expect("a move asks for the preview");
    assert_eq!(
        a.docs
            .find_view()
            .preview
            .map(|p| p.note)
            .map(|n| n.title.clone()),
        Some(first),
        "the last preview shows"
    );
    let up = Msg::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    let (new, path) = asked(a.commands_of(up, at)).expect("the move back asks again");
    let note = |title: &str| {
        Some(Box::new(zendo::docs::notes::Note::of(
            &path,
            format!("# {title}\n"),
            chrono::Local::now(),
        )))
    };
    a.commands_of(preview(old, note("Late")), at);
    assert_ne!(
        a.docs
            .find_view()
            .preview
            .map(|p| p.note)
            .map(|n| n.title.as_str()),
        Some("Late"),
        "the answer for the row that the selection left"
    );
    a.commands_of(preview(new, note("Now")), at);
    assert_eq!(
        a.docs
            .find_view()
            .preview
            .map(|p| p.note)
            .map(|n| n.title.as_str()),
        Some("Now")
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-1: alt-/ opens the find panel in write mode (no `/` is typed), in the chat, in the file
// tree, and `/` in read mode.
#[tokio::test]
async fn alt_slash_opens_find_from_every_pane() {
    let (root, _) = find_app("find-every-pane");
    type Setup = (&'static str, fn(&mut App));
    let setups: [Setup; 4] = [
        ("write", |a| key(a, KeyCode::Char('i'))),
        ("chat", |a| key(a, KeyCode::Char('c'))),
        ("tree", |a| alt(a, 'b')),
        ("read", |_| {}),
    ];
    for (name, setup) in setups {
        let mut a = app(&root);
        open(&mut a, &root, A);
        draw(&mut a, 140, 40);
        setup(&mut a);
        draw(&mut a, 140, 40);
        if name == "read" {
            key(&mut a, KeyCode::Char('/'));
        } else {
            alt(&mut a, '/');
        }
        assert_eq!(
            (
                a.overlays.has(zendo::core::app::overlays::Overlay::Find),
                a.docs.find_view().query.text()
            ),
            (true, ""),
            "{name}"
        );
        assert!(
            !std::fs::read_to_string(root.join(A)).unwrap().contains('/'),
            "{name}: no `/` typed"
        );
        a.stop_all();
    }
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-2: with an empty query the list has the recent files, the most recent first, without the
// open file; the first row is selected.
#[tokio::test]
async fn an_empty_query_lists_the_recent_files() {
    let (root, mut a) = find_app("find-recent");
    for f in [A, B, C] {
        open(&mut a, &root, f);
    }
    alt(&mut a, '/');
    assert_eq!(listed(&a, &root), vec![B, A]);
    assert_eq!(a.docs.find_view().sel, 0);
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        (
            a.docs.writer().mode(),
            a.docs.library_view().current.cloned()
        ),
        (Mode::Read, Some(root.join(B))),
        "alt-/ enter goes back to the file before"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-3: a move in the list shows the selected file in the preview, as read mode shows it.
#[tokio::test]
async fn moving_in_the_list_shows_the_preview() {
    let (root, mut a) = find_app("find-preview");
    for f in [A, B, C] {
        open(&mut a, &root, f);
    }
    alt(&mut a, '/');
    key(&mut a, KeyCode::Down);
    let screen = draw(&mut a, 140, 40);
    let row = screen
        .iter()
        .position(|l| l.contains("The first file."))
        .unwrap_or_else(|| panic!("no preview:\n{}", screen.join("\n")));
    assert!(
        screen[..row]
            .iter()
            .any(|l| l.matches("Alpha").count() >= 1),
        "the title of the preview above its text"
    );
    assert!(
        !screen.join("\n").contains("The second file."),
        "only the selected file"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-4: the recent files are in the state of the repository and stay after a restart.
#[tokio::test]
async fn the_recent_files_stay_after_a_restart() {
    let (root, mut a) = find_app("find-restart");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    a.stop_all();
    drop(a);
    let mut a = app(&root);
    open(&mut a, &root, C);
    alt(&mut a, '/');
    assert_eq!(listed(&a, &root), vec![B, A]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-5: a row shows the title, the path and when the user opened the file.
#[tokio::test]
async fn the_row_shows_title_path_and_time() {
    let (root, mut a) = find_app("find-row");
    let opened = chrono::Local::now();
    open(&mut a, &root, A);
    let shown = chrono::Local::now();
    open(&mut a, &root, B);
    alt(&mut a, '/');
    draw(&mut a, 140, 40);
    // The time that zendo recorded at the open is the time of the open; the row shows it, drawn on
    // that day, so that a change of the minute or of the day during the test changes nothing.
    let item = a
        .docs
        .find_view()
        .rows
        .iter()
        .find(|i| i.title == "Alpha")
        .cloned();
    let at = item
        .and_then(|i| i.at)
        .expect("the recent file Alpha has the time of its open");
    assert!(
        opened <= at && at <= shown,
        "Alpha opened between {opened} and {shown}, recorded {at}"
    );
    // The draw comes six hours away from the open, on the same day: the row shows the time of the
    // open, not the time of the draw.
    let later = at
        + chrono::Duration::hours(if chrono::Timelike::hour(&at) < 12 {
            6
        } else {
            -6
        });
    let screen = draw_at(
        &mut a,
        140,
        40,
        zendo::core::app::At {
            instant: std::time::Instant::now(),
            local: later,
        },
    );
    let row = screen
        .iter()
        .find(|l| l.contains("Alpha"))
        .unwrap_or_else(|| panic!("{}", screen.join("\n")));
    let hm = |t: chrono::DateTime<chrono::Local>| t.format("%H:%M").to_string();
    assert!(
        row.contains(A) && row.contains(&hm(at)) && !row.contains(&hm(later)),
        "{row}, opened at {at}, drawn at {later}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-6: a file that only the preview of the file tree showed is not a recent file.
#[tokio::test]
async fn a_tree_preview_is_not_recent() {
    let (root, mut a) = find_app("find-tree-preview");
    open(&mut a, &root, A);
    // The tree is on the screen and has the keys: the focus is on a pane that shows (LAYOUT-3).
    a.toggle_tree();
    a.tick();
    a.focus_on(Focus::Tree);
    a.open_file(root.join(B));
    a.tick();
    open(&mut a, &root, C);
    alt(&mut a, '/');
    assert_eq!(listed(&a, &root), vec![A]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-7: a recent file that is gone does not show.
#[tokio::test]
async fn a_deleted_file_is_not_recent() {
    let (root, mut a) = find_app("find-deleted");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    open(&mut a, &root, C);
    std::fs::remove_file(root.join(A)).unwrap();
    alt(&mut a, '/');
    assert_eq!(listed(&a, &root), vec![B]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-8: a file that the user renames in zendo keeps its place in the recent files.
#[tokio::test]
async fn a_rename_keeps_the_recent_place() {
    let (root, mut a) = find_app("find-rename");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    open(&mut a, &root, C);
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some(PathBuf::from(A)),
        what: 'r',
        works: false,
        at: String::new(),
    });
    for _ in 0.."a.md".len() {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "alpha.md");
    key(&mut a, KeyCode::Enter);
    assert!(root.join("docs/alpha.md").exists());
    alt(&mut a, '/');
    assert_eq!(listed(&a, &root), vec![B, "docs/alpha.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-9, FIND-28: a query lists the docs whose path has every word, then the docs whose text has
// it, without regard to letter case; code is not a doc.
#[tokio::test]
async fn a_query_finds_paths_then_text() {
    let root = repo(
        "find-query",
        &[
            ("docs/design.md", "# Design\n\nWe drink TEA here.\n"),
            ("docs/tea-notes.md", "# Notes\n\nNothing.\n"),
            ("src/tea.rs", "fn main() {}\n"),
        ],
    );
    let mut a = app(&root);
    alt(&mut a, '/');
    typ(&mut a, "tea");
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["docs/tea-notes.md", "docs/design.md"],
        "the path first, then the text"
    );
    typ(&mut a, " notes");
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["docs/tea-notes.md"],
        "every word of the path"
    );
    let _ = std::fs::remove_dir_all(&root);
}

fn long_design() -> String {
    let mut s = "# Design\n\n".to_string();
    for i in 1..=60 {
        s += &format!("Paragraph {i} of the design.\n\n");
    }
    s + "The coffee machine is eventually consistent.\n"
}

// FIND-10, FIND-11: the preview of a match in the text shows the line of the match; enter opens
// the file at that line.
#[tokio::test]
async fn the_preview_shows_the_match_and_enter_opens_at_it() {
    let design = long_design();
    let root = repo("find-match", &[("docs/design.md", design.as_str())]);
    let mut a = app(&root);
    alt(&mut a, '/');
    typ(&mut a, "coffee");
    a.settle_find();
    assert_eq!(listed(&a, &root), vec!["docs/design.md"]);
    let screen = draw(&mut a, 140, 40).join("\n");
    assert!(
        screen.contains("The coffee machine is eventually consistent."),
        "the line of the match:\n{screen}"
    );
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        (
            a.docs.writer().mode(),
            a.docs.library_view().current.cloned()
        ),
        (Mode::Read, Some(root.join("docs/design.md")))
    );
    draw(&mut a, 140, 40);
    assert!(
        zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text
            [a.docs.writer().view().row()]
        .contains("coffee"),
        "the cursor on the match: {}",
        zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text
            [a.docs.writer().view().row()]
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-12: esc closes the panel and changes nothing.
#[tokio::test]
async fn esc_changes_nothing() {
    let (root, mut a) = find_app("find-esc");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    draw(&mut a, 140, 40);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 140, 40);
    let cursor = (a.docs.writer().editor().row, a.docs.writer().editor().col);
    alt(&mut a, '/');
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        (
            a.docs.writer().mode(),
            a.focus,
            a.docs.library_view().current.cloned(),
            (a.docs.writer().editor().row, a.docs.writer().editor().col)
        ),
        (Mode::Write, Focus::Note, Some(root.join(B)), cursor)
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-13: in a narrow panel the preview stands under the list.
#[tokio::test]
async fn a_narrow_panel_shows_the_preview_under_the_list() {
    let (root, mut a) = find_app("find-narrow");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    alt(&mut a, '/');
    for (w, under) in [(140, false), (90, true)] {
        let screen = draw(&mut a, w, 40);
        let at = |s: &str| {
            screen
                .iter()
                .enumerate()
                .find_map(|(y, l)| l.find(s).map(|x| (y, l[..x].chars().count())))
                .unwrap_or_else(|| panic!("no {s}:\n{}", screen.join("\n")))
        };
        let ((path_y, path_x), (text_y, text_x)) = (at(A), at("The first file."));
        assert_eq!(
            text_x < path_x,
            under,
            "{w} columns:\n{}",
            screen.join("\n")
        );
        assert!(
            text_y > path_y,
            "{w} columns: the text of the preview is under its title"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-16: the text of a file in a hidden folder or that git ignores is not searched.
#[tokio::test]
async fn ignored_files_are_not_searched() {
    let root = repo(
        "find-ignored",
        &[
            (".gitignore", "build/\n"),
            ("build/out.md", "# Out\n\nzebra\n"),
            (".hidden/x.md", "# X\n\nzebra\n"),
            ("docs/d.md", "# D\n\nzebra\n"),
        ],
    );
    let mut a = app(&root);
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    assert_eq!(listed(&a, &root), vec!["docs/d.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-22 (FIND-17 retired): `/` in the Notes view of the tree opens the find panel.
#[tokio::test]
async fn slash_in_the_notes_list_opens_find() {
    let (root, mut a) = find_app("find-notes-list");
    key(&mut a, KeyCode::Char('o'));
    assert_eq!(a.focus, Focus::Tree);
    key(&mut a, KeyCode::Char('/'));
    assert!(a.overlays.has(zendo::core::app::overlays::Overlay::Find));
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-6, FIND-31: a new note from the float is a recent file when the float closes; a note shows
// in All, not in Docs.
#[tokio::test]
async fn a_note_from_the_float_is_recent() {
    let (root, mut a) = find_app("find-float");
    open(&mut a, &root, A);
    open(&mut a, &root, B);
    alt(&mut a, 'n');
    typ(&mut a, "Tea");
    key(&mut a, KeyCode::Esc);
    alt(&mut a, '/');
    assert_eq!(listed(&a, &root), vec![A], "Docs has no notes");
    key(&mut a, KeyCode::Tab);
    key(&mut a, KeyCode::Tab);
    let got = listed(&a, &root);
    assert!(got[0].ends_with("-tea.md") && got[1] == A, "{got:?}");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-18: while the notes repo is on, a query in Notes mode finds the notes of the repository in
// the notes repo, by path and by text.
#[tokio::test]
async fn a_query_finds_the_notes_of_the_notes_repo() {
    let root = repo("find-notes-repo", &files());
    let notes = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-ui-find-notes-repo-notes-{}",
        zendo::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&notes);
    std::fs::create_dir_all(&notes).unwrap();
    std::fs::write(
        notes.join("2026-11-13-spotify.md"),
        "# Spotify\n\nChoose the playlist.\n",
    )
    .unwrap();
    std::fs::write(
        notes.join("2026-11-13-other.md"),
        "# Other\n\nA PLAYLIST too.\n",
    )
    .unwrap();
    let mut a = App::new(zendo::core::app::Config {
        root: root.clone(),
        notes_dir: notes.clone(),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: Default::default(),
        offline: false,
        notes_repo: Some(zendo::setup::config::NotesRepo {
            path: notes.clone(),
            machine: "m".into(),
            sync_seconds: 15,
        }),
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    })
    .unwrap();
    let got = |a: &App| {
        a.docs
            .find_view()
            .rows
            .iter()
            .map(|i| i.path.to_path_buf())
            .collect::<Vec<_>>()
    };
    alt(&mut a, '/');
    a.on_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
    typ(&mut a, "spotify");
    a.settle_find();
    assert_eq!(
        got(&a),
        vec![notes.join("2026-11-13-spotify.md")],
        "by path"
    );
    key(&mut a, KeyCode::Esc);
    alt(&mut a, '/');
    a.on_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
    typ(&mut a, "playlist");
    a.settle_find();
    let paths = got(&a);
    assert_eq!(paths.len(), 2, "by text: {paths:?}");
    assert!(
        paths.contains(&notes.join("2026-11-13-other.md")),
        "{paths:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&notes);
}

// FIND-1, LAYOUT-1: the find panel on a terminal of a few rows draws what fits, and zendo does not
// stop.
#[tokio::test]
async fn the_find_panel_draws_on_a_low_terminal() {
    use zendo::core::app::Msg;
    let root = repo(
        "find-low",
        &[("docs/notes/2026-11-20-a.md", "# A\n\nfirst\n")],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join("docs/notes/2026-11-20-a.md"));
    key(&mut a, KeyCode::Char('/'));
    assert!(a.overlays.has(zendo::core::app::overlays::Overlay::Find));
    for height in (1..10).rev() {
        a.send(Msg::Resize { width: 80, height });
        draw(&mut a, 80, height);
    }
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-12: `esc` gives the focus back to the pane under the panel.
#[tokio::test]
async fn esc_gives_the_focus_back() {
    let (root, mut a) = find_app("find-focus-back");
    a.toggle_tree();
    assert_eq!(a.focus, zendo::core::app::Focus::Tree);
    alt(&mut a, '/');
    a.focus_on(zendo::core::app::Focus::Note);
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        a.focus,
        zendo::core::app::Focus::Tree,
        "the focus of the pane under the panel comes back"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// The lines of the long files of these tests: some screens, so that a window is not the file.
const LINES: usize = 240;

/// A code file of `LINES` lines.
fn large_code(root: &Path, rel: &str) {
    let code: String = (0..LINES)
        .map(|i| format!("    let value_{i} = compute(\"text {i}\", {i} + 1); // note {i}\n"))
        .collect();
    std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
    std::fs::write(root.join(rel), code).unwrap();
}

/// An app of `root` with the note `A` open, and a terminal on the full screen: the note pane
/// does not show.
fn under_a_terminal(root: &Path) -> App {
    let mut a = App::new(zendo::core::app::Config {
        programs: zendo::core::app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(root)
    })
    .unwrap();
    open(&mut a, root, A);
    draw(&mut a, 160, 40);
    a.open_panel();
    a.on_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE));
    draw(&mut a, 160, 40);
    a.on_key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL));
    draw(&mut a, 160, 40);
    assert!(
        zendo::core::ui::layout(&a, zendo::core::editor::Pass::Front)
            .note_area()
            .is_none(),
        "the note pane does not show"
    );
    a
}

// DOC-9, DOC-25, BUDGET-1: a document that opens while the note pane does not show (a terminal on
// the full screen) renders at most a window in `update`, as an open in a pane that shows; the
// pane that shows again renders a window too.
#[tokio::test(flavor = "multi_thread")]
async fn an_open_under_a_full_screen_terminal_renders_a_window() {
    use zendo::core::app::{Cmd, Msg};
    let root = repo("find-open-hidden", &files());
    large_code(&root, "src/large.rs");
    let mut a = under_a_terminal(&root);
    a.alone(|app, cmds| zendo::core::app::files::open_file(app, cmds, root.join("src/large.rs")));
    let asked = a.waiting().iter().find_map(|c| match c {
        Cmd::Docs(zendo::core::docs::Cmd::Library(zendo::core::library::Cmd::OpenDocument {
            ticket,
            path,
            text,
            wrap,
            visible,
        })) => Some(Cmd::Docs(zendo::core::docs::Cmd::Library(
            zendo::core::library::Cmd::OpenDocument {
                ticket: *ticket,
                path: path.clone(),
                text: text.clone(),
                wrap: *wrap,
                visible: *visible,
            },
        ))),
        _ => None,
    });
    let answers = zendo::runtime::perform::perform(
        asked.expect("the open is a command"),
        &zendo::runtime::perform::Context::new(root.clone()),
    );
    let answer = answers
        .into_iter()
        .find(|m| {
            matches!(
                m,
                Msg::Docs(zendo::core::docs::News::Library(
                    zendo::core::library::News::Opened { .. }
                ))
            )
        })
        .expect("the answer of the open");
    a.commands_of(answer, zendo::runtime::clock::now());
    let in_update = a.docs.writer().renders();
    draw(&mut a, 160, 40);
    // The find panel takes the terminal from the full screen: the note pane shows under it.
    alt(&mut a, '/');
    draw(&mut a, 160, 40);
    let shows = zendo::core::ui::layout(&a, zendo::core::editor::Pass::Front)
        .note_area()
        .is_some();
    let rendered = a.docs.writer().renders();
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
    assert!(shows, "the note pane shows after the open");
    assert!(
        in_update < LINES / 2,
        "the `update` of the answer renders a window: {in_update} of {LINES} lines"
    );
    assert!(
        rendered < LINES / 2,
        "no draw and no key after it renders the whole document: {rendered} of {LINES} lines"
    );
}

// DOC-25, BUDGET-1: while the note pane does not show, the model keeps the rows of the open
// document for the main area, up to a window: after a new width of the screen, a reader of the
// rows, as the status bar with its words, finds them in the model and renders no whole document.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_width_under_a_full_screen_terminal_renders_a_window() {
    use zendo::core::app::Msg;
    let note: String = (0..LINES).map(|i| format!("Line {i} with **bold** text and words that wrap over the rows of a narrow pane.\n\n")).collect();
    let mut all = files();
    all[0] = (A, Box::leak(format!("# Alpha\n\n{note}").into_boxed_str()));
    let root = repo("find-resize-hidden", &all);
    let mut a = under_a_terminal(&root);
    let wide = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front)
        .text
        .to_vec();
    a.send(Msg::Resize {
        width: 44,
        height: 30,
    });
    let narrow = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front)
        .text
        .to_vec();
    let rendered = a.docs.writer().renders();
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        wide.iter().take(30).any(|row| row.chars().count() > 44),
        "the rows of the wide screen: {:?}",
        &wide[..8]
    );
    assert!(
        narrow.iter().take(30).all(|row| row.chars().count() <= 44),
        "the rows of the model have the new width: {:?}",
        &narrow[..8]
    );
    assert!(
        rendered < LINES / 2,
        "the model rendered a window at the new width: {rendered} of {LINES} blocks"
    );
}

// FIND-3, BUDGET-1: the preview of a large file renders the rows of its window only: the command
// of the preview renders a window of the file, away from the loop, and the view renders no whole
// file; the preview shows the file as read mode shows it.
#[tokio::test]
async fn the_preview_of_a_large_file_renders_its_window() {
    let (root, mut a) = find_app("find-preview-large");
    large_code(&root, "src/large.py");
    a.look();
    draw(&mut a, 160, 40);
    alt(&mut a, '/');
    key(&mut a, KeyCode::Tab);
    a.send(zendo::core::app::Msg::Paste("large".into()));
    a.settle_find();
    assert_eq!(
        a.docs
            .find_view()
            .preview
            .map(|p| p.note)
            .map(|n| n.path.clone()),
        Some(root.join("src/large.py")),
        "the preview is the large file: {:?}",
        listed(&a, &root)
    );
    let in_command = a
        .docs
        .find_view()
        .preview
        .and_then(|p| p.rows)
        .map(|(kept, _)| (kept.renders(), kept.line_count()));
    let screen = draw(&mut a, 160, 40);
    let after = a
        .docs
        .find_view()
        .preview
        .and_then(|p| p.rows)
        .map(|(kept, _)| kept.renders());
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(
        after,
        in_command.map(|(rendered, _)| rendered),
        "the draw renders no block of the file"
    );
    assert!(
        in_command.is_some_and(|(rendered, lines)| lines == LINES
            && rendered > 0
            && rendered < LINES / 2),
        "the command renders a window of the file (rendered, lines): {in_command:?}"
    );
    assert!(
        screen.iter().any(|l| l.contains("let value_0 = compute")),
        "the preview shows the top of the file:\n{}",
        screen.join("\n")
    );
}
