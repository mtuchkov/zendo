//! Comments with markdown in a code file (docs/zendo/files/files-code-comments.md, ADR 0037): in
//! read mode, the comments that the mock language server marks as documentation render as markdown
//! in the code; with the server off every comment stays as it is.
use crate::common;
use common::lsp::{Mock, location, read_cursor, ready, shows};
use common::{key, rekey, typ, until};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::style::Modifier;
use serde_json::json;
use std::fs;
use zendo::core::app;
use zendo::core::app::code_nav::hover;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Cmd, Focus, Msg};
use zendo::core::docs::editor;
use zendo::core::docs::editor::read;
use zendo::core::screen::copies;
use zendo::keys::Pane;
use zendo::runtime::platform::{Driver as App, clock};
use zendo::text::select::Region;

/// The file of the example of the specification, with a plain comment in the body.
const STORE: &str = "/// The store of the notes.\n///\n/// Each note is a **file**; see [`Note`], [the note](crate::Note) and `docs/notes.md`.\n///\n/// ```\n/// let s = Store::open(\"~/notes\")?;\n/// ```\npub struct Store {\n    // a * b * c\n    /// The notes.\n    notes: Vec<Note>,\n}\n";

/// The data of the semantic tokens of the mock: a token `comment` with the modifier `documentation`
/// on each of the lines 1 to 7, a plain `comment` on line 9 and a comment of documentation on line
/// 10, in the default legend of the mock.
fn tokens() -> Vec<u32> {
    let lines: Vec<&str> = STORE.lines().collect();
    let doc = (0..7).flat_map(|i| [u32::from(i > 0), 0, lines[i].len() as u32, 5, 2]);
    doc.chain([2, 4, 12, 5, 0, 1, 0, 14, 5, 2]).collect()
}

/// A repository with `src/store.rs` and a mock server that gives its tokens and the definition of
/// `Note` at the name in the comment.
fn store_mock(name: &str) -> Mock {
    let p = Mock::new(name, json!({}));
    let definition = json!({"method": "textDocument/definition", "file": "src/store.rs", "line": 2, "result": location(&p.root, "src/store.rs", 9, 4)});
    let script = json!({"tokens": [{"file": "src/store.rs", "data": tokens()}], "answers": [definition], "log": p.dir.join("log")});
    fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    fs::write(p.root.join("src/store.rs"), STORE).unwrap();
    p
}

/// A frame of 120 by 30: its rows as text, and its cells.
fn frame(a: &mut App) -> (Vec<String>, Buffer) {
    let mut term = ratatui::Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    (
        (0..30)
            .map(|y| (0..120).map(|x| buf[(x, y)].symbol().to_string()).collect())
            .collect(),
        buf,
    )
}

/// The cell of the first char of `text` on the frame.
fn cell(rows: &[String], text: &str) -> (u16, u16) {
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        rows[y][..rows[y].find(text).unwrap()].chars().count() as u16,
        y as u16,
    )
}

/// The action `name` of the pane `pane`, by its first key.
fn act(a: &mut App, pane: Pane, name: &str) {
    let k = a.keys.keys_of(pane, name).first().unwrap().first;
    a.on_key(KeyEvent::new(k.code, rekey::mods(k)));
    a.tick();
}

/// zendo with the server of the mock ready and `src/store.rs` in read mode, its comments rendered.
async fn rendered(p: &Mock) -> App {
    let mut a = ready(p, "").await;
    a.open_file(p.root.join("src/store.rs"));
    shows(&mut a, &p.root, "src/store.rs").await;
    until(&mut a, "the comments of the code document", |a| {
        query::docs(a)
            .writer()
            .document()
            .is_some_and(|d| !d.kept().comments().0.is_empty())
    })
    .await;
    a.focus_on(Focus::Note);
    a
}

