//! The new note in a float (docs/zendo/float.md): alt-n from every pane, only the float on the
//! screen, esc saves and gives the screen back.

mod common;
use common::claude::{MockClaude, mock_claude};
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use zendo::app::{App, Focus, Mode};

const NOTE: &str = "docs/notes/2026-11-12-idea.md";
const DESIGN: &str = "docs/design.md";

fn files() -> Vec<(&'static str, &'static str)> {
    let design = "# Design\n\n".to_string() + &(1..=30).map(|i| format!("Line {i} of the design.\n\n")).collect::<String>();
    vec![(NOTE, "# Idea\n\nThe first paragraph of the idea.\n"), (DESIGN, Box::leak(design.into_boxed_str()))]
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn in_float(a: &App) -> bool {
    a.writer.float().is_some() && a.mode == Mode::Write && a.writer.editor().text() == "# \n\n" && a.writer.path().is_none()
}

/// The notes folder after the test: the files in it.
fn notes(root: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root.join("docs/notes")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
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
        assert_eq!((a.writer.editor().row, a.writer.editor().col), (2, 0), "{name}: the cursor on the first line of the body");
        a.cli.stop_all();
    }
    let _ = std::fs::remove_dir_all(&root);
}

// FLOAT-2, FLOAT-6: the float shows the notes folder, `new note`, the branch and `[ esc close ]`;
// the panes behind are dim, and the status bar has no key hints.
#[tokio::test]
async fn the_float_hides_the_panes_and_the_hints() {
    let root = repo("float-hides", &files());
    // The branch of the repository, as its `HEAD` names it.
    std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/master\n").unwrap();
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    key(&mut a, KeyCode::Char('c'));
    let before = draw(&mut a, 120, 40);
    let hint = a.keys.first(zendo::keys::Pane::Chat, "send");
    assert!(before[38].contains(&hint) || before[39].contains(&hint), "the chat shows its hints first:\n{}", before.join("\n"));
    alt(&mut a, 'n');
    let screen = draw(&mut a, 120, 40);
    let top = screen.iter().find(|l| l.contains("new note")).unwrap_or_else(|| panic!("no top line:\n{}", screen.join("\n")));
    assert!(top.contains("docs/notes/new note") && top.contains("master") && top.contains("[ esc close ]"), "{top}");
    assert!(!screen[39].contains(&hint), "no key hints:\n{}", screen.join("\n"));
    let (dim, fg, ink) = (float_colors(&mut a, 120, 40), a.theme().fg, a.theme().on_float().fg);
    assert_ne!(dim.0, fg, "the screen behind is dim");
    assert_eq!(dim.1, ink, "the note in the float is not: it has the ink of the float");
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

/// The color of a char of the screen behind (top left) and of the title in the float.
fn float_colors(a: &mut App, w: u16, h: u16) -> (ratatui::style::Color, ratatui::style::Color) {
    typ(a, "Tea");
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let behind = (0..w).map(|x| &buf[(x, 0)]).find(|c| c.symbol() != " ").map(|c| c.fg).unwrap();
    let title = (0..h).flat_map(|y| (0..w - 2).map(move |x| (x, y))).find(|p| buf[*p].symbol() == "T" && buf[(p.0 + 1, p.1)].symbol() == "e" && buf[(p.0 + 2, p.1)].symbol() == "a").unwrap();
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
    a.reader.to_row(12);
    a.reader.select_from((10, 0));
    let scroll = a.reader.scroll();
    alt(&mut a, 'n');
    typ(&mut a, "A line of text.");
    title(&mut a, "Tea");
    let screen = draw(&mut a, 120, 40).join("\n");
    let today = chrono::Local::now().format("%a %-d %b").to_string();
    assert!(screen.contains(&today), "the date under the title:\n{screen}");
    key(&mut a, KeyCode::Esc);
    assert!(a.writer.float().is_none(), "esc closes the float");
    let saved: Vec<String> = notes(&root).into_iter().filter(|n| n.ends_with("-tea.md")).collect();
    assert_eq!(saved.len(), 1, "{:?}", notes(&root));
    let text = std::fs::read_to_string(root.join("docs/notes").join(&saved[0])).unwrap();
    assert!(text.starts_with("# Tea\n") && text.contains("A line of text."), "{text}");
    assert_eq!(a.files.current_path(), Some(root.join(DESIGN).as_path()), "the same file");
    assert_eq!((a.mode, a.focus, a.reader.row(), a.reader.anchor(), a.reader.scroll()), (Mode::Read, Focus::Note, 12, Some((10, 0)), scroll));
    assert!(a.files.notes().iter().any(|n| n.title == "Tea"), "the new note is in the notes list");
    let _ = std::fs::remove_dir_all(&root);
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
    assert!(std::fs::read_to_string(root.join(NOTE)).unwrap().contains("Unsaved "), "saved before the float");
    key(&mut a, KeyCode::Esc);
    assert_eq!((a.mode, a.writer.file()), (Mode::Write, Some(root.join(NOTE).as_path())), "write mode again");
    let _ = std::fs::remove_dir_all(&root);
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
    assert_eq!((a.files.tree().view, a.focus), (zendo::docs::tree::View::Notes, zendo::app::Focus::Tree));
    key(&mut a, KeyCode::Char('n'));
    assert!(in_float(&a), "n in the Notes view");
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.focus, zendo::app::Focus::Tree, "back in the Notes view");
    key(&mut a, KeyCode::Enter);
    assert!(a.writer.float().is_none() && a.mode == Mode::Read && a.files.current().is_some(), "a note that is there opens in the note pane");
    let _ = std::fs::remove_dir_all(&root);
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
    assert!(screen.contains(&format!("docs/notes/{date}-green-builds.md")), "{screen}");
    assert!(a.writer.float().is_some(), "the float stays open after a save");
    let _ = std::fs::remove_dir_all(&root);
}

