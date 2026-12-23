//! The highlight of code is decoration in the cache of the view (DOC-3, DOC-6, TICKET-9): the
//! geometry of a document does not need it, a command makes it away from the loop of the UI
//! (ASYNC-4), and the view shows plain code until it comes.
use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::Modifier;
use std::path::PathBuf;
use std::{fs, iter};
use zendo::core::agent::transcript;
use zendo::core::app::query;
use zendo::core::app::{Cmd, Focus, Msg, ViewMsg, fit, info};
use zendo::core::docs::editor;
use zendo::core::docs::editor::Mode;
use zendo::core::shared::agent as zendo_agent;
use zendo::core::{agent as core_agent, app as core_app};
use zendo::runtime::platform::{Driver as App, clock};
use zendo::text::decor::Decor;
use zendo::text::{decor, highlight};

const CODE: &str = "src/long.rs";
const NOTE: &str = "docs/notes/2026-11-20-fences.md";

/// A file of `n` lines of rust: functions with comments and strings, and a comment of many lines.
fn long_rust(n: usize) -> String {
    let function = |i: usize| {
        format!(
            "/// The function {i}.\nfn f{i}() -> &'static str {{\n    let s = \"a /* string\"; // a note\n    /* a comment\n       of two lines */ s\n}}\n"
        )
    };
    (0..n.div_ceil(6))
        .map(function)
        .collect::<String>()
        .lines()
        .take(n)
        .map(|l| format!("{l}\n"))
        .collect()
}

/// A note with front matter and fences of several languages, one of them longer than a block.
fn fences() -> String {
    let long: String = (0..90)
        .map(|i| {
            if i == 40 {
                "/* a comment\n".to_string()
            } else if i == 60 {
                "*/ let z = 1;\n".to_string()
            } else {
                format!("let x{i} = \"s\"; // n\n")
            }
        })
        .collect();
    format!(
        "---\ntitle: fences\ndescription: \"a long line of front matter that goes on past the width of the column\"\n---\n# Fences\n\nProse.\n\n```rust\nfn main() {{ let s = \"x\"; }}\n```\n\n```python\ndef f(x):\n    return x  # a note\n```\n\n```rust\n{long}```\n\nThe end.\n"
    )
}

/// The app of a repository with `path` holding `body`, open in read mode on a screen of 100 by 50.
fn opened(name: &str, path: &str, body: &str) -> (PathBuf, App) {
    let root = repo(name, &[(path, body)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 50,
    });
    a.open_file(root.join(path));
    a.tick();
    a.focus_on(Focus::Note);
    (root, a)
}

/// The cells of a draw of the view alone, with the cache of the view `decor`.
fn cells(a: &App, decor: &Decor) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(100, 50)).unwrap();
    term.draw(|f| drop(fit::draw(a, f, clock::now(), decor)))
        .unwrap();
    term.backend().buffer().clone()
}

/// The text of each row of `buf`.
fn text(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect()
        })
        .collect()
}

/// The geometry of a document: its rows, the start of each row, and its rows and words in all.
type Geometry = (Vec<String>, Vec<Option<(usize, usize)>>, (usize, usize));

/// The geometry of the open document in the model.
fn geometry(a: &App) -> Geometry {
    let seen = query::docs(a).writer().seen(editor::Pass::Front);
    let d = if seen.mode() == Mode::Write {
        seen.written_document()
    } else {
        seen.document()
    };
    let d = d.expect("the model keeps the rows");
    (d.kept().text(), d.kept().starts(), d.kept().totals())
}

/// A key: its draw, after which the runtime did the commands, also the highlight of the window.
fn key_drawn(a: &mut App, code: KeyCode) {
    key(a, code);
    draw(a, 100, 50);
}