// FILES-119, FILES-121, FILES-23: read mode renders the comment of documentation as markdown, with
// no `///`, `file` in bold and the example in the colors of Rust, keeps the plain comment, and shows
// the number 3 on the row of `Each note`; write mode shows each `///` of the source.
#[tokio::test]
async fn a_doc_comment_renders_as_markdown_in_read_mode() {
    let p = store_mock("comments-render");
    let mut a = rendered(&p).await;
    let (rows, buf) = frame(&mut a);
    assert!(rows.iter().all(|r| !r.contains("///")), "{rows:#?}");
    assert!(
        rows.iter().any(|r| r.contains("// a * b * c")),
        "the plain comment stays: {rows:#?}"
    );
    let each = rows
        .iter()
        .find(|r| r.contains("│ Each note"))
        .expect("the row of Each note");
    assert!(
        each.contains(" 3 │ Each note"),
        "the number of its line: {each}"
    );
    let (x, y) = cell(&rows, "file;");
    assert!(
        buf[(x, y)].modifier.contains(Modifier::BOLD),
        "file in bold"
    );
    let (x, y) = cell(&rows, "let s = ");
    let keyword = &buf[(x, y)];
    let plain = &buf[cell(&rows, "Each note")];
    assert!(
        keyword.fg != plain.fg && !keyword.modifier.contains(Modifier::ITALIC),
        "let in the colors of Rust: {keyword:?} {plain:?}"
    );
    act(&mut a, Pane::Read, "write");
    let (rows, _) = frame(&mut a);
    assert_eq!(
        rows.iter().filter(|r| r.contains("///")).count(),
        8,
        "{rows:#?}"
    );
    let _ = fs::remove_dir_all(&p.dir);
}

// FILES-120: with the choice of `rust` off, each `///` line shows as it is in the source.
#[tokio::test]
async fn with_the_server_off_comments_stay_as_they_are() {
    let p = store_mock("comments-off");
    let mut a = App::new(p.config("off")).unwrap();
    a.open_file(p.root.join("src/store.rs"));
    shows(&mut a, &p.root, "src/store.rs").await;
    a.focus_on(Focus::Note);
    a.tick();
    let (rows, _) = frame(&mut a);
    for line in STORE.lines().take(7) {
        assert!(rows.iter().any(|r| r.contains(line)), "{line}: {rows:#?}");
    }
    let _ = fs::remove_dir_all(&p.dir);
}

/// The text that `y` copies in read mode.
fn copied(a: &mut App) -> Option<String> {
    let y = Msg::Key(KeyEvent::new(KeyCode::Char('y'), event::KeyModifiers::NONE));
    a.commands_of(y, clock::now()).into_iter().find_map(|c| {
        if let Cmd::Copies(copies::Cmd::Copy(text)) = c {
            Some(text)
        } else {
            None
        }
    })
}

/// The read cursor on the char `col` of the first row of the source line `line`.
fn place(a: &mut App, line: usize, col: usize) {
    let row = common::shown(a, editor::Pass::Front).rows[line];
    a.reader(read::Msg::Place { row, col });
}

// FILES-123: a selection in a rendered comment copies the source: a line of a comment whole with
// its marks, a line of code from or to the end of the selection; with no selection, the line of
// the comment under the cursor.
#[tokio::test]
async fn a_copy_in_a_rendered_comment_gives_the_source() {
    let p = store_mock("comments-copy");
    let mut a = rendered(&p).await;
    let lines: Vec<&str> = STORE.lines().collect();
    place(&mut a, 2, 4);
    key(&mut a, KeyCode::Char('v'));
    place(&mut a, 3, 0);
    assert_eq!(copied(&mut a), Some(lines[2..4].join("\n")));
    place(&mut a, 7, 4);
    key(&mut a, KeyCode::Char('v'));
    place(&mut a, 9, 4);
    assert_eq!(
        copied(&mut a),
        Some(format!("struct Store {{\n{}\n{}", lines[8], lines[9])),
        "the end of a line of code, and the comment whole"
    );
    place(&mut a, 6, 0);
    key(&mut a, KeyCode::Char('v'));
    place(&mut a, 7, 5);
    assert_eq!(
        copied(&mut a).as_deref(),
        Some("/// ```\npub st"),
        "the start of a line of code"
    );
    key(&mut a, KeyCode::Esc);
    place(&mut a, 2, 8);
    assert_eq!(
        copied(&mut a).as_deref(),
        Some(lines[2]),
        "the line under the cursor"
    );
    let _ = fs::remove_dir_all(&p.dir);
}