// FLOAT-24: a long path loses its first chars, so that it fits before the branch and the button.
#[tokio::test]
async fn a_long_path_loses_its_head_to_fit_the_buttons() {
    let root = repo("float-long-path", &files());
    let mut a = app(&root);
    a.files.set_branch(Some("main".into()));
    alt(&mut a, 'n');
    typ(&mut a, "Empty new note with a very long title that does not fit into the top line at all");
    a.save();
    let screen = draw(&mut a, 80, 30);
    let top = screen.iter().find(|l| l.contains("[ esc close ]")).unwrap_or_else(|| panic!("{}", screen.join("\n")));
    let name = a.writer.path().unwrap().file_name().unwrap().to_string_lossy().to_string();
    let tail: String = name.chars().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
    assert!(top.contains('…') && top.contains(&format!("{tail}  main  [ esc close ]  │")), "{top}");
    let _ = std::fs::remove_dir_all(&root);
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
    assert_eq!(r - l - 1, a.column_width() as usize + 8, "the column and two margins");
    let centre = (l + r) / 2;
    assert!(centre.abs_diff(80) <= 1, "over the note pane, alone on the screen: {l}..{r}");
    let top = screen.iter().position(|row| row.contains("[ esc close ]")).unwrap();
    assert_eq!(top, 2, "one row above the box, then its border");
    let _ = std::fs::remove_dir_all(&root);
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
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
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
    assert!(a.writer.float().is_some() && a.mode == Mode::Write, "still in the float");
    assert_eq!((a.threads.shown(), a.state.tree, a.work.delta_open(), a.cli.pane), (false, false, false, None), "no pane opened");
    assert_eq!(a.writer.editor().text(), "# \n\nTea", "the same note");
    key(&mut a, KeyCode::Tab);
    assert_eq!(a.focus, Focus::Note, "tab does not move the focus");
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FLOAT-12: a float without text makes no file.
#[tokio::test]
async fn an_empty_float_makes_no_file() {
    let root = repo("float-empty", &files());
    let mut a = app(&root);
    let before = notes(&root);
    alt(&mut a, 'n');
    key(&mut a, KeyCode::Esc);
    assert!(a.writer.float().is_none());
    assert_eq!(notes(&root), before);
    let _ = std::fs::remove_dir_all(&root);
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
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let t = *a.theme();
    let r = a.writer.float().unwrap().rect;
    let border = (r.left()..r.right()).flat_map(|x| [(x, r.top()), (x, r.bottom() - 1)]).chain((r.top()..r.bottom()).flat_map(|y| [(r.left(), y), (r.right() - 1, y)]));
    let empty = (r.left()..r.right()).map(|x| (x, r.bottom() - 2));
    assert!(border.chain(empty).all(|p| buf[p].bg == t.float), "the border and the empty rows of the float have the float color");
    let tea = (r.top()..r.bottom()).flat_map(|y| (r.left()..r.right() - 2).map(move |x| (x, y))).find(|&(x, y)| buf[(x, y)].symbol() == "T" && buf[(x + 1, y)].symbol() == "e" && buf[(x + 2, y)].symbol() == "a").unwrap();
    assert_eq!(buf[tea].fg, t.on_float().fg, "the text of the float has the ink of the float");
    assert_eq!(buf[(0, 0)].bg, t.bg, "the screen behind keeps the note color");
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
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
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let ink = a.theme().on_float();
    let r = a.writer.float().unwrap().rect;
    let cells = |y: u16| (r.left()..r.right()).map(move |x| (x, y));
    let leaf = (r.top() + 2..r.bottom()).flat_map(cells).find(|&p| buf[p].symbol() == "L").unwrap();
    assert_eq!(buf[leaf].fg, ink.fg, "a row off the cursor has the ink of the float");
    let cup = cells(leaf.1).skip_while(|&p| p != leaf).find(|&p| buf[p].symbol() == "c").unwrap();
    assert_eq!(buf[cup].bg, ink.panel, "inline code stands on the code panel of the float");
    assert_ne!(buf[cup].bg, buf[leaf].bg, "inline code stands out of the text");
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FLOAT-22: until the note has a title, `new note` stands in its place, in dim colors.
#[tokio::test]
async fn the_float_shows_new_note_until_the_title() {
    let root = repo("float-new-note", &files());
    let mut a = app(&root);
    let in_place = |screen: &[String]| screen.iter().any(|l| l.contains('│') && l.replace('│', "").trim() == "new note");
    alt(&mut a, 'n');
    typ(&mut a, "Leaf");
    assert!(in_place(&draw(&mut a, 120, 40)), "`new note` in place of the title");
    title(&mut a, "Tea");
    key(&mut a, KeyCode::Down);
    let screen = draw(&mut a, 120, 40);
    assert!(!in_place(&screen), "the title in its place:\n{}", screen.join("\n"));
    let _ = std::fs::remove_dir_all(&root);
}

/// Type a title into the title line of the float, from the body.
fn title(a: &mut App, text: &str) {
    while a.writer.editor().row > 0 {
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
fn note_with(root: &std::path::Path, part: &str) -> Option<String> {
    notes(root).into_iter().find(|n| n.contains(part)).and_then(|n| std::fs::read_to_string(root.join("docs/notes").join(n)).ok())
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
    until(&mut a, |a| a.writer.editor().lines[0].len() > 2).await;
    assert_eq!(a.writer.editor().lines[..2], ["# Mock title of 3 lines".to_string(), String::new()], "the title and an empty line");
    assert_eq!((a.writer.editor().row, a.writer.editor().col), (4, 5), "the cursor on the same char");
    typ(&mut a, " tea.");
    a.save();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let named = root.join(format!("docs/notes/{date}-mock-title-of-3-lines.md"));
    assert_eq!(a.writer.path(), Some(&named), "the file has the name of the title: {:?}", notes(&root));
    assert!(std::fs::read_to_string(&named).unwrap().contains("White tea."));
    assert_eq!(notes(&root).len(), 2, "no file of the old name: {:?}", notes(&root));
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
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
    until(&mut a, |_| note_with(&root, "mock-title-of-1-lines").is_some()).await;
    assert!(note_with(&root, "mock-title-of-1-lines").unwrap().starts_with("# Mock title of 1 lines\n\nOnly one line."));
    alt(&mut a, 'n');
    lines(&mut a, &["Cups.", "Pots.", "Leaves."]);
    a.save();
    until(&mut a, |a| a.writer.editor().lines[0].len() > 2).await;
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "Water.");
    key(&mut a, KeyCode::Esc);
    until(&mut a, |_| note_with(&root, "mock-title-of-4-lines").is_some()).await;
    assert!(note_with(&root, "mock-title-of-4-lines").unwrap().starts_with("# Mock title of 4 lines\n"));
    assert!(note_with(&root, "mine").is_some_and(|t| t.starts_with("# Mine\n")), "the title of the user stays: {:?}", notes(&root));
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

/// A mock `claude` in `root` that answers `title` to each question.
fn title_api(root: &std::path::Path, title: &str) -> MockClaude {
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
    a.link.set_api(Some(cli.api("haiku")));
    alt(&mut a, 'n');
    lines(&mut a, &["Green tea.", "Black tea.", "White"]);
    a.save();
    until(&mut a, |a| a.writer.editor().lines[0].len() > 2).await;
    assert_eq!(a.writer.editor().lines[0], "# Kinds of tea");
    let asked = cli.asked();
    assert_eq!(asked.len(), 1, "{asked:#?}");
    let prompt = asked[0].prompt();
    assert!(prompt.contains("TITLE: <the title>") && prompt.contains("Black tea."), "{prompt}");
    assert!(!a.link.running(), "the agent does not start for a title");
    let _ = std::fs::remove_dir_all(&root);
}

// FLOAT-19, NAMES-15: with the light model, closing the float titles the note in its file through
// `claude -p`, without the agent.
#[cfg(unix)]
#[tokio::test]
async fn closing_the_float_titles_the_note_through_the_api() {
    let root = repo("float-title-close-api", &files());
    let mut a = app(&root);
    let cli = title_api(&root, "Single sentence");
    a.link.set_api(Some(cli.api("haiku")));
    alt(&mut a, 'n');
    typ(&mut a, "Only one line.");
    key(&mut a, KeyCode::Esc);
    until(&mut a, |_| note_with(&root, "single-sentence").is_some()).await;
    assert!(note_with(&root, "single-sentence").unwrap().starts_with("# Single sentence\n\nOnly one line."));
    assert_eq!(cli.asked().len(), 1);
    assert!(!a.link.running(), "the agent does not start for a title");
    let _ = std::fs::remove_dir_all(&root);
}

// PROFILE-16: `a broken notes table turns the notes off`: with the notes off, the float shows the
// error in place of the note; the keys write nothing, and `esc` saves no note.
#[tokio::test]
async fn the_float_shows_the_error_of_the_notes() {
    let root = repo("float-notes-off", &files());
    let mut a = app(&root);
    a.cfg.notes_off = Some("/h/.zendo/profiles/work.toml line 3: notes: missing field `machine`: notes are off".into());
    draw(&mut a, 160, 40);
    alt(&mut a, 'n');
    assert!(a.writer.float().is_some(), "the float opens");
    let screen = draw(&mut a, 160, 40).join("\n");
    assert!(screen.contains("missing field `machine`") && screen.contains("are off"), "{screen}");
    key(&mut a, KeyCode::Char('x'));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    assert!(a.writer.float().is_none(), "esc closes the float");
    assert_eq!(notes(&root), ["2026-11-12-idea.md"], "no note");
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

/// The app of `root` with the strict setting `off` broken: `env` and `agent` also make it offline
/// (PROFILE-14).
fn app_with_off(root: &std::path::Path, off: &str) -> App {
    let off_map = [(off.to_string(), format!("/h/.zendo/profiles/work.toml line 2: {off}: broken: the setting is off"))].into();
    let agent_env = zendo::setup::config::AgentEnv { off: off_map, ..Default::default() };
    let offline = off == "env" || off == "agent";
    App::new(zendo::app::Config { agent_env, offline, ..app(root).cfg }).unwrap()
}

/// A few ticks of `a`, for a test that waits for nothing to happen.
async fn idle(a: &mut App) {
    for _ in 0..20 {
        a.tick();
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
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
        a.link.set_api(Some(cli.api("haiku")));
        alt(&mut a, 'n');
        lines(&mut a, &["Green tea.", "Black tea.", "White"]);
        a.save();
        key(&mut a, KeyCode::Esc);
        idle(&mut a).await;
        assert!(cli.asked().is_empty(), "{off}: {:#?}", cli.asked());
        assert!(!a.link.running(), "{off}: no agent starts for a title");
        assert!(note_with(&root, "leaked").is_none(), "{off}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

// PROFILE-14: with an error in `env`, `ctrl-o` starts no Claude Code session, and says why in red.
#[tokio::test]
async fn a_broken_env_starts_no_session_of_claude_code() {
    let root = repo("cli-env-off", &files());
    let mut a = app_with_off(&root, "env");
    a.switch_session(0);
    a.focus = Focus::Claude;
    ctrl(&mut a, 'o');
    assert!(!a.cli.running(0), "no Claude Code session");
    assert!(a.red.iter().any(|m| m.contains("env: broken")), "{:?}", a.red);
    let _ = std::fs::remove_dir_all(&root);
}
