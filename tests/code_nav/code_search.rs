//! The searches of code (docs/zendo/panes/code-search.md) and the occurrences of a name
//! (docs/zendo/panes/code-occurrences.md), against the mock language server: the uses, the calls
//! and the symbols of the project in the Symbols tab of the find panel, and the backgrounds of the
//! occurrences of the name under the cursor.
use crate::common;
use crate::common::docs_mode;
use common::lsp::{Mock, click_on, location, mock, read_cursor, ready, uri};
use common::{draw, key, typ, until, until_mut};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo::core::app::code_nav::{hover, occurrences as code_nav_occurrences};
use zendo::core::app::overlays::Overlay;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, info, jumps, lsp as app_lsp, wake};
use zendo::core::codenav::LspCmd;
use zendo::core::shared::find_mode::FindMode;
use zendo::core::shared::lsp::client;
use zendo::core::shared::lsp::shows::Shows;
use zendo::core::shared::theme::Theme;
use zendo::core::{app, codenav, ui};
use zendo::docs::delta;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;

/// The selection color of the theme `t`, or its dim form, as the theme mixes it.
fn selection_bg(t: &Theme, dim: bool) -> Color {
    let shade = if dim {
        ui::SELECTION_DIM
    } else {
        ui::SELECTION
    };
    delta::mix(t.bg, t.acc2, shade)
}

/// NAV-28: the background of an occurrence of the name under the cursor: the selection color where
/// the name is written, the dim selection color where it is read.
fn occurrence_bg(t: &Theme, write: bool) -> Color {
    selection_bg(t, !write)
}

/// `src/main.rs` of the searches: `Store` on line 4, `open` defined on line 8 and called on lines
/// 5 and 11.
const CALLS: &str = "mod store;\nuse store::Store;\n\nfn main() {\n    let _ = Store::new();\n    open();\n}\n\nfn open() {}\n\nfn other() {\n    open();\n}\n";

/// A repository with `src/main.rs` and `src/store.rs`, and a mock server with the answers
/// `answers` of the repository.
fn searches(name: &str, answers: impl Fn(&Path) -> Vec<Value>, extra: Value) -> Mock {
    let p = mock(name, |_| Vec::new());
    let mut script = json!({"answers": answers(&p.root), "log": p.dir.join("log")});
    script
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().cloned().unwrap_or_default());
    fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    fs::write(p.root.join("src/main.rs"), CALLS).unwrap();
    p
}

/// An item of the call hierarchy of the function `name` whose name is at the line `line` of
/// `src/main.rs`, from the char 3.
fn item(root: &Path, name: &str, line: u32) -> Value {
    let range = location(root, "src/main.rs", line, 3)["range"].clone();
    json!({"name": name, "kind": 12, "detail": format!("fn {name}()"), "uri": uri(&root.join("src/main.rs")), "range": range, "selectionRange": range})
}

/// A call from the function `from` at the line `line` of `src/main.rs`, at the char 4.
fn call_from(root: &Path, from: &str, at: u32, line: u32) -> Value {
    json!({"from": item(root, from, at), "fromRanges": [location(root, "src/main.rs", line, 4)["range"]]})
}

/// The answers of the uses of `Store`, of the item of `open` and of its two callers, and of the
/// next level: the two callers of `main`.
fn uses_and_calls(root: &Path) -> Vec<Value> {
    let uses = json!([
        location(root, "src/main.rs", 4, 12),
        location(root, "src/store.rs", 6, 11),
        location(root, "src/store.rs", 10, 8)
    ]);
    vec![
        json!({"method": "textDocument/references", "file": "src/main.rs", "line": 4, "character": 14, "result": uses}),
        json!({"method": "textDocument/prepareCallHierarchy", "file": "src/main.rs", "line": 8, "character": 4, "result": [item(root, "open", 8)]}),
        json!({"method": "callHierarchy/incomingCalls", "item": "open", "result": [call_from(root, "main", 3, 5), call_from(root, "other", 10, 11)]}),
        json!({"method": "callHierarchy/incomingCalls", "item": "main", "result": [call_from(root, "start", 1, 1), call_from(root, "run", 2, 2)]}),
    ]
}

fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.on_key(KeyEvent::new(code, modifiers));
    a.tick();
}

/// The keys `g` and then `second`, a sequence of the pane `code`.
fn g(a: &mut App, second: char) {
    key(a, KeyCode::Char('g'));
    let shift = if second.is_uppercase() {
        KeyModifiers::SHIFT
    } else {
        KeyModifiers::NONE
    };
    press(a, KeyCode::Char(second), shift);
}

/// The find panel shows its Symbols tab.
fn symbols_tab(a: &App) -> bool {
    query::overlays(a).has(Overlay::Find) && query::docs(a).find_view().mode == FindMode::Symbols
}

/// The rows of the Symbols tab: the name and the place of each.
fn rows(a: &App) -> Vec<(String, String, usize)> {
    let tab = query::docs(a)
        .find_view()
        .tab
        .map(|t| t.rows.to_vec())
        .unwrap_or_default();
    tab.into_iter()
        .map(|r| {
            (
                r.name,
                r.place
                    .path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
                r.place.line,
            )
        })
        .collect()
}

/// The file of the preview of the find panel, and the line that its rows are rendered around.
fn find_preview(a: &App) -> Option<(PathBuf, usize)> {
    let preview = query::docs(a).find_view().preview?;
    Some((preview.note.path.clone(), preview.rows?.1))
}

/// The preview of the find panel shows the place of the selected row: its file around its line.
async fn previews(a: &mut App) {
    let wanted = |a: &App| {
        let find = query::docs(a).find_view();
        find.rows
            .get(find.sel)
            .map(|i| (i.path.to_path_buf(), i.snippets[0].line))
    };
    let shown = |a: &App| find_preview(a);
    until(a, "the preview of the selected result", |a| {
        wanted(a).is_some() && shown(a) == wanted(a)
    })
    .await;
}

/// The cell under the char `at` of the first row of a frame of 160 by 30 that shows `text`.
fn cell_of(a: &mut App, text: &str, at: usize) -> (u16, u16) {
    let rows = draw(a, 160, 30);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        (rows[y][..rows[y].find(text).unwrap()].chars().count() + at) as u16,
        y as u16,
    )
}

fn click(a: &mut App, (x, y): (u16, u16)) {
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
    a.tick();
}

