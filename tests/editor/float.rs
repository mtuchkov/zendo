//! The new note in a float (docs/zendo/float.md): alt-n from every pane, only the float on the
//! screen, esc saves and gives the screen back.
use crate::common;
use crate::common::file_act;
use common::claude::{MockClaude, mock_claude};
use common::{app, config, ctrl, draw, key, on_branch, open_step, repo, saved, typ, until};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::agent::LinkNews;
use zendo::core::app::query;
use zendo::core::app::{At, Focus, Mode, NEW_KEY, fit, info, input, overlays};
use zendo::core::docs::editor::read;
use zendo::core::media::music;
use zendo::core::shared::read_place;
use zendo::core::shared::tree;
use zendo::core::{agent, app as core_app};
use zendo::keys::Pane;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::platform::Driver as App;
use zendo::setup::config::AgentEnv;
use zendo::text::decor::Decor;

const NOTE: &str = "docs/notes/2026-11-12-idea.md";
const DESIGN: &str = "docs/design.md";

fn files() -> Vec<(&'static str, &'static str)> {
    let design = "# Design\n\n".to_string()
        + &(1..=30)
            .map(|i| format!("Line {i} of the design.\n\n"))
            .collect::<String>();
    vec![
        (NOTE, "# Idea\n\nThe first paragraph of the idea.\n"),
        (DESIGN, Box::leak(design.into_boxed_str())),
    ]
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn in_float(a: &App) -> bool {
    query::docs(a).writer().float().is_some()
        && query::docs(a).writer().mode() == Mode::Write
        && query::docs(a).writer().editor().text() == "# \n\n"
        && query::docs(a).writer().path().is_none()
}

/// The notes folder after the test: the files in it.
fn notes(root: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(root.join("docs/notes"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

// FLOAT-1, FLOAT-17: alt-n opens a new note in write mode in a float, from read mode, write mode,
// the chat, the file tree and the delta; the note has an empty title line, and the cursor is on the
// first line of the body.
#[tokio::test]
async fn alt_n_opens_a_float_from_every_pane() {
    let root = repo("float-every-pane", &files());
    type Setup = (&'static str, fn(&mut App));
    let setups: [Setup; 5] = [
        ("read", |_| {}),
        ("write", |a| key(a, KeyCode::Char('i'))),
        ("chat", |a| key(a, KeyCode::Char('c'))),
        ("tree", |a| alt(a, 'b')),
        ("delta", |a| key(a, KeyCode::Char('d'))),
    ];
    for (name, setup) in setups {
        let mut a = app(&root);
        a.open_file(root.join(NOTE));
        draw(&mut a, 160, 40);
        setup(&mut a);
        draw(&mut a, 160, 40);
        alt(&mut a, 'n');
        assert!(in_float(&a), "{name}: a float with an empty note");
        assert_eq!(
            (
                query::docs(&a).writer().editor().row,
                query::docs(&a).writer().editor().col
            ),
            (2, 0),
            "{name}: the cursor on the first line of the body"
        );
        a.stop_all();
    }
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-2, FLOAT-6: the float shows the notes folder, `new note`, the branch and `[ esc close ]`;
// the panes behind are dim, and the status bar has no key hints.
#[tokio::test]
async fn the_float_hides_the_panes_and_the_hints() {
    let root = repo("float-hides", &files());
    // The branch of the repository, as its `HEAD` names it.
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/master\n").unwrap();
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    key(&mut a, KeyCode::Char('c'));
    let before = draw(&mut a, 120, 40);
    let hint = a.keys.first(Pane::Chat, "send");
    assert!(
        before[38].contains(&hint) || before[39].contains(&hint),
        "the chat shows its hints first:\n{}",
        before.join("\n")
    );
    alt(&mut a, 'n');
    let screen = draw(&mut a, 120, 40);
    let top = screen
        .iter()
        .find(|l| l.contains("new note"))
        .unwrap_or_else(|| panic!("no top line:\n{}", screen.join("\n")));
    assert!(
        top.contains("docs/notes/new note")
            && top.contains("master")
            && top.contains("[ esc close ]"),
        "{top}"
    );
    assert!(
        !screen[39].contains(&hint),
        "no key hints:\n{}",
        screen.join("\n")
    );
    let (dim, fg, ink) = (
        float_colors(&mut a, 120, 40),
        info::theme(&a).fg,
        info::theme(&a).on_float().fg,
    );
    assert_ne!(dim.0, fg, "the screen behind is dim");
    assert_eq!(
        dim.1, ink,
        "the note in the float is not: it has the ink of the float"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// The color of a char of the screen behind (top left) and of the title in the float.
fn float_colors(a: &mut App, w: u16, h: u16) -> (Color, Color) {
    typ(a, "Tea");
    let mut term = ratatui::Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let behind = (0..w)
        .map(|x| &buf[(x, 0)])
        .find(|c| c.symbol() != " ")
        .map(|c| c.fg)
        .unwrap();
    let title = (0..h)
        .flat_map(|y| (0..w - 2).map(move |x| (x, y)))
        .find(|p| {
            buf[*p].symbol() == "T"
                && buf[(p.0 + 1, p.1)].symbol() == "e"
                && buf[(p.0 + 2, p.1)].symbol() == "a"
        })
        .unwrap();
    (behind, buf[title].fg)
}

// FLOAT-3, FLOAT-6, FLOAT-7, FLOAT-13: esc saves the note and gives back the file, the pane, the
// mode, the cursor and the selection; the date and time stand under the title; the new note does
// not open in the note pane.
#[tokio::test]
async fn esc_saves_the_float_and_restores_the_screen() {
    let root = repo("float-esc", &files());
    let mut a = app(&root);
    a.open_file(root.join(DESIGN));
    draw(&mut a, 120, 40);
    a.reader(read::Msg::Place { row: 10, col: 0 });
    a.reader(read::Msg::Select);
    a.reader(read::Msg::Place { row: 12, col: 0 });
    let scroll = query::docs(&a).writer().reader().scroll();
    alt(&mut a, 'n');
    typ(&mut a, "A line of text.");
    title(&mut a, "Tea");
    let screen = draw(&mut a, 120, 40).join("\n");
    let today = chrono::Local::now().format("%a %-d %b").to_string();
    assert!(
        screen.contains(&today),
        "the date under the title:\n{screen}"
    );
    key(&mut a, KeyCode::Esc);
    assert!(
        query::docs(&a).writer().float().is_none(),
        "esc closes the float"
    );
    let saved: Vec<String> = notes(&root)
        .into_iter()
        .filter(|n| n.ends_with("-tea.md"))
        .collect();
    assert_eq!(saved.len(), 1, "{:?}", notes(&root));
    let text = fs::read_to_string(root.join("docs/notes").join(&saved[0])).unwrap();
    assert!(
        text.starts_with("# Tea\n") && text.contains("A line of text."),
        "{text}"
    );
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(DESIGN).as_path()),
        "the same file"
    );
    assert_eq!(
        (
            query::docs(&a).writer().mode(),
            query::focus(&a),
            query::docs(&a).writer().reader().row(),
            query::docs(&a).writer().reader().anchor(),
            query::docs(&a).writer().reader().scroll()
        ),
        (Mode::Read, Focus::Note, 12, Some((10, 0)), scroll)
    );
    assert!(
        query::docs(&a)
            .titles()
            .iter()
            .any(|(_, title)| title == "Tea"),
        "the new note is in the notes list"
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-4: the open file in write mode is saved before the float opens, and is in write mode again
// after it.
#[tokio::test]
async fn the_float_saves_the_open_file_first() {
    let root = repo("float-save-first", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    draw(&mut a, 120, 40);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 40);
    typ(&mut a, "Unsaved ");
    alt(&mut a, 'n');
    assert!(
        fs::read_to_string(root.join(NOTE))
            .unwrap()
            .contains("Unsaved "),
        "saved before the float"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        (
            query::docs(&a).writer().mode(),
            query::docs(&a).writer().file()
        ),
        (Mode::Write, Some(root.join(NOTE).as_path())),
        "write mode again"
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-5, FLOAT-15, FILES-69: `n` in read mode and in the Notes view of the tree opens the float;
// enter in the Notes view opens a note in the note pane.
#[tokio::test]
async fn n_opens_the_float() {
    let root = repo("float-n", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    key(&mut a, KeyCode::Char('n'));
    assert!(in_float(&a), "n in read mode");
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Char('o'));
    assert_eq!(
        (query::docs(&a).tree_view().view, query::focus(&a)),
        (tree::View::Notes, Focus::Tree)
    );
    key(&mut a, KeyCode::Char('n'));
    assert!(in_float(&a), "n in the Notes view");
    key(&mut a, KeyCode::Esc);
    assert_eq!(query::focus(&a), Focus::Tree, "back in the Notes view");
    key(&mut a, KeyCode::Enter);
    assert!(
        query::docs(&a).writer().float().is_none()
            && query::docs(&a).writer().mode() == Mode::Read
            && query::docs(&a).library_view().current.is_some(),
        "a note that is there opens in the note pane"
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-6: after the first save, the top line shows the path of the note.
#[tokio::test]
async fn the_top_line_shows_the_path_after_the_first_save() {
    let root = repo("float-path", &files());
    let mut a = app(&root);
    alt(&mut a, 'n');
    typ(&mut a, "Green builds");
    a.save();
    let screen = draw(&mut a, 120, 40).join("\n");
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    assert!(
        screen.contains(&format!("docs/notes/{date}-green-builds.md")),
        "{screen}"
    );
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float stays open after a save"
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-1, SPEC-11: the float is about its own note: a save of the float leaves the open document
// of the screen behind, and the question of a chat is about the note of the float.
#[tokio::test]
async fn a_save_of_the_float_leaves_the_open_document_behind() {
    let root = repo("float-behind-doc", &files());
    let mut a = app(&root);
    a.open_file(root.join(DESIGN));
    alt(&mut a, 'n');
    assert_eq!(
        info::scope(&a, read_place::Pass::Front),
        NEW_KEY,
        "a new note before its first save"
    );
    typ(&mut a, "Green builds");
    a.save();
    let saved = query::docs(&a)
        .writer()
        .path()
        .cloned()
        .expect("the float has a file");
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(DESIGN).as_path()),
        "the document behind stays open"
    );
    assert_eq!(
        info::scope(&a, read_place::Pass::Front),
        saved.strip_prefix(&root).unwrap().to_string_lossy(),
        "the question is about the float note"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(DESIGN).as_path())
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-10, ACTIVE-1: the float takes the keys and a paste while the focus of the screen behind
// stays on the chat; the chat has it again when the float closes.
#[tokio::test]
async fn the_float_leaves_the_focus_of_the_screen_behind() {
    let root = repo("float-behind-focus", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    alt(&mut a, 'n');
    typ(&mut a, "Typed");
    a.on_paste("pasted".to_string());
    assert_eq!(
        query::focus(&a),
        Focus::Claude,
        "the focus of the screen behind stays"
    );
    assert!(
        query::docs(&a)
            .writer()
            .editor()
            .text()
            .contains("Typedpasted"),
        "{:?}",
        query::docs(&a).writer().editor().text()
    );
    assert_eq!(
        input::key_pane(&a),
        Pane::Write,
        "the keys of write mode in the float"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        (query::docs(&a).writer().float().is_none(), query::focus(&a)),
        (true, Focus::Claude)
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-24: a long path loses its first chars, so that it fits before the branch and the button.
#[tokio::test]
async fn a_long_path_loses_its_head_to_fit_the_buttons() {
    let root = repo("float-long-path", &files());
    let mut a = app(&root);
    on_branch(&mut a, "main");
    alt(&mut a, 'n');
    typ(
        &mut a,
        "Empty new note with a very long title that does not fit into the top line at all",
    );
    a.save();
    let screen = draw(&mut a, 80, 30);
    let top = screen
        .iter()
        .find(|l| l.contains("[ esc close ]"))
        .unwrap_or_else(|| panic!("{}", screen.join("\n")));
    let name = query::docs(&a)
        .writer()
        .path()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let tail: String = name
        .chars()
        .rev()
        .take(12)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    assert!(
        top.contains('…') && top.contains(&format!("{tail}  main  [ esc close ]  │")),
        "{top}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The columns of the float: the first and the last column of its border on the row of its top line.
fn float_box(screen: &[String]) -> (usize, usize) {
    let row = screen.iter().find(|l| l.contains("[ esc close ]")).unwrap();
    let chars: Vec<char> = row.chars().collect();
    let left = chars.iter().position(|c| *c == '│').unwrap();
    let right = chars.iter().rposition(|c| *c == '│').unwrap();
    (left, right)
}

// FLOAT-8, FLOAT-9: the float is the text column wide with a margin of 4 on each side, over the
// note pane.
#[tokio::test]
async fn the_float_fits_the_text_column() {
    let root = repo("float-width", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    alt(&mut a, 'n');
    let screen = draw(&mut a, 160, 40);
    let (l, r) = float_box(&screen);
    assert_eq!(
        r - l - 1,
        info::column_width(&a) as usize + 8,
        "the column and two margins"
    );
    let centre = (l + r) / 2;
    assert!(
        centre.abs_diff(80) <= 1,
        "over the note pane, alone on the screen: {l}..{r}"
    );
    let top = screen
        .iter()
        .position(|row| row.contains("[ esc close ]"))
        .unwrap();
    assert_eq!(top, 2, "one row above the box, then its border");
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-9: where the note pane is narrower than the float, the float stands at the center of the
// screen.
#[tokio::test]
async fn a_narrow_note_pane_centers_the_float() {
    let root = repo("float-narrow", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    key(&mut a, KeyCode::Char('c'));
    alt(&mut a, 'b');
    draw(&mut a, 100, 40);
    alt(&mut a, 'n');
    let screen = draw(&mut a, 100, 40);
    let (l, r) = float_box(&screen);
    assert!(((l + r) / 2).abs_diff(50) <= 1, "at the center: {l}..{r}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-10, FLOAT-11: in the float, the keys of write mode work, and the keys that open a pane,
// move the focus, or open another float do nothing.
#[tokio::test]
async fn pane_keys_do_nothing_in_the_float() {
    let root = repo("float-keys", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    alt(&mut a, 'n');
    typ(&mut a, "Tea");
    ctrl(&mut a, 'g');
    alt(&mut a, 'b');
    ctrl(&mut a, 'd');
    a.on_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE));
    alt(&mut a, ']');
    alt(&mut a, 'n');
    assert!(
        query::docs(&a).writer().float().is_some()
            && query::docs(&a).writer().mode() == Mode::Write,
        "still in the float"
    );
    assert_eq!(
        (
            query::agent(&a).view().shown(),
            query::state(&a).tree,
            query::docs(&a).work_view().open,
            query::agent(&a).pane_slot()
        ),
        (false, false, false, None),
        "no pane opened"
    );
    assert_eq!(
        query::docs(&a).writer().editor().text(),
        "# \n\nTea",
        "the same note"
    );
    key(&mut a, KeyCode::Tab);
    assert_eq!(query::focus(&a), Focus::Note, "tab does not move the focus");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-12: a float without text makes no file.
#[tokio::test]
async fn an_empty_float_makes_no_file() {
    let root = repo("float-empty", &files());
    let mut a = app(&root);
    let before = notes(&root);
    alt(&mut a, 'n');
    key(&mut a, KeyCode::Esc);
    assert!(query::docs(&a).writer().float().is_none());
    assert_eq!(notes(&root), before);
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-16: the float has its own background, the float color of the theme; the screen behind
// keeps the background of the note.
#[tokio::test]
async fn the_float_has_the_float_color_of_the_theme() {
    let root = repo("float-panel-bg", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    alt(&mut a, 'n');
    typ(&mut a, "Tea");
    let mut term = ratatui::Terminal::new(TestBackend::new(120, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let t = *info::theme(&a);
    let r = query::docs(&a).writer().float().unwrap().rect;
    let border = (r.left()..r.right())
        .flat_map(|x| [(x, r.top()), (x, r.bottom() - 1)])
        .chain((r.top()..r.bottom()).flat_map(|y| [(r.left(), y), (r.right() - 1, y)]));
    let empty = (r.left()..r.right()).map(|x| (x, r.bottom() - 2));
    assert!(
        border.chain(empty).all(|p| buf[p].bg == t.float),
        "the border and the empty rows of the float have the float color"
    );
    let tea = (r.top()..r.bottom())
        .flat_map(|y| (r.left()..r.right() - 2).map(move |x| (x, y)))
        .find(|&(x, y)| {
            buf[(x, y)].symbol() == "T"
                && buf[(x + 1, y)].symbol() == "e"
                && buf[(x + 2, y)].symbol() == "a"
        })
        .unwrap();
    assert_eq!(
        buf[tea].fg,
        t.on_float().fg,
        "the text of the float has the ink of the float"
    );
    assert_eq!(
        buf[(0, 0)].bg,
        t.bg,
        "the screen behind keeps the note color"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-2, FLOAT-16: the rows of the note in the float, not only the cursor row, have the ink of the
// float, and inline code stands on the code panel of the float.
#[tokio::test]
async fn the_rows_of_the_float_have_its_ink() {
    let root = repo("float-ink", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    alt(&mut a, 'n');
    typ(&mut a, "Tea");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "Leaf `cup`");
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "pot");
    let mut term = ratatui::Terminal::new(TestBackend::new(120, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let ink = info::theme(&a).on_float();
    let r = query::docs(&a).writer().float().unwrap().rect;
    let cells = |y: u16| (r.left()..r.right()).map(move |x| (x, y));
    let leaf = (r.top() + 2..r.bottom())
        .flat_map(cells)
        .find(|&p| buf[p].symbol() == "L")
        .unwrap();
    assert_eq!(
        buf[leaf].fg, ink.fg,
        "a row off the cursor has the ink of the float"
    );
    let cup = cells(leaf.1)
        .skip_while(|&p| p != leaf)
        .find(|&p| buf[p].symbol() == "c")
        .unwrap();
    assert_eq!(
        buf[cup].bg, ink.panel,
        "inline code stands on the code panel of the float"
    );
    assert_ne!(
        buf[cup].bg, buf[leaf].bg,
        "inline code stands out of the text"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-22: until the note has a title, `new note` stands in its place, in dim colors.
#[tokio::test]
async fn the_float_shows_new_note_until_the_title() {
    let root = repo("float-new-note", &files());
    let mut a = app(&root);
    let in_place = |screen: &[String]| {
        screen
            .iter()
            .any(|l| l.contains('│') && l.replace('│', "").trim() == "new note")
    };
    alt(&mut a, 'n');
    typ(&mut a, "Leaf");
    assert!(
        in_place(&draw(&mut a, 120, 40)),
        "`new note` in place of the title"
    );
    title(&mut a, "Tea");
    key(&mut a, KeyCode::Down);
    let screen = draw(&mut a, 120, 40);
    assert!(
        !in_place(&screen),
        "the title in its place:\n{}",
        screen.join("\n")
    );
    let _ = fs::remove_dir_all(&root);
}

/// Type a title into the title line of the float, from the body.
fn title(a: &mut App, text: &str) {
    while query::docs(a).writer().editor().row > 0 {
        key(a, KeyCode::Up);
    }
    key(a, KeyCode::End);
    typ(a, text);
}

/// Type lines of text in write mode, one after the other.
fn lines(a: &mut App, lines: &[&str]) {
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            key(a, KeyCode::Enter);
        }
        typ(a, l);
    }
}

/// The text of the note in the notes folder whose name has `part`.
fn note_with(root: &Path, part: &str) -> Option<String> {
    notes(root)
        .into_iter()
        .find(|n| n.contains(part))
        .and_then(|n| fs::read_to_string(root.join("docs/notes").join(n)).ok())
}

// FLOAT-18, FLOAT-20, FLOAT-23: after three lines of text, the name model writes the title into the
// title line; the cursor stays on its char; the file gets the name of the title.
#[tokio::test]
async fn the_name_model_titles_the_note_after_three_lines() {
    let root = repo("float-title-live", &files());
    let mut a = app(&root);
    alt(&mut a, 'n');
    lines(&mut a, &["Green tea.", "Black tea.", "White"]);
    a.save();
    until(&mut a, "the title in the first line", |a| {
        query::docs(a).writer().editor().lines[0].len() > 2
    })
    .await;
    assert_eq!(
        query::docs(&a).writer().editor().lines[..2],
        ["# Mock title of 3 lines".to_string(), String::new()],
        "the title and an empty line"
    );
    assert_eq!(
        (
            query::docs(&a).writer().editor().row,
            query::docs(&a).writer().editor().col
        ),
        (4, 5),
        "the cursor on the same char"
    );
    typ(&mut a, " tea.");
    a.save();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let named = root.join(format!("docs/notes/{date}-mock-title-of-3-lines.md"));
    assert_eq!(
        query::docs(&a).writer().path(),
        Some(&named),
        "the file has the name of the title: {:?}",
        notes(&root)
    );
    assert!(fs::read_to_string(&named).unwrap().contains("White tea."));
    assert_eq!(
        notes(&root).len(),
        2,
        "no file of the old name: {:?}",
        notes(&root)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-19, FLOAT-21: closing the float titles a note without a title, titles again a note with the
// title of the agent and new text, and keeps the title of the user.
#[tokio::test]
async fn closing_the_float_titles_or_updates_the_note() {
    let root = repo("float-title-close", &files());
    let mut a = app(&root);
    alt(&mut a, 'n');
    lines(&mut a, &["One.", "Two.", "Three."]);
    title(&mut a, "Mine");
    key(&mut a, KeyCode::Esc);
    alt(&mut a, 'n');
    typ(&mut a, "Only one line.");
    key(&mut a, KeyCode::Esc);
    until(&mut a, "the note with the title of 1 line", |_| {
        note_with(&root, "mock-title-of-1-lines").is_some()
    })
    .await;
    assert!(
        note_with(&root, "mock-title-of-1-lines")
            .unwrap()
            .starts_with("# Mock title of 1 lines\n\nOnly one line.")
    );
    alt(&mut a, 'n');
    lines(&mut a, &["Cups.", "Pots.", "Leaves."]);
    a.save();
    until(&mut a, "the title in the first line", |a| {
        query::docs(a).writer().editor().lines[0].len() > 2
    })
    .await;
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "Water.");
    key(&mut a, KeyCode::Esc);
    until(&mut a, "the note with the title of 4 lines", |_| {
        note_with(&root, "mock-title-of-4-lines").is_some()
    })
    .await;
    assert!(
        note_with(&root, "mock-title-of-4-lines")
            .unwrap()
            .starts_with("# Mock title of 4 lines\n")
    );
    assert!(
        note_with(&root, "mine").is_some_and(|t| t.starts_with("# Mine\n")),
        "the title of the user stays: {:?}",
        notes(&root)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-19: the close of a float whose note has no title starts the agent that writes it, also
// when the agent went down before.
#[tokio::test]
async fn closing_the_float_starts_the_agent_for_its_title() {
    let root = repo("float-title-starts", &files());
    let mut a = app(&root);
    alt(&mut a, 'n');
    typ(&mut a, "Only one line.");
    a.agent_msg(agent::Msg::agent_down("gone".into()));
    key(&mut a, KeyCode::Esc);
    assert!(
        query::agent(&a).agent_running(),
        "the agent starts for the title"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// A mock `claude` in `root` that answers `title` to each question.
fn title_api(root: &Path, title: &str) -> MockClaude {
    mock_claude(&root.join(".claude-mock"), &format!("TITLE: {title}"))
}

// FLOAT-18, FLOAT-23, NAMES-15: with the light model, the title comes from one question to
// `claude -p`; the agent does not start for it.
#[cfg(unix)]
#[tokio::test]
async fn the_api_titles_the_note_after_three_lines() {
    let root = repo("float-title-api", &files());
    let mut a = app(&root);
    let cli = title_api(&root, "Kinds of tea");
    a.agent_msg(agent::Msg::from(LinkNews::ApiChecked(Some(
        cli.api("haiku"),
    ))));
    alt(&mut a, 'n');
    lines(&mut a, &["Green tea.", "Black tea.", "White"]);
    a.save();
    until(&mut a, "the title in the first line", |a| {
        query::docs(a).writer().editor().lines[0].len() > 2
    })
    .await;
    assert_eq!(query::docs(&a).writer().editor().lines[0], "# Kinds of tea");
    let asked = cli.asked();
    assert_eq!(asked.len(), 1, "{asked:#?}");
    let prompt = asked[0].prompt();
    assert!(
        prompt.contains("TITLE: <the title>") && prompt.contains("Black tea."),
        "{prompt}"
    );
    assert!(
        !query::agent(&a).agent_running(),
        "the agent does not start for a title"
    );
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-19, NAMES-15: with the light model, closing the float titles the note in its file through
// `claude -p`, without the agent.
#[cfg(unix)]
#[tokio::test]
async fn closing_the_float_titles_the_note_through_the_api() {
    let root = repo("float-title-close-api", &files());
    let mut a = app(&root);
    let cli = title_api(&root, "Single sentence");
    a.agent_msg(agent::Msg::from(LinkNews::ApiChecked(Some(
        cli.api("haiku"),
    ))));
    alt(&mut a, 'n');
    typ(&mut a, "Only one line.");
    key(&mut a, KeyCode::Esc);
    until(&mut a, "the note with the title of one sentence", |_| {
        note_with(&root, "single-sentence").is_some()
    })
    .await;
    assert!(
        note_with(&root, "single-sentence")
            .unwrap()
            .starts_with("# Single sentence\n\nOnly one line.")
    );
    assert_eq!(cli.asked().len(), 1);
    assert!(
        !query::agent(&a).agent_running(),
        "the agent does not start for a title"
    );
    let _ = fs::remove_dir_all(&root);
}

// REKEY-1, MOUSE-1: the help over the float: the first click on one of its keys makes the key a
// button.
#[tokio::test]
async fn a_click_on_a_key_of_the_help_in_the_float_makes_a_button() {
    use zendo::core::app::Target;
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
    let root = repo("float-help-key", &files());
    let mut a = app(&root);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 40,
    });
    a.open_file(root.join(NOTE));
    alt(&mut a, 'n');
    key(&mut a, KeyCode::F(1));
    assert!(
        query::docs(&a).writer().float().is_some()
            && query::overlays(&a).has(overlays::Overlay::Help),
        "the help over the float: {:?}",
        query::docs(&a).writer().mode()
    );
    draw(&mut a, 120, 40);
    let key_at = a
        .screen()
        .key_targets()
        .into_iter()
        .rev()
        .map(|(area, _)| area)
        .find(|area| area.y > 2 && area.y < 37)
        .expect("a key of the help");
    assert!(
        a.place_of(&Target::Float)
            .is_some_and(|float| float.contains(key_at.as_position())),
        "the key is in the float"
    );
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: key_at.x,
            row: key_at.y,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert!(
        query::rekey(&a).button().is_some(),
        "the first click on a key of the help makes a button"
    );
    let _ = fs::remove_dir_all(&root);
}

// REKEY-1, MOUSE-1, VIEW-12: the key float that a key of the help in the float opens shows over
// the float, and its buttons take the mouse.
#[tokio::test]
async fn the_key_float_shows_over_the_float() {
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
    let root = repo("float-key-float", &files());
    let mut a = app(&root);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 40,
    });
    a.open_file(root.join(NOTE));
    alt(&mut a, 'n');
    key(&mut a, KeyCode::F(1));
    draw(&mut a, 120, 40);
    let key_at = a
        .screen()
        .key_targets()
        .into_iter()
        .rev()
        .map(|(area, _)| area)
        .find(|area| area.y > 2 && area.y < 37)
        .expect("a key of the help");
    for _ in 0..2 {
        for kind in [
            MouseEventKind::Down(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),
        ] {
            a.on_mouse(MouseEvent {
                kind,
                column: key_at.x,
                row: key_at.y,
                modifiers: KeyModifiers::NONE,
            });
        }
        draw(&mut a, 120, 40);
    }
    assert!(
        query::rekey(&a).float().is_some(),
        "two clicks on the key open the key float"
    );
    let screen = draw(&mut a, 120, 40).join("\n");
    let buttons = a.screen().key_float_buttons();
    let _ = fs::remove_dir_all(&root);
    assert!(
        screen.contains("change a key"),
        "the key float shows:\n{screen}"
    );
    assert!(!buttons.is_empty(), "its buttons take the mouse");
}

/// A float over the note pane, right of a wide tree, on a wide screen: a dialog in the middle of
/// the screen lies partly outside the float.
fn float_right_of_a_wide_tree(name: &str) -> (PathBuf, App) {
    let root = repo(name, &files());
    // The tree of an earlier run is 50 columns wide.
    saved(&root, |state| {
        state.widths.insert("tree".into(), 50);
    });
    let mut a = app(&root);
    a.send(core_app::Msg::Resize {
        width: 200,
        height: 40,
    });
    a.open_file(root.join(NOTE));
    a.toggle_tree();
    a.send(core_app::Msg::Tick);
    alt(&mut a, 'n');
    (root, a)
}

/// Click the element `want` of the last frame; its place.
fn click_on(a: &mut App, want: &core_app::Target) -> Rect {
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
    draw(a, 200, 40);
    let at = a
        .place_of(want)
        .unwrap_or_else(|| panic!("{want:?} is on the screen"));
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: at.x,
            row: at.y,
            modifiers: KeyModifiers::NONE,
        });
    }
    at
}

// LOFI-12, UNDO-12, MOUSE-1: a question over the float takes a click on each of its answers,
// also on one outside the float, and the float stays.
#[tokio::test]
async fn a_question_over_the_float_takes_an_answer_outside_it() {
    use zendo::core::app::Target;
    let (root, mut a) = float_right_of_a_wide_tree("float-music-wide");
    // The first start with no music setting: the question opens once the output plays (LOFI-12).
    a.music_msg(music::Msg::Start(music::Output::Test));
    assert!(
        query::overlays(&a).has(overlays::Overlay::MusicQuestion),
        "the question of the first start"
    );
    let at = click_on(&mut a, &Target::MusicAnswer(true));
    assert!(
        !query::overlays(&a).has(overlays::Overlay::MusicQuestion)
            && query::docs(&a).writer().float().is_some(),
        "the music answer at {at:?}: asking {}, float {}",
        query::overlays(&a).has(overlays::Overlay::MusicQuestion),
        query::docs(&a).writer().float().is_some()
    );
    let _ = fs::remove_dir_all(&root);
    let (root, mut a) = float_right_of_a_wide_tree("float-external-wide");
    // Another program changes the saved note of the float, and its undo asks first (UNDO-12).
    typ(&mut a, "mine");
    a.save();
    let path = query::docs(&a)
        .writer()
        .path()
        .cloned()
        .expect("the float has a file");
    let disk = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("theirs\n\n{disk}")).unwrap();
    a.reload();
    ctrl(&mut a, 'z');
    assert!(
        query::docs(&a).writer().asks_external(),
        "the undo asks first"
    );
    let at = click_on(&mut a, &Target::ExternalAnswer(true));
    assert!(
        !query::docs(&a).writer().asks_external() && query::docs(&a).writer().float().is_some(),
        "the external answer at {at:?}: asking {}, float {}",
        query::docs(&a).writer().asks_external(),
        query::docs(&a).writer().float().is_some()
    );
    let _ = fs::remove_dir_all(&root);
}

// OVERLAY-5, FLOAT-10: the float on top takes a paste, also when it opened over the find panel or
// over the field of a file action: the order comes from the stack.
#[tokio::test]
async fn a_paste_goes_into_the_float_on_top() {
    let root = repo("float-paste-on-top", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    draw(&mut a, 140, 40);
    a.open_find();
    alt(&mut a, 'n');
    a.on_paste("PASTED".to_string());
    assert!(
        query::docs(&a).writer().editor().text().contains("PASTED")
            && query::docs(&a).find_view().query.text().is_empty(),
        "over the find panel"
    );
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Esc);
    file_act(&mut a, NOTE, 'r');
    alt(&mut a, 'n');
    a.on_paste("AGAIN".to_string());
    assert!(
        query::docs(&a).writer().editor().text().contains("AGAIN"),
        "over a file question: {:?}",
        query::docs(&a).writer().editor().text()
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-26, FLOAT-3, FLOAT-10, seam 1 (step 3): the chat opens beside write mode, which stays,
// and takes the keys; over the float it opens behind it, and the float keeps the keys.
#[tokio::test]
async fn the_chat_opens_beside_write_mode_and_behind_the_float() {
    let root = repo("float-chat-opens", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    draw(&mut a, 140, 40);
    key(&mut a, KeyCode::Char('i'));
    a.open_panel();
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "write mode stays"
    );
    assert_eq!(query::focus(&a), Focus::Claude, "the chat takes the keys");
    a.focus_on(Focus::Note);
    alt(&mut a, 'n');
    a.open_panel();
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float stays"
    );
    assert_eq!(
        query::focus(&a),
        Focus::Note,
        "the focus behind the float stays"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-3, FLOAT-10: `say` in the float moves no focus of the screen behind: after `esc` the
// screen is as it was.
#[tokio::test]
async fn say_in_the_float_leaves_the_focus_behind() {
    let root = repo("float-say-focus", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    draw(&mut a, 140, 40);
    alt(&mut a, 'n');
    typ(&mut a, "Hello world");
    a.save();
    a.on_key(KeyEvent::new(
        KeyCode::Char('S'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    ));
    assert!(
        common::input::text(&a).contains("write here"),
        "say ran: {:?}",
        common::input::text(&a)
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(query::focus(&a), Focus::Note);
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// WRITE-12, UNDO-13: a change from outside of the document that the note pane writes reaches the
// note pane also while a float is open: the next save of the note pane keeps it.
#[tokio::test]
async fn a_change_from_outside_reaches_the_note_pane_behind_the_float() {
    let root = repo("float-outside-behind", &files());
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    key(&mut a, KeyCode::Char('i'));

    alt(&mut a, 'n');
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    a.reload();
    a.settle();
    key(&mut a, KeyCode::Esc);
    assert!(query::docs(&a).writer().float().is_none());
    a.save();
    a.settle();
    let saved = fs::read_to_string(root.join(NOTE)).unwrap();
    assert!(
        saved.starts_with("theirs"),
        "the change from outside is lost: {saved:?}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FLOAT-3: a place to open that came while the float was open applies when the float closes; also
// when the notes are off (PROFILE-16; the review of the merge of main, R-2).
#[tokio::test]
async fn a_place_that_came_under_the_float_applies_at_its_close() {
    for off in [None, Some("notes: broken: notes are off".to_string())] {
        place_applies_at_close(off).await;
    }
}

async fn place_applies_at_close(off: Option<String>) {
    let root = repo(&format!("float-place-at-close-{}", off.is_some()), &files());
    let mut a = App::new(core_app::Config {
        notes_off: off,
        ..config(&root)
    })
    .unwrap();
    a.open_file(root.join(DESIGN));
    draw(&mut a, 140, 40);
    for _ in 0..3 {
        key(&mut a, KeyCode::PageDown);
    }
    draw(&mut a, 140, 40);
    assert!(
        query::docs(&a).writer().reader().scroll() > 0,
        "the note pane scrolled first"
    );
    alt(&mut a, 'n');
    open_step(&mut a, NOTE, Some(1));
    key(&mut a, KeyCode::Esc);
    draw(&mut a, 140, 40);
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(NOTE).as_path())
    );
    let line_1 = common::shown(&a, read_place::Pass::Front).rows[0];
    assert_eq!(
        (
            query::docs(&a).writer().reader().scroll(),
            query::docs(&a).writer().reader().cursor().0
        ),
        (0, line_1),
        "the place of the step applied: the row of its line 1"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// PROFILE-16: `a broken notes table turns the notes off`: with the notes off, the float shows the
// error in place of the note; the keys write nothing, and `esc` saves no note.
#[tokio::test]
async fn the_float_shows_the_error_of_the_notes() {
    let root = repo("float-notes-off", &files());
    let mut a = App::new(core_app::Config {
        notes_off: Some(
            "/h/.zendo/profiles/work.toml line 3: notes: missing field `machine`: notes are off"
                .into(),
        ),
        ..config(&root)
    })
    .unwrap();
    draw(&mut a, 160, 40);
    alt(&mut a, 'n');
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float opens"
    );
    let screen = draw(&mut a, 160, 40).join("\n");
    assert!(
        screen.contains("missing field `machine`") && screen.contains("are off"),
        "{screen}"
    );
    key(&mut a, KeyCode::Char('x'));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    assert!(
        query::docs(&a).writer().float().is_none(),
        "esc closes the float"
    );
    assert_eq!(notes(&root), ["2026-11-12-idea.md"], "no note");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// PROFILE-16: with the notes off, a paste goes into no float, and a save (the autosave, `[ → spec ]`)
// writes no note (the review of the merge of main, R-1). A text that comes into the float all the
// same writes no note either: the unit test `the_float_with_the_notes_off_writes_no_text` of the
// core puts it there, as a test of the user cannot.
#[tokio::test]
async fn the_float_with_the_notes_off_saves_no_paste() {
    let root = repo("float-notes-off-paste", &files());
    let mut a = App::new(core_app::Config {
        notes_off: Some("notes: missing field `machine`: notes are off".into()),
        ..config(&root)
    })
    .unwrap();
    draw(&mut a, 160, 40);
    alt(&mut a, 'n');
    a.on_paste("Pasted text.".into());
    assert!(
        !query::docs(&a).writer().editor().text().contains("Pasted"),
        "the paste goes nowhere"
    );
    a.save();
    assert_eq!(notes(&root), ["2026-11-12-idea.md"], "no note");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// The app of `root` with the strict setting `off` broken: `env` and `agent` also make it offline
/// (PROFILE-14).
fn app_with_off(root: &Path, off: &str) -> App {
    let off_map = [(
        off.to_string(),
        format!("/h/.zendo/profiles/work.toml line 2: {off}: broken: the setting is off"),
    )]
    .into();
    let agent_env = AgentEnv {
        off: off_map,
        ..Default::default()
    };
    let offline = off == "env" || off == "agent";
    App::new(core_app::Config {
        agent_env,
        offline,
        ..config(root)
    })
    .unwrap()
}

/// A few ticks of `a`, for a test that waits for nothing to happen: the core asks for a title in
/// a step, so the test counts the steps; the commands of each step are done at once.
fn idle(a: &mut App) {
    for _ in 0..20 {
        a.tick();
    }
}

// PROFILE-14: with an error in `env`, `agent` or `name_models`, nothing names a note: no question
// goes to the light model, which would run without the variables of the profile, and no agent
// starts for a title (the review of the code, D2, D3).
#[cfg(unix)]
#[tokio::test]
async fn a_broken_strict_setting_names_no_note() {
    for off in ["env", "agent", "name_models"] {
        let root = repo(&format!("float-title-off-{off}"), &files());
        let mut a = app_with_off(&root, off);
        let cli = title_api(&root, "Leaked");
        a.agent_msg(agent::Msg::from(LinkNews::ApiChecked(Some(
            cli.api("haiku"),
        ))));
        alt(&mut a, 'n');
        lines(&mut a, &["Green tea.", "Black tea.", "White"]);
        a.save();
        key(&mut a, KeyCode::Esc);
        idle(&mut a);
        // A question would wait for its answer, which the test does not take.
        assert!(
            !query::agent(&a).asks_light_model(),
            "{off}: no question to the light model"
        );
        assert!(cli.asked().is_empty(), "{off}: {:#?}", cli.asked());
        assert!(
            !query::agent(&a).agent_running(),
            "{off}: no agent starts for a title"
        );
        assert!(note_with(&root, "leaked").is_none(), "{off}");
        let _ = fs::remove_dir_all(&root);
    }
}

// PROFILE-14: with an error in `env`, `ctrl-o` starts no Claude Code session, and says why in red.
#[tokio::test]
async fn a_broken_env_starts_no_session_of_claude_code() {
    let root = repo("cli-env-off", &files());
    let mut a = app_with_off(&root, "env");
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'o');
    assert!(!query::agent(&a).slot_runs(0), "no Claude Code session");
    assert!(
        query::red(&a).iter().any(|m| m.contains("env: broken")),
        "{:?}",
        query::red(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6, FLOAT-1: a second float shows its own text: the rows that the view keeps for the first
// float, at the same version of a new note, do not come back.
#[tokio::test]
async fn a_second_float_shows_its_own_text() {
    let root = repo("float-second", &files());
    let mut a = app(&root);
    a.open_file(root.join(DESIGN));
    draw(&mut a, 120, 40);
    alt(&mut a, 'n');
    typ(&mut a, "first float");
    assert!(draw(&mut a, 120, 40).join("\n").contains("first float"));
    let version = query::docs(&a).writer().editor().version();
    key(&mut a, KeyCode::Esc);
    alt(&mut a, 'n');
    typ(&mut a, "second text");
    let screen = draw(&mut a, 120, 40).join("\n");
    assert_eq!(
        query::docs(&a).writer().editor().version(),
        version,
        "the same version as the first float"
    );
    assert!(
        screen.contains("second text") && !screen.contains("first float"),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-1, FLOAT-2, FLOAT-8 (S13B-6, S13C-2): a draw with a float open changes nothing in the
// model. The view takes the model by a shared reference and reads the editor of each pass: the
// screen behind the float draws the note pane with no selection of the mouse (each cell outside
// the float is the one of the frame before the selection), the float draws its own text, and the
// float, both editors and the selection are after the draw what they were before it.
#[tokio::test]
async fn a_draw_with_a_float_open_leaves_the_model_equal() {
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
    let root = repo("float-draw-equal", &files());
    let mut a = app(&root);
    a.open_file(root.join(DESIGN));
    draw(&mut a, 160, 40);
    alt(&mut a, 'n');
    "a float note with text"
        .chars()
        .for_each(|c| key(&mut a, KeyCode::Char(c)));
    let screen = draw(&mut a, 160, 40);
    let row = screen
        .iter()
        .position(|r| r.contains("a float note"))
        .expect("the text of the float");
    let x = screen[row].find("a float").unwrap() as u16;
    let mouse = |kind, column| MouseEvent {
        kind,
        column,
        row: row as u16,
        modifiers: KeyModifiers::NONE,
    };
    // The frame before the selection, at the time of the frame after it.
    let at = query::now(&a);
    let frame = |app: &core_app::App| frame_at(app, at);
    let plain = frame(&a);
    a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), x));
    a.on_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), x + 6));
    draw(&mut a, 160, 40);
    let model: &core_app::App = &a;
    assert!(
        query::pointer(model).view(Default::default()).sel.is_some()
            && query::docs(model).writer().float().is_some(),
        "a selection in the float"
    );
    let before = model_stamp(model);
    let buf = frame_at(model, query::now(model));
    assert_eq!(model_stamp(model), before);
    let rows: Vec<String> = (0..40)
        .map(|y| (0..160).map(|x| buf[(x, y)].symbol().to_string()).collect())
        .collect();
    assert!(
        rows.iter().any(|r| r.contains("a float note with text")),
        "the float draws its text: {rows:#?}"
    );
    assert!(
        rows[0].contains(DESIGN),
        "the screen behind draws the note pane, which the float covers, and names its file: {rows:#?}"
    );
    // The selection of the mouse is in the float: it shows there, and no cell of the screen
    // behind, the status row with its hints too, differs from the frame before the selection.
    let (float, selected) = (
        query::docs(model).writer().float().unwrap().rect,
        frame(model),
    );
    let differs = |inside: bool| {
        selected
            .area
            .positions()
            .filter(|at| float.contains(*at) == inside)
            .filter(|at| selected[*at] != plain[*at])
            .count()
    };
    assert!(differs(true) > 0, "the float shows its selection");
    assert_eq!(
        differs(false),
        0,
        "the screen behind the float shows no selection of the mouse"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// A frame of 160 x 40 cells of the model `app` at `at`.
fn frame_at(app: &core_app::App, at: At) -> Buffer {
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 40)).unwrap();
    term.draw(|f| drop(fit::draw(app, f, at, Decor::none())))
        .unwrap();
    term.backend().buffer().clone()
}

/// What a draw must not change in the model: the float, the editors of the front and of the
/// screen behind, the selection of the mouse and the focus.
fn model_stamp(app: &core_app::App) -> String {
    let (w, pane) = (
        query::docs(app).writer(),
        query::docs(app).writer().seen(read_place::Pass::Screen),
    );
    let float = w.float().map(|f| (f.rect, f.opened, f.error.clone()));
    let front = (
        w.mode(),
        w.path().cloned(),
        w.editor().text(),
        (w.editor().row, w.editor().col),
        w.reader().scroll(),
        w.reader().cursor(),
        w.reader().anchor(),
    );
    let behind = (
        pane.mode(),
        pane.path().cloned(),
        pane.editor().text(),
        (pane.editor().row, pane.editor().col),
        pane.reader().scroll(),
        pane.reader().cursor(),
        pane.reader().anchor(),
    );
    format!(
        "{:?}",
        (
            float,
            w.float_number(),
            front,
            behind,
            query::pointer(app).view(Default::default()).sel,
            query::pointer(app).view(Default::default()).rows,
            query::focus(app)
        )
    )
}

// FLOAT-8, LAYOUT-3 (S13C-2): with a float open, the fit corrects the screen behind it with the
// note pane as its editor. After a new size of the terminal, the note pane behind the float has
// the scroll and the cursor that the same size gives it with no float.
#[tokio::test]
async fn the_fit_corrects_the_note_pane_behind_a_float() {
    use zendo::core::shared::read_place::Pass;
    let root = repo("float-fit-behind", &files());
    let scrolled = || {
        let mut a = app(&root);
        a.open_file(root.join(DESIGN));
        draw(&mut a, 160, 40);
        (0..25).for_each(|_| key(&mut a, KeyCode::Down));
        draw(&mut a, 160, 40);
        a
    };
    let (mut plain, mut a) = (scrolled(), scrolled());
    alt(&mut a, 'n');
    typ(&mut a, "a float");
    draw(&mut a, 160, 40);
    let pane = |app: &App| {
        let view = query::docs(app).writer().seen(Pass::Screen).reader();
        (view.scroll(), view.cursor())
    };
    assert_eq!(
        pane(&a),
        pane(&plain),
        "the float changes no place of the note pane"
    );
    let before = pane(&a);
    draw(&mut plain, 100, 12);
    draw(&mut a, 100, 12);
    assert!(
        query::docs(&a).writer().float().is_some()
            && query::docs(&a).writer().reader().scroll() != pane(&a).0,
        "the float has a scroll of its own"
    );
    assert_ne!(pane(&plain), before, "the new size moves the note pane");
    assert_eq!(
        pane(&a),
        pane(&plain),
        "the note pane behind the float follows the new size"
    );
    a.stop_all();
    plain.stop_all();
    let _ = fs::remove_dir_all(&root);
}
