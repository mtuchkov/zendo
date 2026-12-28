//! Text input: the rich editors (the note in write mode, the chat input) format and go on with
//! lists and code blocks; every one-line field has the keys of a text box (TEXT-1 to TEXT-11).
use crate::common;
use crate::common::docs_mode;
use common::{app, ctrl, draw, key, repo, typ};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, overlays};
use zendo::core::docs;
use zendo::core::shared::read_place;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::keys::{Keymap, Pane};
use zendo::runtime;
use zendo::runtime::Driver as App;

const NOTE: &str = "docs/notes/2026-11-17-text.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (NOTE, "# Text\n\nThe first paragraph.\n"),
        ("docs/zendo/zendo.md", "# Zendo\n"),
    ]
}

fn press(a: &mut App, code: KeyCode, m: KeyModifiers) {
    a.on_key(KeyEvent::new(code, m));
}

fn alt(a: &mut App, c: char) {
    press(a, KeyCode::Char(c), KeyModifiers::ALT);
}

/// Write mode in a new paragraph at the end of the file.
fn writing(name: &str) -> (PathBuf, App) {
    let root = repo(name, &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    a.editor(docs::Msg::editor_cursor(usize::MAX, usize::MAX));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    (root, a)
}

/// The chat input in focus.
fn chatting(name: &str) -> (PathBuf, App) {
    let root = repo(name, &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    (root, a)
}

fn input(a: &App) -> String {
    common::input::text(a)
}

// TEXT-4: ctrl-x cuts the selection in the chat input.
#[tokio::test]
async fn ctrl_x_cuts_in_the_chat_input() {
    let (root, mut a) = chatting("text-chat-cut");
    typ(&mut a, "hello world");
    press(&mut a, KeyCode::Home, KeyModifiers::SHIFT);
    ctrl(&mut a, 'x');
    assert_eq!((input(&a).as_str(), a.clip()), ("", Some("hello world")));
    let _ = fs::remove_dir_all(&root);
}

// TEXT-5, TEXT-13: the keys and the marks typed on a selection mark bold, italic, code and quote in
// the chat input as in write mode.
#[tokio::test]
async fn the_chat_input_marks_bold_italic_code_and_quote() {
    let (root, mut a) = chatting("text-chat-marks");
    typ(&mut a, "one two three");
    ctrl(&mut a, 'b');
    assert_eq!(input(&a), "one two **three**");
    press(&mut a, KeyCode::Char('w'), KeyModifiers::CONTROL);
    typ(&mut a, "x");
    press(&mut a, KeyCode::Left, KeyModifiers::SHIFT);
    typ(&mut a, "`");
    assert_eq!(input(&a), "one two `x`");
    press(&mut a, KeyCode::Home, KeyModifiers::NONE);
    ctrl(&mut a, 'i');
    assert_eq!(input(&a), "*one* two `x`");
    press(&mut a, KeyCode::End, KeyModifiers::SHIFT);
    typ(&mut a, ">");
    assert_eq!(input(&a), "> *one* two `x`");
    let _ = fs::remove_dir_all(&root);
}

// TEXT-8, TEXT-9, TEXT-10: the new line key of the chat goes on with a list; enter sends.
#[tokio::test]
async fn the_chat_goes_on_with_lists() {
    let (root, mut a) = chatting("text-chat-list");
    typ(&mut a, "12. first");
    ctrl(&mut a, 'j');
    assert_eq!(input(&a), "12. first\n13. ");
    typ(&mut a, "second");
    press(&mut a, KeyCode::Enter, KeyModifiers::SHIFT);
    typ(&mut a, "- a");
    press(&mut a, KeyCode::Enter, KeyModifiers::SHIFT);
    assert_eq!(
        input(&a),
        "12. first\n13. second\n14. - a\n15. ",
        "a bullet after a number is the text of the item"
    );
    let _ = fs::remove_dir_all(&root);
}

// TEXT-7, TEXT-10: in the chat, enter after an opening fence closes the block, and enter in the
// block is a new line; alt-enter sends.
#[tokio::test]
async fn the_chat_closes_a_fence_and_enter_stays_in_the_block() {
    let (root, mut a) = chatting("text-chat-fence");
    typ(&mut a, "see ```rust");
    assert!(
        !common::input::in_code(&a),
        "a fence is at the start of a line"
    );
    ctrl(&mut a, 'u');
    typ(&mut a, "```rust");
    key(&mut a, KeyCode::Enter);
    assert_eq!(input(&a), "```rust\n\n```");
    typ(&mut a, "let x = 1;");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "let y = 2;");
    assert_eq!(input(&a), "```rust\nlet x = 1;\nlet y = 2;\n```");
    // alt-enter sends also from a code block.
    press(&mut a, KeyCode::Enter, KeyModifiers::ALT);
    assert_eq!(input(&a), "");
    let _ = fs::remove_dir_all(&root);
}

// TEXT-7, TEXT-9: in write mode, enter after a fence closes it, and a numbered list counts on.
#[test]
fn write_mode_closes_fences_and_counts_on() {
    let (root, mut a) = writing("text-write");
    typ(&mut a, "7. seven");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "eight");
    key(&mut a, KeyCode::Enter);
    // Enter on the empty item ends the list: the item becomes an empty line, and the cursor goes
    // to a new line under it.
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "```sh");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "ls");
    let lines = query::docs(&a).edit_lines();
    let tail: Vec<&str> = lines
        .iter()
        .rev()
        .take(6)
        .rev()
        .map(String::as_str)
        .collect();
    assert_eq!(tail, ["7. seven", "8. eight", "", "```sh", "ls", "```"]);
    let _ = fs::remove_dir_all(&root);
}