// NAV-29, NAV-30: the acceptance test of code-search.md. `g r` on `Store` shows its three uses in
// the Symbols tab, each with its preview; after the panel closes, `g c` on `open` shows its two
// callers, and `enter` opens the first; the panel of `global.find` has its four modes and no
// Symbols tab.
#[tokio::test]
async fn the_uses_of_a_name_open_in_the_symbols_tab() {
    let p = searches("uses", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    the_uses_of_store_show_with_their_previews(&mut a).await;
    the_first_caller_of_open_opens(&mut a).await;
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert!(query::overlays(&a).has(Overlay::Find) && query::docs(&a).find_view().tab.is_none());
    let modes = draw(&mut a, 160, 30)
        .into_iter()
        .find(|r| r.contains("Notes"))
        .unwrap_or_default();
    assert!(
        modes.contains("Docs")
            && modes.contains("Code")
            && modes.contains("All")
            && !modes.contains("Symbols"),
        "{modes}"
    );
}

/// `g r` on `Store` shows its three uses in the Symbols tab, each with its preview; `esc` closes
/// the panel.
async fn the_uses_of_store_show_with_their_previews(a: &mut App) {
    g(a, 'r');
    until(a, "the Symbols tab", symbols_tab).await;
    assert_eq!(
        rows(a),
        [
            ("Store".into(), "main.rs".into(), 4),
            ("Store".into(), "store.rs".into(), 6),
            ("Store".into(), "store.rs".into(), 10)
        ]
    );
    let screen = draw(a, 160, 30).join("\n");
    assert!(
        screen.contains("uses of Store")
            && screen.contains("Symbols 3")
            && screen.contains("src/store.rs:11"),
        "{screen}"
    );
    for _ in 0..3 {
        previews(a).await;
        key(a, KeyCode::Down);
    }
    let screen = draw(a, 160, 30).join("\n");
    assert!(
        screen.contains("pub fn new() -> Store {"),
        "the preview shows the place in its file: {screen}"
    );
    key(a, KeyCode::Esc);
    assert!(!query::overlays(a).has(Overlay::Find));
}

/// `g c` on `open` shows its two callers, and `enter` opens the first.
async fn the_first_caller_of_open_opens(a: &mut App) {
    click_on(a, "fn open", 4, KeyModifiers::NONE);
    g(a, 'c');
    until(a, "the Symbols tab", symbols_tab).await;
    assert_eq!(
        rows(a),
        [
            ("main".into(), "main.rs".into(), 5),
            ("other".into(), "main.rs".into(), 11)
        ]
    );
    let screen = draw(a, 160, 30).join("\n");
    assert!(
        screen.contains("callers of open")
            && screen.contains("F  main  fn main()")
            && screen.contains("src/main.rs:6"),
        "{screen}"
    );
    previews(a).await;
    key(a, KeyCode::Down);
    previews(a).await;
    key(a, KeyCode::Up);
    key(a, KeyCode::Enter);
    a.tick();
    assert!(
        !query::overlays(a).has(Overlay::Find),
        "enter closed the panel"
    );
    until(a, "the landing on the line 6", |a| {
        jumps::landing(a) == Some(6)
    })
    .await;
    assert_eq!(read_cursor(a), (5, 4), "the first call, in `main`");
}

// NAV-29, NAV-37: the acceptance test of code-search.md. `g s` opens the Symbols tab with a query;
// `sto` finds `Store` of the project, and `[deps]` adds `String` of `std`.
#[tokio::test]
async fn the_symbols_tab_finds_a_struct_and_the_dependencies_on_demand() {
    let store = |root: &Path| json!({"name": "Store", "kind": 23, "containerName": "a::store", "location": location(root, "src/store.rs", 6, 11)});
    let string = |root: &Path| json!({"name": "String", "kind": 23, "containerName": "std::string", "location": location(root, "std/string.rs", 3, 11)});
    let answers = |root: &Path| {
        vec![
            json!({"method": "workspace/symbol", "query": "sto", "scope": "workspace", "result": [store(root)]}),
            json!({"method": "workspace/symbol", "query": "sto", "scope": "workspaceAndDependencies", "result": [store(root), string(root)]}),
        ]
    };
    let p = searches("symbols", answers, json!({}));
    let mut a = ready(&p, "").await;
    g(&mut a, 's');
    assert!(symbols_tab(&a), "the tab opens at once");
    assert!(draw(&mut a, 160, 30).join("\n").contains("[deps]"));
    typ(&mut a, "sto");
    until(&mut a, "one row", |a| rows(a).len() == 1).await;
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(
        screen.contains("S  Store  a::store") && !screen.contains("std::string"),
        "{screen}"
    );
    let deps = cell_of(&mut a, "[deps]", 1);
    click(&mut a, deps);
    until(&mut a, "two rows", |a| rows(a).len() == 2).await;
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(
        screen.contains("S  Store") && screen.contains("S  String  std::string"),
        "{screen}"
    );
    let asked = p
        .log()
        .into_iter()
        .filter(|m| m["method"] == "workspace/symbol" && m["params"]["query"] == "sto")
        .map(|m| m["params"]["searchScope"].clone())
        .collect::<Vec<_>>();
    assert_eq!(
        asked,
        [json!("workspace"), json!("workspaceAndDependencies")]
    );
}

// NAV-33, NAV-36: `g c` on the function where a call opened shows the next level of the calls,
// from the item of that function; the place of the call opened as a move of the history, so the
// way back leads to `open` again.
#[tokio::test]
async fn the_calls_go_one_level_at_a_time() {
    let p = searches("levels", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "fn open", 4, KeyModifiers::NONE);
    g(&mut a, 'c');
    until(&mut a, "the Symbols tab", symbols_tab).await;
    key(&mut a, KeyCode::Enter);
    a.tick();
    until(&mut a, "the landing on the line 6", |a| {
        jumps::landing(a) == Some(6)
    })
    .await;
    let prepared = |p: &Mock| {
        p.log()
            .iter()
            .filter(|m| m["method"] == "textDocument/prepareCallHierarchy")
            .count()
    };
    assert_eq!(prepared(&p), 1);
    g(&mut a, 'c');
    until(&mut a, "the Symbols tab", symbols_tab).await;
    assert_eq!(
        rows(&a),
        [
            ("start".into(), "main.rs".into(), 1),
            ("run".into(), "main.rs".into(), 2)
        ],
        "the callers of `main`"
    );
    assert!(draw(&mut a, 160, 30).join("\n").contains("callers of main"));
    assert_eq!(
        prepared(&p),
        1,
        "the next level asks with the item of `main`"
    );
    key(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    cursor_comes(&mut a, (8, 4)).await;
}

// NAV-33: after an edit of the file where a call opened, `g c` asks the name under the cursor
// again, not the next level.
#[tokio::test]
async fn an_edit_ends_the_place_of_a_call() {
    let p = searches("level-edit", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "fn open", 4, KeyModifiers::NONE);
    g(&mut a, 'c');
    until(&mut a, "the Symbols tab", symbols_tab).await;
    key(&mut a, KeyCode::Enter);
    a.tick();
    until(&mut a, "the landing on the line 6", |a| {
        jumps::landing(a) == Some(6)
    })
    .await;
    press(&mut a, KeyCode::Char('i'), KeyModifiers::NONE);
    typ(&mut a, "z");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    draw(&mut a, 160, 30);
    assert_eq!(read_cursor(&mut a).0, 5, "still on the line of the call");
    let prepared = |p: &Mock| {
        p.log()
            .iter()
            .filter(|m| m["method"] == "textDocument/prepareCallHierarchy")
            .count()
    };
    g(&mut a, 'c');
    until(&mut a, "the second prepare of the call hierarchy", |_| {
        prepared(&p) == 2
    })
    .await;
    assert!(
        !p.log()
            .iter()
            .any(|m| m["method"] == "callHierarchy/incomingCalls"
                && m["params"]["item"]["name"] == "main"),
        "no next level"
    );
}

/// Wait until the read cursor is at `want`, at most `WITHIN`.
async fn cursor_comes(a: &mut App, want: (usize, usize)) {
    until_mut(a, &format!("the read cursor at {want:?}"), |a| {
        let there = read_cursor(a) == want;
        if !there {
            a.tick();
        }
        there
    })
    .await;
}

/// The screen of 120 by 30 as cells.
fn frame(a: &mut App) -> Buffer {
    let mut term = ratatui::Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    term.backend().buffer().clone()
}

/// The row of the frame that shows `text`, and the cell of its first char.
fn place_of(buf: &Buffer, text: &str) -> (u16, u16) {
    let rows: Vec<String> = (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect()
        })
        .collect();
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        rows[y][..rows[y].find(text).unwrap()].chars().count() as u16,
        y as u16,
    )
}