// FILES-122, NAV-1: a link to a name in the rendered comment opens its definition through the
// server, asked at the name in the source line.
#[tokio::test]
async fn a_link_to_a_name_opens_its_definition() {
    let p = store_mock("comments-link");
    let mut a = rendered(&p).await;
    let shown = common::shown(&a, editor::Pass::Front);
    let row = shown.rows[2];
    let text = shown.text.get(row).cloned().unwrap_or_default();
    let col = text
        .find("Note")
        .map(|b| text[..b].chars().count())
        .unwrap_or_else(|| panic!("{text}"));
    a.reader(read::Msg::Place { row, col });
    act(&mut a, Pane::Read, "open_link");
    let name = STORE.lines().nth(2).unwrap().find("Note`]").unwrap() as u64;
    let asked = p
        .logged("the request of the definition", |m| {
            m["method"] == "textDocument/definition"
        })
        .await;
    assert_eq!(
        (
            asked["params"]["position"]["line"].as_u64(),
            asked["params"]["position"]["character"].as_u64()
        ),
        (Some(2), Some(name))
    );
    let _ = fs::remove_dir_all(&p.dir);
}

// FILES-23, FILES-119: the cursor in a rendered comment stands on the same line of the source in
// write mode, and back in read mode.
#[tokio::test]
async fn the_cursor_keeps_its_line_across_modes() {
    let p = store_mock("comments-modes");
    let mut a = rendered(&p).await;
    let row = common::shown(&a, editor::Pass::Front).rows[5];
    a.reader(read::Msg::Place { row, col: 4 });
    act(&mut a, Pane::Read, "write");
    assert_eq!(
        query::docs(&a).writer().editor().row,
        5,
        "write mode on the line of the example"
    );
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert_eq!(read_cursor(&mut a).0, 5, "read mode on the same line");
    let _ = fs::remove_dir_all(&p.dir);
}

// FILES-122: a markdown link whose target is a name, `[the note](crate::Note)`, opens the
// definition of the name, asked at the name in the source line, with no search for a file.
#[tokio::test]
async fn a_markdown_link_to_a_name_opens_its_definition() {
    let p = store_mock("comments-link-path");
    let mut a = rendered(&p).await;
    let shown = common::shown(&a, editor::Pass::Front);
    let row = shown.rows[2];
    let text = shown.text.get(row).cloned().unwrap_or_default();
    let col = text
        .find("the note")
        .map(|b| text[..b].chars().count() + 1)
        .unwrap_or_else(|| panic!("{text}"));
    a.reader(read::Msg::Place { row, col });
    act(&mut a, Pane::Read, "open_link");
    let name = STORE.lines().nth(2).unwrap().find("crate::Note").unwrap() as u64;
    let asked = p
        .logged("the request of the definition", |m| {
            m["method"] == "textDocument/definition"
        })
        .await;
    assert_eq!(
        (
            asked["params"]["position"]["line"].as_u64(),
            asked["params"]["position"]["character"].as_u64()
        ),
        (Some(2), Some(name))
    );
    let _ = fs::remove_dir_all(&p.dir);
}

// FILES-123: a mouse selection from a rendered comment to the middle of a line of code copies the
// comment line whole and the code up to the char under the pointer, which the selection holds.
#[tokio::test]
async fn a_mouse_selection_copies_the_source_to_the_char_under_the_pointer() {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let p = store_mock("comments-mouse");
    let mut a = rendered(&p).await;
    let (rows, _) = frame(&mut a);
    let (from, to) = (cell(&rows, "let s = "), cell(&rows, "pub struct"));
    let mouse = |kind, (x, y): (u16, u16)| MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: event::KeyModifiers::NONE,
    };
    a.on_mouse(mouse(
        MouseEventKind::Down(MouseButton::Left),
        (from.0 + 2, from.1),
    ));
    a.on_mouse(mouse(
        MouseEventKind::Drag(MouseButton::Left),
        (to.0 + 5, to.1),
    ));
    a.on_mouse(mouse(
        MouseEventKind::Up(MouseButton::Left),
        (to.0 + 5, to.1),
    ));
    a.tick();
    let lines: Vec<&str> = STORE.lines().collect();
    assert_eq!(
        a.clip().map(str::to_string),
        Some(format!("{}\n{}\npub st", lines[5], lines[6]))
    );
    let _ = fs::remove_dir_all(&p.dir);
}