// TEXT-8, TEXT-9: after the end of a list in write mode, an empty line keeps the next line out of
// the last item (#86).
#[test]
fn ending_a_list_in_write_mode_leaves_an_empty_line() {
    let (root, mut a) = writing("text-write-list-end");
    typ(&mut a, "- a");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "b");
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "7. x");
    let lines = query::docs(&a).edit_lines();
    let tail: Vec<&str> = lines
        .iter()
        .rev()
        .take(4)
        .rev()
        .map(String::as_str)
        .collect();
    assert_eq!(tail, ["- a", "- b", "", "7. x"]);
    let _ = fs::remove_dir_all(&root);
}

// TEXT-19, TEXT-22, TEXT-27: in write mode, enter starts a new paragraph and ctrl-j goes on with
// the paragraph; the empty line that enter made goes when the cursor leaves it untouched.
#[test]
fn write_mode_parts_paragraphs_and_the_line_end_goes_on() {
    let root = repo("text-write-paragraphs", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    a.editor(docs::Msg::editor_cursor(2, usize::MAX));
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "one");
    ctrl(&mut a, 'j');
    typ(&mut a, "two");
    press(&mut a, KeyCode::Enter, KeyModifiers::SHIFT);
    typ(&mut a, "three");
    key(&mut a, KeyCode::Enter);
    let lines = query::docs(&a).edit_lines();
    assert_eq!(lines[lines.len() - 3..], ["three", "", ""]);
    key(&mut a, KeyCode::Up);
    let lines = query::docs(&a).edit_lines();
    assert_eq!(lines[lines.len() - 3..], ["two", "three", ""]);
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        fs::read_to_string(root.join(NOTE)).unwrap(),
        "# Text\n\nThe first paragraph.\n\none\ntwo\nthree\n"
    );
    let _ = fs::remove_dir_all(&root);
}

// TEXT-6, TEXT-13: a backtick typed on lines in write mode puts a code block around them.
#[test]
fn a_backtick_on_lines_makes_a_code_block() {
    let (root, mut a) = writing("text-write-code");
    typ(&mut a, "a = 1");
    // One line end of the paragraph (TEXT-22).
    ctrl(&mut a, 'j');
    typ(&mut a, "b = 2");
    // Write mode joins the lines of a paragraph: shift and left select back to the first line.
    (0..11).for_each(|_| press(&mut a, KeyCode::Left, KeyModifiers::SHIFT));
    typ(&mut a, "`");
    let lines = query::docs(&a).edit_lines();
    let tail: Vec<&str> = lines
        .iter()
        .rev()
        .take(4)
        .rev()
        .map(String::as_str)
        .collect();
    assert_eq!(tail, ["```", "a = 1", "b = 2", "```"]);
    let _ = fs::remove_dir_all(&root);
}