/// The rows of the frame as text.
fn texts(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect()
        })
        .collect()
}

const OCCURRENCES: &str = "fn main() {\n    let x = 1; x += 2; f(x);\n}\n";

/// A mock that gives the three occurrences of `x` on line 1 of `src/main.rs`, the second as a write,
/// for each `x` of the line.
fn occurrences(name: &str, extra: Value) -> Mock {
    let range = |from: u32| json!({"start": {"line": 1, "character": from}, "end": {"line": 1, "character": from + 1}});
    let result = json!([{"range": range(8), "kind": 3}, {"range": range(15), "kind": 3}, {"range": range(25), "kind": 2}]);
    let p = searches(
        name,
        move |_| {
            vec![
                json!({"method": "textDocument/documentHighlight", "file": "src/main.rs", "line": 1, "result": result.clone()}),
            ]
        },
        extra,
    );
    fs::write(p.root.join("src/main.rs"), OCCURRENCES).unwrap();
    p
}

// NAV-28: the acceptance test of code-occurrences.md. The cursor rests on the first `x` for
// 300 ms: the second `x`, a write, has the selection color, the third, a read, the dim selection
// color, and the text stays; a move of the cursor off the name takes the backgrounds away.
#[tokio::test]
async fn the_occurrences_of_a_name_have_a_background() {
    let p = occurrences("occurrences", json!({}));
    let mut a = ready(&p, "").await;
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    let before = texts(&frame(&mut a));
    let due = wake::timers(&a)
        .into_iter()
        .find(|(name, _)| *name == "occurrences")
        .and_then(|(_, at)| at);
    assert_eq!(
        due,
        Some(a.now().instant + Duration::from_millis(300)),
        "the rest has a wake 300 ms after the move"
    );
    a.pass(Duration::from_millis(300));
    until(&mut a, "the occurrences", |a| {
        code_nav_occurrences::shows(a)
    })
    .await;
    let buf = frame(&mut a);
    let t = *info::theme(&a);
    let (x0, y) = place_of(&buf, "let x = 1; x += 2; f(x);");
    let bg = |dx: u16| buf[(x0 + dx, y)].bg;
    assert_eq!(
        bg(11),
        occurrence_bg(&t, true),
        "the second `x` is written: the selection color"
    );
    assert_eq!(
        bg(21),
        occurrence_bg(&t, false),
        "the third `x` is read: the dim selection color"
    );
    assert_ne!(occurrence_bg(&t, true), occurrence_bg(&t, false));
    for dx in [4, 10, 12, 18, 19, 20, 22] {
        assert!(
            ![occurrence_bg(&t, true), occurrence_bg(&t, false)].contains(&bg(dx)),
            "the cell {dx} has no background of an occurrence"
        );
    }
    assert_eq!(texts(&buf), before, "the text is the same");
    click_on(&mut a, "let x", 1, KeyModifiers::NONE);
    assert!(!code_nav_occurrences::shows(&a), "the cursor left the name");
}