// DOC-3, MODEL-7: the highlight moves nothing: the rows of the screen of a note with fences and
// front matter and of a code file have the same text with the highlight in the cache and without
// it, and the geometry of the model is the same before the highlight comes and after, in read mode
// and in write mode, at the top, after a page and at the end.
#[test]
fn the_highlight_moves_nothing() {
    for (path, body) in [(NOTE, fences()), (CODE, long_rust(3_000))] {
        let (root, mut a) = opened("decor-moves-nothing", path, &body);
        for code in [
            KeyCode::Home,
            KeyCode::PageDown,
            KeyCode::Char('G'),
            KeyCode::Home,
            KeyCode::Char('i'),
            KeyCode::PageDown,
        ] {
            key(&mut a, code);
            let before = geometry(&a);
            let plain = cells(&a, Decor::none());
            draw(&mut a, 100, 50);
            assert_eq!(
                geometry(&a),
                before,
                "{path} after {code:?}: the highlight changes no row of the model"
            );
            let lit = cells(&a, &a.decor().lock().unwrap());
            assert_eq!(
                text(&lit),
                text(&plain),
                "{path} after {code:?}: the same rows with the highlight and without it"
            );
            assert_ne!(
                lit, plain,
                "{path} after {code:?}: the highlight colors the code"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }
}

// DOC-6, VIEW-7: while the highlight of the code is not in the cache, the view shows the code plain:
// a code file opens with no kind of code on the screen, and after the answer of the command the
// comments are in their color, with the same rows.
#[test]
fn the_code_is_plain_until_its_highlight_comes() {
    let (root, mut a) = opened("decor-plain-first", CODE, &long_rust(600));
    let italic = |buf: &Buffer| {
        buf.content()
            .iter()
            .filter(|c| c.modifier.contains(Modifier::ITALIC))
            .count()
    };
    let plain = cells(&a, &a.decor().lock().unwrap());
    assert_eq!(
        italic(&plain),
        0,
        "no comment has its color before the answer"
    );
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert!(
        frame.iter().any(|c| matches!(c, Cmd::Highlight(_))),
        "the frame asks for the highlight: {frame:?}"
    );
    a.perform_now(frame);
    let lit = cells(&a, &a.decor().lock().unwrap());
    assert!(
        italic(&lit) > 10,
        "the comments have their color after the answer"
    );
    assert_eq!(text(&lit), text(&plain), "the same rows");
    let _ = fs::remove_dir_all(&root);
}

// ASYNC-4, DOC-3, BUDGET-1 (R2C-11): a heavy calculation is a command: the open of a code file of
// 5,000 lines highlights no line, and no key of read mode or write mode (a page, a jump to the end,
// a typed key) highlights a line in `update` or in the draw; the frame after each asks the runtime
// for the highlight of its window, which the command makes.
#[test]
fn a_heavy_calculation_is_a_command() {
    let parsed = highlight::parsed();
    let (root, mut a) = opened("decor-heavy-command", CODE, &long_rust(5_000));
    assert_eq!(highlight::parsed(), parsed, "the open highlights no line");
    for code in [
        KeyCode::PageDown,
        KeyCode::Char('G'),
        KeyCode::Char('i'),
        KeyCode::Char('{'),
        KeyCode::Up,
    ] {
        let (parsed, now) = (highlight::parsed(), clock::now());
        let mut cmds = a.commands_of(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), now);
        let frame = a.commands_of(Msg::Frame, now);
        assert!(
            frame.iter().any(|c| matches!(c, Cmd::Highlight(_))),
            "{code:?}: the frame asks for the highlight"
        );
        let _ = cells(&a, &a.decor().lock().unwrap());
        assert_eq!(
            highlight::parsed(),
            parsed,
            "{code:?}: the loop highlights no line"
        );
        cmds.extend(frame);
        a.perform_now(cmds);
        let moved = matches!(
            code,
            KeyCode::PageDown | KeyCode::Char('G') | KeyCode::Char('{')
        );
        assert!(
            highlight::parsed() > parsed || !moved,
            "{code:?}: the command highlights the new window"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// DOC-3, TICKET-9: a key in a fence of a note highlights in the command the chunk of its line and
// no line of the other fences; the screen then has the colors of a whole render.
#[test]
fn a_key_in_a_fence_highlights_its_chunk() {
    let (root, mut a) = opened("decor-fence-key", NOTE, &fences());
    key_drawn(&mut a, KeyCode::Char('i'));
    for _ in 0..20 {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, 100, 50);
    let parsed = highlight::parsed();
    key_drawn(&mut a, KeyCode::Char('x'));
    let n = highlight::parsed() - parsed;
    assert!(
        (1..=decor::CHUNK).contains(&n),
        "the chunk of the line: {n}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, DOC-6: a key in code shows the last kinds of its chunk until the new ones come: at the
// draw after the key, before the answer of its command, each row of code that the key did not
// change has the cells that it had, and no chunk shows plain.
#[test]
fn a_key_in_code_keeps_the_kinds_of_its_chunk_until_the_new_ones_come() {
    let (root, mut a) = opened("decor-old-kinds", CODE, &long_rust(600));
    key_drawn(&mut a, KeyCode::Char('i'));
    key_drawn(&mut a, KeyCode::Down);
    let before = cells(&a, &a.decor().lock().unwrap());
    let now = clock::now();
    let mut cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('{'), KeyModifiers::NONE)),
        now,
    );
    cmds.extend(a.commands_of(Msg::Frame, now));
    assert!(
        cmds.iter().any(|c| matches!(c, Cmd::Highlight(_))),
        "the key asks for the new kinds"
    );
    let after = cells(&a, &a.decor().lock().unwrap());
    let (was, is) = (text(&before), text(&after));
    let same: Vec<u16> = (0..before.area.height)
        .filter(|y| was[*y as usize] == is[*y as usize])
        .collect();
    assert!(same.len() < was.len(), "the key changed a row");
    assert!(same.len() > 30, "the other rows stay: {}", same.len());
    let row = |buf: &Buffer, y: u16| {
        (0..buf.area.width)
            .map(|x| buf[(x, y)].clone())
            .collect::<Vec<_>>()
    };
    for y in same {
        assert_eq!(
            row(&after, y),
            row(&before, y),
            "the row {y} keeps its colors before the answer"
        );
    }
    a.perform_now(cmds);
    let lit = cells(&a, &a.decor().lock().unwrap());
    assert_eq!(text(&lit), is, "the same rows after the answer");
    let _ = fs::remove_dir_all(&root);
}

/// A rust file of `n` lines with a comment on every other line.
fn commented(n: usize) -> String {
    (0..n)
        .map(|i| {
            if i % 2 == 0 {
                format!("// a comment {i}\n")
            } else {
                format!("let x{i} = {i};\n")
            }
        })
        .collect()
}

// VIEW-7, DOC-6 (D24-4, D25-9): the last kinds of a line are of its document: another code file
// of the same language, before its own kinds come, shows no kind of the file before it, also on
// the lines that the two files share (here inside a raw string, there comments).
#[test]
fn another_file_shows_no_kinds_of_the_file_before() {
    let plain = format!("let s = r#\"\n{}\"#;\n", commented(300));
    let root = repo(
        "decor-other-file",
        &[(CODE, &commented(300)), ("src/b.rs", &plain)],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 50,
    });
    a.open_file(root.join(CODE));
    a.tick();
    draw(&mut a, 100, 50);
    let italic = |buf: &Buffer| {
        buf.content()
            .iter()
            .filter(|c| c.modifier.contains(Modifier::ITALIC))
            .count()
    };
    assert!(
        italic(&cells(&a, &a.decor().lock().unwrap())) > 20,
        "the comments of the first file have their color"
    );
    a.open_file(root.join("src/b.rs"));
    a.tick();
    assert_eq!(
        italic(&cells(&a, &a.decor().lock().unwrap())),
        0,
        "the second file shows no comment of the first before its answer"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7 (D24-6): a line inserted in code moves the lines below it, and each of them keeps its own
// colors until the new kinds come, not the ones of the line that was at its place.
#[test]
fn an_inserted_line_keeps_the_colors_of_each_line_below() {
    let (root, mut a) = opened("decor-inserted-line", CODE, &commented(600));
    key_drawn(&mut a, KeyCode::Char('i'));
    for _ in 0..10 {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, 100, 50);
    let before = cells(&a, &a.decor().lock().unwrap());
    let now = clock::now();
    let mut cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        now,
    );
    cmds.extend(a.commands_of(Msg::Frame, now));
    let after = cells(&a, &a.decor().lock().unwrap());
    let (was, is) = (text(&before), text(&after));
    // The text of a row after its line number.
    let tail = |row: &str| row.chars().skip(6).collect::<String>();
    let styles = |buf: &Buffer, y: usize| {
        (6..buf.area.width)
            .map(|x| buf[(x, y as u16)].style())
            .collect::<Vec<_>>()
    };
    let moved: Vec<usize> = (12..45)
        .filter(|y| tail(&was[*y]).contains("let x") || tail(&was[*y]).contains("comment"))
        .filter(|y| tail(&was[*y]) == tail(&is[y + 1]))
        .collect();
    assert!(
        moved.len() > 20,
        "the lines below moved down a row: {}",
        moved.len()
    );
    for y in moved {
        assert_eq!(
            styles(&after, y + 1),
            styles(&before, y),
            "the line of the row {y} keeps its colors on its new row"
        );
    }
    a.perform_now(cmds);
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, DOC-6 (B4C-2): the line that a key edits keeps the last kinds of its place until its
// new ones come: at the draw after the key, before the answer of its command, the comment of the
// edited line is still in its color.
#[test]
fn the_edited_line_keeps_its_colors_until_the_new_ones_come() {
    let (root, mut a) = opened("decor-edited-line", CODE, &commented(600));
    key_drawn(&mut a, KeyCode::Char('i'));
    let italic = |buf: &Buffer, y: usize| {
        (0..buf.area.width)
            .filter(|x| buf[(*x, y as u16)].modifier.contains(Modifier::ITALIC))
            .count()
    };
    let before = cells(&a, &a.decor().lock().unwrap());
    let y = text(&before)
        .iter()
        .position(|row| row.contains("// a comment 0"))
        .expect("the first line shows");
    assert!(
        italic(&before, y) > 10,
        "the comment has its color before the key"
    );
    let now = clock::now();
    let mut cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        now,
    );
    cmds.extend(a.commands_of(Msg::Frame, now));
    let after = cells(&a, &a.decor().lock().unwrap());
    assert!(
        text(&after)[y].contains("x// a comment 0"),
        "the key edited the line: {}",
        text(&after)[y]
    );
    assert!(
        italic(&after, y) > 10,
        "the edited line keeps its colors before the answer: {} cells",
        italic(&after, y)
    );
    a.perform_now(cmds);
    let lit = cells(&a, &a.decor().lock().unwrap());
    assert!(
        italic(&lit, y) > 10,
        "the edited line has its colors after the answer"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The cells of the rows of `buf` whose text has `part`, and the italic ones of them: the
/// comments of rust have the italic of their color.
fn italic_in(buf: &Buffer, part: &str) -> (usize, usize) {
    let rows = text(buf);
    let ys: Vec<u16> = (0..buf.area.height)
        .filter(|y| rows[*y as usize].contains(part))
        .collect();
    let italic = ys
        .iter()
        .flat_map(|y| (0..buf.area.width).map(move |x| (x, *y)))
        .filter(|at| buf[*at].modifier.contains(Modifier::ITALIC))
        .count();
    (ys.len(), italic)
}

// DOC-3, DOC-6, FLOAT-2 (B4C-4): while the float is open, the frame asks for the highlight of the
// float and of the document behind it: the code of a fence in the float and the code of the file
// behind it, which opened with the float before any draw, have their colors after the answer.
#[test]
fn the_code_of_the_float_and_behind_it_gets_its_colors() {
    let (root, mut a) = opened("decor-float", CODE, &commented(100));
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    a.on_paste(
        "```rust\n// the float comment one\nlet a = 1;\n// the float comment two\n```\n"
            .to_string(),
    );
    draw(&mut a, 100, 50);
    let buf = cells(&a, &a.decor().lock().unwrap());
    let (rows, italic) = italic_in(&buf, "the float comment");
    assert_eq!(rows, 2, "the float shows its fence");
    assert!(
        italic > 20,
        "the comments of the float have their color: {italic} cells"
    );
    // The float covers the file behind it but its first chars: the `/` of each comment.
    let left = buf
        .content()
        .iter()
        .enumerate()
        .filter(|(k, c)| (*k as u16 % buf.area.width) < 11 && c.symbol() == "/")
        .map(|(_, c)| c)
        .collect::<Vec<_>>();
    assert!(
        left.len() > 10,
        "the comments behind the float show their first char: {}",
        left.len()
    );
    let italic = left
        .iter()
        .filter(|c| c.modifier.contains(Modifier::ITALIC))
        .count();
    assert_eq!(
        italic,
        left.len(),
        "the comments behind the float have their color"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-3, DOC-6, FIND-3 (B4C-4): the frame asks for the highlight of the preview of the find panel:
// the code of the previewed file has its colors after the answer.
#[test]
fn the_code_of_the_find_preview_gets_its_colors() {
    let root = repo("decor-find-preview", &[(CODE, &commented(40))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 50,
    });
    a.on_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::ALT));
    typ(&mut a, "long");
    a.settle_find();
    // The tabs of the list: the notes, the docs, the code.
    key(&mut a, KeyCode::Tab);
    key(&mut a, KeyCode::Tab);
    a.settle_find();
    draw(&mut a, 100, 50);
    let (rows, italic) = italic_in(&cells(&a, &a.decor().lock().unwrap()), "// a comment");
    assert!(
        rows > 5,
        "the preview shows the file: {rows} rows\n{}",
        text(&cells(&a, &a.decor().lock().unwrap())).join("\n")
    );
    assert!(
        italic > 50,
        "the comments of the preview have their color: {italic} cells"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-3, VIEW-7 (B4C-4): the asks of a frame cover a screen above and below the window: after a
// move of a screen down from a settled frame, the code of the new window has its colors before the
// answer of the next frame.
#[test]
fn a_screen_down_shows_colored_code_before_a_new_answer() {
    let (root, mut a) = opened("decor-near", CODE, &commented(600));
    draw(&mut a, 100, 50);
    (0..92).for_each(|_| key(&mut a, KeyCode::Down));
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert!(
        frame.iter().any(|c| matches!(c, Cmd::Highlight(_))),
        "the frame asks: {frame:?}"
    );
    let buf = cells(&a, &a.decor().lock().unwrap());
    let rows = text(&buf);
    assert!(
        rows.iter().any(|r| r.contains("// a comment 90")),
        "the page moved past the first chunk\n{}",
        rows.join("\n")
    );
    let plain: Vec<&String> = (0..buf.area.height)
        .filter(|y| rows[*y as usize].contains("// a comment"))
        .filter(|y| (0..buf.area.width).all(|x| !buf[(x, *y)].modifier.contains(Modifier::ITALIC)))
        .map(|y| &rows[y as usize])
        .collect();
    assert!(
        plain.is_empty(),
        "each comment has its color: {} plain, the first {:?}",
        plain.len(),
        plain.first()
    );
    let _ = fs::remove_dir_all(&root);
}

/// An app with the chat open on a screen of 100 by 50, and a question in its thread.
fn chat(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[(NOTE, "# N\n\nA note.\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 50,
    });
    a.agent_msg(core_agent::Msg::View(ViewMsg::Show));
    let key = info::key(&a);
    a.transcript(transcript::Msg::Item {
        key,
        item: core_app::Item::User("a question".into()),
    });
    draw(&mut a, 100, 50);
    (root, a)
}

/// The text events of a message of the agent with a fence of `n` lines of rust, a line for each
/// event.
fn streamed(n: usize) -> Vec<String> {
    let lines = (0..n).map(|i| {
        if i % 2 == 0 {
            format!("// the comment {i}\n")
        } else {
            format!("let x{i} = \"s\";\n")
        }
    });
    iter::once("Here is the code:\n\n```rust\n".to_string())
        .chain(lines)
        .collect()
}

// ASYNC-4, DOC-3, BUDGET-1 (B4C-1): the code of the chat is decoration too: while the agent
// streams a fence, no event, no frame and no draw highlights a line in the loop; the frame asks
// the runtime for the highlight, and after its answer the comments of the fence have their color.
#[test]
fn a_streamed_fence_highlights_no_line_in_the_loop() {
    let (root, mut a) = chat("decor-chat-stream");
    let key = info::key(&a);
    let mut asked = false;
    for text in streamed(40) {
        let (parsed, now) = (highlight::parsed(), clock::now());
        let mut cmds = a.commands_of(
            Msg::agent(zendo_agent::Event::Text {
                key: key.clone(),
                text,
            }),
            now,
        );
        let frame = a.commands_of(Msg::Frame, now);
        asked |= frame.iter().any(|c| matches!(c, Cmd::Highlight(_)));
        let _ = cells(&a, &a.decor().lock().unwrap());
        assert_eq!(highlight::parsed(), parsed, "the loop highlights no line");
        cmds.extend(frame);
        a.perform_now(cmds);
    }
    assert!(asked, "the frames ask for the highlight");
    let _ = a.commands_of(Msg::Frame, clock::now());
    let frame = a.commands_of(Msg::Frame, clock::now());
    a.perform_now(frame);
    let (rows, italic) = italic_in(&cells(&a, &a.decor().lock().unwrap()), "// the comment");
    assert!(
        rows > 10,
        "the chat shows the fence: {rows} rows\n{}",
        text(&cells(&a, &a.decor().lock().unwrap())).join("\n")
    );
    assert!(
        italic > 100,
        "the comments of the fence have their color: {italic} cells"
    );
    let _ = fs::remove_dir_all(&root);
}

// ASYNC-4, BUDGET-1 (B4C-10): a message of the agent that starts with `---` is no front matter in
// the chat: while it streams, no event, no frame and no draw highlights a line in the loop.
#[test]
fn a_streamed_message_with_a_rule_first_highlights_no_line_in_the_loop() {
    let (root, mut a) = chat("decor-chat-rule");
    let key = info::key(&a);
    let events = iter::once("---\n".to_string())
        .chain((0..40).map(|i| format!("key{i}: \"value {i}\" # a note\n")));
    for text in events {
        let (parsed, now) = (highlight::parsed(), clock::now());
        let mut cmds = a.commands_of(
            Msg::agent(zendo_agent::Event::Text {
                key: key.clone(),
                text,
            }),
            now,
        );
        cmds.extend(a.commands_of(Msg::Frame, now));
        let _ = cells(&a, &a.decor().lock().unwrap());
        assert_eq!(highlight::parsed(), parsed, "the loop highlights no line");
        a.perform_now(cmds);
    }
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, DOC-6 (B4C-12): a line that a paste puts above other lines has no colors of the line that
// moved down from its place: it shows plain until its own kinds come.
#[test]
fn a_pasted_line_takes_no_colors_of_the_line_below() {
    let (root, mut a) = opened("decor-pasted-line", CODE, &commented(600));
    key_drawn(&mut a, KeyCode::Char('i'));
    let italic = |buf: &Buffer, y: usize| {
        (0..buf.area.width)
            .filter(|x| buf[(*x, y as u16)].modifier.contains(Modifier::ITALIC))
            .count()
    };
    let now = clock::now();
    let mut cmds = a.commands_of(Msg::Paste("let fresh_value_here = 2;\n".into()), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    let after = cells(&a, &a.decor().lock().unwrap());
    let rows = text(&after);
    let y = rows
        .iter()
        .position(|row| row.contains("let fresh_value_here = 2;"))
        .expect("the pasted line shows");
    assert!(
        rows[y + 1].contains("// a comment 0"),
        "the comment moved down: {}",
        rows[y + 1]
    );
    assert_eq!(
        italic(&after, y),
        0,
        "the pasted line shows plain before its answer"
    );
    assert!(
        italic(&after, y + 1) > 10,
        "the line that moved keeps its colors"
    );
    a.perform_now(cmds);
    let _ = fs::remove_dir_all(&root);
}

/// A note with a front matter of `n` lines.
fn long_front(n: usize) -> String {
    let front: String = (0..n)
        .map(|i| format!("key{i}: \"a value of the line {i}\" # a note\n"))
        .collect();
    format!("---\n{front}---\n# Front\n\nThe text.\n")
}

// ASYNC-4, DOC-3, BUDGET-1 (B4C-21): the front matter of a note is decoration too: a key in a front
// matter of 300 lines highlights no line in `update` or in the draw; the frame asks the runtime
// for its highlight, and after the answer its comments have their color, with the same rows.
#[test]
fn a_key_in_the_front_matter_highlights_no_line_in_the_loop() {
    let parsed = highlight::parsed();
    let (root, mut a) = opened("decor-front-key", NOTE, &long_front(300));
    assert_eq!(highlight::parsed(), parsed, "the open highlights no line");
    key_drawn(&mut a, KeyCode::Char('i'));
    key_drawn(&mut a, KeyCode::Down);
    for code in [KeyCode::Char('x'), KeyCode::Char('y'), KeyCode::Backspace] {
        let (parsed, now) = (highlight::parsed(), clock::now());
        let mut cmds = a.commands_of(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), now);
        let frame = a.commands_of(Msg::Frame, now);
        assert!(
            frame.iter().any(|c| matches!(c, Cmd::Highlight(_))),
            "{code:?}: the frame asks for the highlight"
        );
        let plain = cells(&a, &a.decor().lock().unwrap());
        assert_eq!(
            highlight::parsed(),
            parsed,
            "{code:?}: the loop highlights no line"
        );
        cmds.extend(frame);
        a.perform_now(cmds);
        let lit = cells(&a, &a.decor().lock().unwrap());
        assert_eq!(
            text(&lit),
            text(&plain),
            "{code:?}: the highlight moves nothing"
        );
    }
    let (rows, italic) = italic_in(&cells(&a, &a.decor().lock().unwrap()), "# a note");
    assert!(
        rows > 10 && italic > 100,
        "the comments of the front matter have their color: {italic} cells on {rows} rows"
    );
    let _ = fs::remove_dir_all(&root);
}