// TEXT-1, TEXT-2: the find field moves by words and to its ends, types at the cursor, and cuts.
#[tokio::test]
async fn the_find_field_is_a_text_box() {
    let root = repo("text-find", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    alt(&mut a, '/');
    assert!(query::overlays(&a).has(overlays::Overlay::Find));
    typ(&mut a, "docs zendo");
    press(&mut a, KeyCode::Left, KeyModifiers::CONTROL);
    press(&mut a, KeyCode::Backspace, KeyModifiers::NONE);
    typ(&mut a, "/");
    assert_eq!(query::docs(&a).find_view().query.text(), "docs/zendo");
    press(&mut a, KeyCode::Home, KeyModifiers::NONE);
    press(&mut a, KeyCode::End, KeyModifiers::SHIFT);
    ctrl(&mut a, 'x');
    assert_eq!(
        (query::docs(&a).find_view().query.text(), a.clip()),
        ("", Some("docs/zendo"))
    );
    draw(&mut a, 120, 30);
    let _ = fs::remove_dir_all(&root);
}

// TEXT-1, TEXT-3: a file name takes a paste at the cursor, in one line.
#[test]
fn a_file_name_takes_a_paste_in_one_line() {
    let root = repo("text-prompt", &files());
    let mut a = app(&root);
    a.files(docs::Msg::library_new_file(false, false, String::new()));
    typ(&mut a, "docs/");
    a.on_paste("idea\nnotes".into());
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    typ(&mut a, "x");
    assert_eq!(
        query::docs(&a)
            .library_view()
            .prompt
            .and_then(|p| p.field())
            .map(|f| f.text().to_string()),
        Some("docs/idea xnotes".into())
    );
    let _ = fs::remove_dir_all(&root);
}

// TEXT-11: the keys of every field are in `[textbox]` of the keymap, and the help shows them.
#[test]
fn the_text_box_keys_are_in_the_keymap_and_the_help() {
    let k = Keymap::defaults();
    let ev = |c, m| KeyEvent::new(c, m);
    assert_eq!(
        k.local(Pane::Field, &ev(KeyCode::Char('x'), KeyModifiers::CONTROL)),
        Some("cut")
    );
    assert_eq!(
        k.local(Pane::Field, &ev(KeyCode::Left, KeyModifiers::CONTROL)),
        Some("word_left")
    );
    assert_eq!(
        k.local(Pane::Chat, &ev(KeyCode::Char('x'), KeyModifiers::CONTROL)),
        Some("cut")
    );
    assert_eq!(
        k.local(Pane::Chat, &ev(KeyCode::Enter, KeyModifiers::ALT)),
        Some("send_now")
    );
    assert_eq!(
        k.local(Pane::Field, &ev(KeyCode::Char('a'), KeyModifiers::CONTROL)),
        None,
        "home and end only"
    );
    let root = repo("text-help", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('e'));
    key(&mut a, KeyCode::F(1));
    let screen = draw(&mut a, 200, 70).join("\n");
    assert!(
        screen.contains("TEXTBOX") && screen.contains("clear the field"),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

const TASKS: &str = "docs/notes/2026-11-17-tasks.md";

fn click(a: &mut App, x: u16, y: u16) {
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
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
}

/// The place of the first `c` on the screen.
fn find_on(screen: &[String], c: char) -> (u16, u16) {
    let y = screen
        .iter()
        .position(|r| r.contains(c))
        .unwrap_or_else(|| panic!("no {c} on {screen:#?}"));
    let x = screen[y].chars().position(|x| x == c).unwrap();
    (x as u16, y as u16)
}

// TEXT-14: a click on the box of a task in read mode checks it in the file; a second click opens it.
#[test]
fn a_click_on_a_task_box_checks_it() {
    let root = repo(
        "text-task-read",
        &[
            (TASKS, "# Tasks\n\n- [ ] milk\n- [x] bread\n"),
            ("docs/zendo/zendo.md", "# Zendo\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join(TASKS));
    let screen = draw(&mut a, 120, 30);
    let (x, y) = find_on(&screen, '☐');
    click(&mut a, x, y);
    assert_eq!(
        fs::read_to_string(root.join(TASKS)).unwrap(),
        "# Tasks\n\n- [x] milk\n- [x] bread\n"
    );
    let screen = draw(&mut a, 120, 30);
    assert!(!screen.iter().any(|r| r.contains('☐')), "{screen:#?}");
    click(&mut a, x, y);
    assert_eq!(
        fs::read_to_string(root.join(TASKS)).unwrap(),
        "# Tasks\n\n- [ ] milk\n- [x] bread\n"
    );
    let _ = fs::remove_dir_all(&root);
}

// TEXT-14, DOC-1: in write mode a click on the box changes the task in the text and on the screen.
#[test]
fn a_click_on_a_task_box_in_write_mode() {
    let root = repo(
        "text-task-write",
        &[
            (TASKS, "# Tasks\n\nintro\n\n- [ ] milk\n"),
            ("docs/zendo/zendo.md", "# Zendo\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join(TASKS));
    draw(&mut a, 120, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("intro"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    let screen = draw(&mut a, 120, 30);
    let (x, y) = find_on(&screen, '☐');
    click(&mut a, x, y);
    assert!(
        query::docs(&a)
            .edit_lines()
            .iter()
            .any(|l| l == "- [x] milk"),
        "{:?}",
        query::docs(&a).edit_lines()
    );
    // The drawn row shows the new line too, also with the cursor on another line, whose rows come
    // from the model (DOC-1, D21-1): the model takes the lines that changed.
    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Up);
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen.iter().any(|r| r.contains("☑ milk")) && !screen.iter().any(|r| r.contains('☐')),
        "{screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// TEXT-14, NOTE-32, BUDGET-1 (#87): write mode keeps the spans of the rows around the view and the
// cursor only; a click where the box would be, on a row of a long task line far below its first
// row, which has no span, is no click on the box of the task.
#[test]
fn a_click_on_a_later_row_of_a_long_task_is_no_click_on_its_box() {
    let long = format!("# Tasks\n\n- [ ] {}\n\nend\n", "word ".repeat(3_000));
    let root = repo(
        "text-task-write-long",
        &[(TASKS, long.as_str()), ("docs/zendo/zendo.md", "# Zendo\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(TASKS));
    draw(&mut a, 120, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("end"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("word word"))
        .unwrap_or_else(|| panic!("a row of the task: {screen:#?}"));
    assert!(!screen.iter().any(|r| r.contains('☐')), "{screen:#?}");
    let x = screen[y]
        .find("word word")
        .map(|i| screen[y][..i].chars().count())
        .unwrap();
    click(&mut a, (x - 2) as u16, y as u16);
    let lines = &query::docs(&a).edit_lines();
    assert!(
        lines.iter().any(|l| l.starts_with("- [ ] word")),
        "the task stays open: {:?}",
        lines
            .iter()
            .map(|l| l.chars().take(20).collect::<String>())
            .collect::<Vec<_>>()
    );
    let _ = fs::remove_dir_all(&root);
}

fn today() -> String {
    runtime::terminal::system_dates().format(chrono::Local::now().date_naive())
}

// TEXT-15, TEXT-16, TEXT-17: in write mode `//` puts the date of today; while the selector is on, `k`
// and `j` change the part and are no text; enter leaves it, and the keys type again.
#[test]
fn slashes_open_the_date_selector_in_write_mode() {
    let (root, mut a) = writing("text-date-write");
    typ(&mut a, "due //");
    let line = |a: &App| query::docs(a).edit_lines()[query::docs(a).edit_cursor().0].clone();
    assert_eq!(line(&a), format!("due {}", today()));
    typ(&mut a, "kj");
    assert_eq!(
        line(&a),
        format!("due {}", today()),
        "up and down: the same date again"
    );
    key(&mut a, KeyCode::Enter);
    typ(&mut a, " x");
    assert_eq!(line(&a), format!("due {} x", today()));
    let _ = fs::remove_dir_all(&root);
}

// TEXT-15, TEXT-8, DOC-8: a new note has no file before its first save, and it is prose: `//`
// puts the date of today, and a new line on a bullet item starts the next item.
#[test]
fn a_new_note_before_its_first_save_is_prose() {
    let root = repo("text-new-note-prose", &files());
    let mut a = app(&root);
    a.editor(docs::Msg::editor_write_new());
    a.focus_on(Focus::Note);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    assert_eq!(query::docs(&a).edit_path(), None, "no file before the save");
    let line = |a: &App| query::docs(a).edit_lines()[query::docs(a).edit_cursor().0].clone();
    typ(&mut a, "due //");
    assert_eq!(line(&a), format!("due {}", today()), "the date of today");
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "- a");
    key(&mut a, KeyCode::Enter);
    assert_eq!(line(&a), "- ", "the next item of the list");
    assert_eq!(query::docs(&a).edit_path(), None, "still no file");
    let _ = fs::remove_dir_all(&root);
}

// TEXT-17: in the chat, enter leaves the date selector and does not send.
#[tokio::test]
async fn enter_in_the_chat_date_selector_does_not_send() {
    let (root, mut a) = chatting("text-date-chat");
    typ(&mut a, "//");
    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Enter);
    assert_ne!(input(&a), "", "not sent");
    assert!(!common::input::date_open(&a));
    let _ = fs::remove_dir_all(&root);
}