// NAV-31, NAV-35: while the server reads the code, the rest of the cursor on a name asks nothing
// and shows nothing, and the Symbols tab says that the server reads the code.
#[tokio::test]
async fn while_the_server_reads_the_code_no_occurrence_shows_and_the_tab_says_so() {
    let p = occurrences(
        "reading",
        json!({"progress": [{"title": "Indexing", "percents": [42], "end": false}]}),
    );
    let lsp = format!(
        "[lsp.rust]\ncommand = {}\non = [{}]\n",
        p.command(),
        json!(p.root)
    );
    let mut a = App::new(p.config_with(&lsp)).unwrap();
    // The clock moves only by the test, from before the handshake: a stall of the machine between
    // the handshake and the first progress does not end the wait for the first indexing (NAV-40).
    a.freeze();
    until(&mut a, "the server reads", |a| {
        matches!(app_lsp::shows(a), Some(Shows::Reading { .. }))
    })
    .await;
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    a.tick();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    assert!(
        wake::timers(&a)
            .into_iter()
            .all(|(name, at)| name != "occurrences" || at.is_none()),
        "no wake while it reads"
    );
    // The one step after the time of the rest asks nothing of the server.
    let now = a.now();
    let at = app::At {
        instant: now.instant + Duration::from_millis(400),
        local: now.local,
    };
    let asks = a
        .commands_of(app::Msg::Tick, at)
        .into_iter()
        .filter(|cmd| {
            matches!(
                cmd,
                app::Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(
                    _,
                    client::Cmd::Ask {
                        kind: client::Kind::Highlights,
                        ..
                    }
                )))
            )
        })
        .count();
    assert_eq!(asks, 0, "nothing is asked");
    assert!(
        !p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/documentHighlight"),
        "nothing went"
    );
    assert!(!code_nav_occurrences::shows(&a));
    g(&mut a, 's');
    assert!(symbols_tab(&a));
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("rust-analyzer reads the code"), "{screen}");
}