// FILES-123: only a selection of the note copies the source of a comment. A selection in the
// hover, whose rows lie where the rows of the doc comment of the note would be, copies what the
// hover shows, with no mark of a comment.
#[tokio::test]
async fn a_selection_in_the_hover_copies_what_it_shows() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let p = store_mock("comments-hover");
    let path = p.dir.join("script.json");
    let mut script: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    script["hover"] = json!("plain words of the hover");
    fs::write(&path, script.to_string()).unwrap();
    let mut a = rendered(&p).await;
    place(&mut a, 7, 12);
    a.on_key(KeyEvent::new(KeyCode::Char('K'), KeyModifiers::SHIFT));
    until(&mut a, "the hover", |a| hover::shown(a).is_some()).await;
    frame(&mut a);
    let hover = a
        .screen()
        .regions()
        .into_iter()
        .find(|(r, _)| *r == Region::Hover);
    let (_, area) = hover.expect("the hover shows");
    let mouse = |kind, (x, y): (u16, u16)| MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    };
    a.on_mouse(mouse(
        MouseEventKind::Down(MouseButton::Left),
        (area.x, area.y),
    ));
    a.on_mouse(mouse(
        MouseEventKind::Drag(MouseButton::Left),
        (area.x + 10, area.y),
    ));
    a.on_mouse(mouse(
        MouseEventKind::Up(MouseButton::Left),
        (area.x + 10, area.y),
    ));
    a.tick();
    assert_eq!(
        a.clip(),
        Some("plain words"),
        "the text of the hover, not the source of the note"
    );
    let _ = fs::remove_dir_all(&p.dir);
}

/// An answer of the agent with a grid table.
const GRID: &str = "The keys:\n\n+------+------+\n|Key   |Pane  |\n+======+======+\n|g d   |code  |\n+------+------+\n";

/// A code file with a simple table in a comment of documentation.
const TABLE: &str =
    "/// The keys:\n///\n/// Key   Pane\n/// ----- ------\n/// g d   code\n///\npub struct Keys;\n";

// NOTE-46, FILES-125: an answer of the agent with a grid table shows with solid borders in the
// transcript, and a simple table in a `///` comment of `src/a.rs` shows with solid borders in read
// mode.
#[tokio::test]
async fn a_table_renders_in_the_transcript_and_in_a_comment() {
    let p = Mock::new("comments-table", json!({}));
    let mut cfg = p.config_with("");
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_REPLY".into(), GRID.into());
    let mut a = App::new(cfg).unwrap();
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "the keys");
    key(&mut a, KeyCode::Enter);
    let key = CHAT_KEY;
    until(&mut a, "the answer of the agent with the grid table", |a| {
        query::agent(a).threads().get(key).is_some_and(|t| {
            t.busy.is_none()
                && t.items
                    .iter()
                    .any(|i| matches!(i, app::Item::Agent(s) if s.contains("+===")))
        })
    })
    .await;
    let (rows, _) = frame(&mut a);
    let top = rows
        .iter()
        .position(|r| r.contains("┌─────┬──────┐"))
        .unwrap_or_else(|| panic!("the grid table in the transcript: {rows:#?}"));
    assert!(
        rows[top + 1].contains("│ Key │ Pane │")
            && rows[top + 3].contains("│ g d │ code │")
            && rows[top + 4].contains("└─────┴──────┘"),
        "{rows:#?}"
    );
    drop(a);
    let lines: Vec<&str> = TABLE.lines().collect();
    let doc: Vec<u32> = (0..6)
        .flat_map(|i| [u32::from(i > 0), 0, lines[i].len() as u32, 5, 2])
        .collect();
    let script = json!({"tokens": [{"file": "src/a.rs", "data": doc}], "log": p.dir.join("log")});
    fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    fs::write(p.root.join("src/a.rs"), TABLE).unwrap();
    let mut a = ready(&p, "").await;
    a.open_file(p.root.join("src/a.rs"));
    shows(&mut a, &p.root, "src/a.rs").await;
    until(&mut a, "the comments of src/a.rs", |a| {
        query::docs(a)
            .writer()
            .document()
            .is_some_and(|d| !d.kept().comments().0.is_empty())
    })
    .await;
    let (rows, _) = frame(&mut a);
    let top = rows
        .iter()
        .position(|r| r.contains("│ ┌"))
        .unwrap_or_else(|| panic!("the table in the comment: {rows:#?}"));
    assert!(
        rows[top..]
            .iter()
            .any(|r| r.contains("│ g d") && r.contains("│ code"))
            && rows[top..].iter().any(|r| r.contains("│ └")),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|r| !r.contains("/// -----")), "{rows:#?}");
    let _ = fs::remove_dir_all(&p.dir);
}