// NAV-34: `tab` in the Symbols tab goes to the modes that search the text and back; the tab stays
// until the panel closes.
#[tokio::test]
async fn tab_leaves_the_symbols_tab_and_comes_back() {
    let p = searches("tab", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    g(&mut a, 'r');
    until(&mut a, "the Symbols tab", symbols_tab).await;
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(query::docs(&a).find_view().mode, FindMode::All);
    press(&mut a, KeyCode::BackTab, KeyModifiers::SHIFT);
    assert!(symbols_tab(&a) && rows(&a).len() == 3, "back with its rows");
    key(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert_eq!(query::docs(&a).find_view().mode, FindMode::Docs);
    for _ in 0..4 {
        press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
        assert_ne!(
            query::docs(&a).find_view().mode,
            FindMode::Symbols,
            "the tab went with the panel"
        );
    }
}

// NAV-28: in write mode the occurrences have their backgrounds too, and an edit takes them away.
#[tokio::test]
async fn the_occurrences_show_in_write_mode_and_go_with_an_edit() {
    let p = occurrences("write", json!({}));
    let mut a = ready(&p, "").await;
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('i'), KeyModifiers::NONE);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    a.pass(Duration::from_millis(300));
    until(&mut a, "the occurrences", |a| {
        code_nav_occurrences::shows(a)
    })
    .await;
    let buf = frame(&mut a);
    let t = *info::theme(&a);
    let (x0, y) = place_of(&buf, "let x = 1; x += 2; f(x);");
    assert_eq!(
        (buf[(x0 + 11, y)].bg, buf[(x0 + 21, y)].bg),
        (occurrence_bg(&t, true), occurrence_bg(&t, false))
    );
    press(&mut a, KeyCode::Char('y'), KeyModifiers::NONE);
    assert!(!code_nav_occurrences::shows(&a), "the text changed");
}

// NAV-28: a selection keeps its color over an occurrence, in read mode and in write mode: the
// cursor rests on the second `x` at the start of a selection that holds the third, a read.
#[tokio::test]
async fn a_selection_keeps_its_color_over_an_occurrence() {
    for write in [false, true] {
        let p = occurrences(
            if write {
                "selected-write"
            } else {
                "selected-read"
            },
            json!({}),
        );
        let mut a = ready(&p, "").await;
        a.freeze();
        click_on(&mut a, "f(x);", 3, KeyModifiers::NONE);
        if write {
            press(&mut a, KeyCode::Char('i'), KeyModifiers::NONE);
        }
        for _ in 0..11 {
            press(&mut a, KeyCode::Left, KeyModifiers::SHIFT);
        }
        a.pass(Duration::from_millis(300));
        until(&mut a, "the occurrences", |a| {
            code_nav_occurrences::shows(a)
        })
        .await;
        let buf = frame(&mut a);
        let t = *info::theme(&a);
        let (x0, y) = place_of(&buf, "let x = 1; x += 2; f(x);");
        assert_eq!(
            buf[(x0 + 4, y)].bg,
            occurrence_bg(&t, true),
            "the first `x`, a write outside the selection (write mode {write})"
        );
        assert_eq!(
            buf[(x0 + 21, y)].bg,
            selection_bg(&t, false),
            "the selection over the third `x` (write mode {write})"
        );
    }
}

// NAV-28: an overlay over the note pane takes the backgrounds of the occurrences away.
#[tokio::test]
async fn an_overlay_takes_the_occurrences_away() {
    let p = occurrences("overlay", json!({}));
    let mut a = ready(&p, "").await;
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    a.pass(Duration::from_millis(300));
    until(&mut a, "the occurrences", |a| {
        code_nav_occurrences::shows(a)
    })
    .await;
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert!(query::overlays(&a).has(Overlay::Find));
    assert!(
        !code_nav_occurrences::shows(&a),
        "the find panel stands over the code"
    );
}

// NAV-29: the request of the symbols of the project that waits is cancelled when the panel closes.
#[tokio::test]
async fn closing_the_panel_cancels_the_symbols_that_wait() {
    let p = searches(
        "symbols-close",
        |_| Vec::new(),
        json!({"hold": ["workspace/symbol"]}),
    );
    let mut a = ready(&p, "").await;
    g(&mut a, 's');
    typ(&mut a, "sto");
    let asked = p
        .logged("the search of the symbols for sto", |m| {
            m["method"] == "workspace/symbol" && m["params"]["query"] == "sto"
        })
        .await;
    let id = asked["id"].clone();
    let cancel_of = move |m: &Value| m["method"] == "$/cancelRequest" && m["params"]["id"] == id;
    assert!(
        !p.log().iter().any(&cancel_of),
        "the request of `sto` waits"
    );
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert!(!query::overlays(&a).has(Overlay::Find));
    until(&mut a, "the cancel of the search of the symbols", |_| {
        p.log().iter().any(&cancel_of)
    })
    .await;
}

/// A mock whose first indexing ends at once and whose check begins at each change of a document
/// and does not end, with the definition of `Store`, its other occurrence on line 1, and a hover.
fn checks(name: &str) -> Mock {
    let range = |line: u32, from: u32| json!({"start": {"line": line, "character": from}, "end": {"line": line, "character": from + 5}});
    let answers = move |root: &Path| {
        vec![
            json!({"method": "textDocument/definition", "file": "src/main.rs", "line": 4, "character": 14, "result": location(root, "src/store.rs", 6, 11)}),
            json!({"method": "textDocument/documentHighlight", "file": "src/main.rs", "line": 4, "result": [{"range": range(4, 12), "kind": 2}, {"range": range(1, 11), "kind": 2}]}),
        ]
    };
    let progress = json!([{"title": "Indexing", "percents": [42], "end": true}]);
    searches(
        name,
        answers,
        json!({"progress": progress, "on_change": [{"title": "cargo check", "percents": [5]}], "hover": "```rust\npub struct Store\n```"}),
    )
}

/// The tab row shows the check of the server at its 5 % (NAV-4): the first indexing showed 42 %.
fn checking(a: &App) -> bool {
    matches!(
        app_lsp::shows(a),
        Some(Shows::Reading {
            percent: Some(5),
            ..
        })
    )
}

// NAV-40: after the first indexing, a check that the server runs after a change holds nothing
// back: the occurrences and the hover are asked and show, the Symbols tab does not say that the
// server reads the code, and `g d` opens the definition with no word of a wait in the flash line.
// The tab row still shows the check (NAV-4).
#[tokio::test]
async fn a_check_after_the_first_indexing_holds_no_request_back() {
    let p = checks("check");
    let lsp = format!(
        "[lsp.rust]\ncommand = {}\non = [{}]\n",
        p.command(),
        json!(p.root)
    );
    let mut a = App::new(p.config_with(&lsp)).unwrap();
    // The clock moves only by the test: the end of the first indexing comes when the test says.
    a.freeze();
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    let indexing = |a: &App| app_lsp::indexing(a, None);
    until(&mut a, "the works of the first indexing end", |a| {
        app_lsp::shows(a).is_none() && indexing(a).is_some()
    })
    .await;
    let now = a.now().instant;
    let settled = query::codenav(&a)
        .wake_at(now)
        .expect("the end of the first indexing has a time");
    a.pass(settled.saturating_duration_since(now));
    a.tick();
    assert_eq!(indexing(&a), None, "the first indexing is over");
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "// ");
    key(&mut a, KeyCode::Esc);
    until(&mut a, "the check of the server", checking).await;
    assert!(
        matches!(app_lsp::shows(&a), Some(Shows::Reading { .. })) && indexing(&a).is_none(),
        "the tab row shows the check, which is no first indexing"
    );
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    a.pass(Duration::from_millis(300));
    until(&mut a, "the occurrences during the check", |a| {
        code_nav_occurrences::shows(a)
    })
    .await;
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
    a.pass(Duration::from_millis(500));
    until(&mut a, "the hover during the check", |a| {
        hover::shown(a).is_some()
    })
    .await;
    key(&mut a, KeyCode::Esc);
    g(&mut a, 's');
    assert!(symbols_tab(&a));
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(!screen.contains("reads the code"), "{screen}");
    key(&mut a, KeyCode::Esc);
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    g(&mut a, 'd');
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(!flash.contains("reads the code"), "{flash}");
    until(&mut a, "the definition during the check", |a| {
        query::docs(a).library_view().current == Some(&query::cfg(a).root.join("src/store.rs"))
            && query::docs(a).library_view().opening.is_none()
    })
    .await;
    assert!(checking(&a), "the check goes on");
}
