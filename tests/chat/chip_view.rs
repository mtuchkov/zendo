//! The chips of the chat input before a question goes (docs/zendo/chat-chips.md).

use crate::common;
use common::{app, key, repo, typ, until};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::{fs, io};
use unicode_width::UnicodeWidthStr;
use zendo::core::agent::Msg as AgentMsg;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item, info};
use zendo::core::shared::agent;
use zendo::core::shared::agent::Attachment;
use zendo::core::shared::chip_text::text_label;
use zendo::core::ui::CHIP_DIM;
use zendo::docs::delta;
use zendo::keys::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;

const A: &str = "docs/notes/a.md";
const B: &str = "docs/notes/b.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![(A, "# A\n\ntext\n"), (B, "# B\n\nmore\n")]
}

/// The screen as text, and its cells for the colors.
fn draw_buf(a: &mut App, w: u16, h: u16) -> (Vec<String>, Buffer) {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    // A label keeps its words together with no-break spaces; they look as spaces.
    let rows = (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().replace('\u{a0}', " "))
                .collect::<String>()
        })
        .collect();
    (rows, buf)
}

/// The text inside the chip window, in one line: the rows between its borders, joined. The window
/// wraps a long message, such as one with a path, so a phrase of it can stand on two rows.
fn window_text(rows: &[String]) -> String {
    let cells: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    let top = cells
        .iter()
        .position(|r| r.contains(&'┌'))
        .expect("a window");
    let left = cells[top].iter().position(|c| *c == '┌').unwrap();
    let right = cells[top].iter().position(|c| *c == '┐').unwrap();
    let inside = cells[top + 1..]
        .iter()
        .take_while(|r| r[left] == '│')
        .map(|r| r[left + 1..right].iter().collect::<String>());
    inside
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn click(a: &mut App, x: u16, y: u16) {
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

/// Draw, then double-click the chip `n` of the chat input. The clock of the driver stops first,
/// so the two clicks are a double-click (`DOUBLE_CLICK`) also on a busy machine.
fn double_click_chip(a: &mut App, n: usize) {
    draw_buf(a, 160, 30);
    let (r, _) = a.screen().chip_rects()[n].clone();
    a.freeze();
    click(a, r.x + 1, r.y);
    click(a, r.x + 1, r.y);
}

/// The chat on the screen, with the keys in its input.
fn chat(root: &Path) -> App {
    let mut a = app(root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    a
}

/// Ask in the chat and wait until the turn ends.
async fn ask(a: &mut App, q: &str) -> String {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
    last_answer(a)
}

/// The text of the agent after the last question.
fn last_answer(a: &App) -> String {
    let items = query::agent(a).threads()[CHAT_KEY].items();
    let from = items
        .iter()
        .rposition(|i| matches!(i, Item::User(_)))
        .unwrap_or(0);
    items
        .iter_from(from)
        .filter_map(|i| {
            if let Item::Agent(s) = i {
                Some(s.as_str())
            } else {
                None
            }
        })
        .collect()
}

// CLAUDE-57: a question with the chip of a gone file goes, with its label and without the file.
#[tokio::test]
async fn a_red_chip_goes_without_its_file() {
    let root = repo("chip-red", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    a.on_paste(root.join(B).display().to_string());
    fs::remove_file(root.join(B)).unwrap();
    // The next look at the disk tells that the file is gone; zendo looks once a second.
    a.look();
    typ(&mut a, "what is in it");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
    let answer = last_answer(&a);
    // The open document can go as a link too (CLAUDE-26); only the gone file must not.
    let gone = format!("file://{}", root.join(B).display());
    assert!(
        !answer.contains(&gone),
        "the gone file does not go: {answer}"
    );
    let asked = query::agent(&a).threads()[CHAT_KEY]
        .items()
        .iter()
        .find_map(|i| {
            if let Item::User(s) = i {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_default();
    assert!(
        asked.starts_with("⟦otes/b.md\u{2063}"),
        "the transcript keeps the label: {asked}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-48 to CLAUDE-51: a double-click on a text chip shows its text in a window of the dimmed
// chip color, with its bottom right corner at the top right corner of the chat input; other keys
// do nothing, and `esc` closes it.
#[tokio::test]
async fn a_double_click_on_a_chip_shows_its_text_over_the_input() {
    let root = repo("chip-window", &files());
    let mut a = chat(&root);
    a.on_paste("first line\nsecond line\nthird line\n".into());
    draw_buf(&mut a, 160, 30);
    let (r, _) = a.screen().chip_rects()[0].clone();
    // A stopped clock: the two clicks are a double-click also on a busy machine.
    a.freeze();
    click(&mut a, r.x + 1, r.y);
    assert!(!common::input::window_open(&a), "one click changes nothing");
    click(&mut a, r.x + 1, r.y);
    assert!(
        common::input::window_open(&a),
        "a double-click opens the window"
    );
    let (rows, buf) = draw_buf(&mut a, 160, 30);
    let v = a.screen().chip_view_rect().expect("the chip window");
    let input = a.screen().input_rect().expect("the chat input");
    assert_eq!(
        (v.right(), v.bottom()),
        (input.right(), input.y),
        "{v:?} {input:?}"
    );
    assert!(
        v.width <= info::column_width(&a) + 4,
        "at most the text column wide"
    );
    let top = &rows[v.y as usize];
    assert!(
        top.contains("first line") && top.contains("[ esc close ]"),
        "{top}"
    );
    assert!(
        rows.iter()
            .any(|r| r.contains("second line") && !r.contains("> second")),
        "the text without the quote marks"
    );
    let t = *info::theme(&a);
    let bg = delta::mix(t.panel, t.acc2, CHIP_DIM);
    assert_eq!(
        buf[(v.x + 2, v.y + 2)].bg,
        bg,
        "the dimmed color of the chip"
    );
    let before = common::input::text(&a);
    typ(&mut a, "x");
    key(&mut a, KeyCode::Down);
    assert_eq!(common::input::text(&a), before, "other keys do nothing");
    assert!(common::input::window_open(&a));
    key(&mut a, KeyCode::Esc);
    assert!(!common::input::window_open(&a), "esc closes the window");
    assert_eq!(common::input::text(&a), before, "and changes nothing else");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-48: the chip of a text file shows the text of the file.
#[tokio::test]
async fn a_file_chip_shows_the_text_of_its_file() {
    let root = repo("chip-window-file", &files());
    let mut a = chat(&root);
    a.on_paste(root.join(A).display().to_string());
    double_click_chip(&mut a, 0);
    let (rows, _) = draw_buf(&mut a, 160, 30);
    assert!(rows.iter().any(|r| r.contains("# A")), "{rows:#?}");
    let _ = fs::remove_dir_all(&root);
}

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn record(p: &Path) -> io::Result<()> {
    OPENED.lock().unwrap().push(p.to_path_buf());
    Ok(())
}

fn fail(_: &Path) -> io::Result<()> {
    Err(io::Error::other("no program for it"))
}

// CLAUDE-52: an image chip, and the chip of a file that is not text, open in the program of the
// system; no window opens.
#[tokio::test]
async fn a_double_click_on_an_image_chip_opens_it_outside() {
    let root = repo("chip-outside", &files());
    let (png, bin) = (root.join("shot.png"), root.join("data.bin"));
    fs::write(&png, b"png").unwrap();
    fs::write(&bin, [0u8, 159, 146, 150]).unwrap();
    let mut a = chat(&root);
    a.set_opener(record);
    a.composer(|n| {
        AgentMsg::input_chip(
            n,
            "Image #1".into(),
            None,
            Some(Attachment::Image(png.clone())),
            false,
        )
    });
    a.on_paste(bin.display().to_string());
    double_click_chip(&mut a, 0);
    assert!(!common::input::window_open(&a));
    double_click_chip(&mut a, 1);
    assert!(!common::input::window_open(&a));
    let opened = OPENED.lock().unwrap().clone();
    assert!(opened.contains(&png) && opened.contains(&bin), "{opened:?}");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-53: a gone file, and a program that does not start, show their error in the chip window.
#[tokio::test]
async fn a_gone_file_shows_its_error_in_the_chip_window() {
    let root = repo("chip-error", &files());
    let png = root.join("shot.png");
    fs::write(&png, b"png").unwrap();
    let mut a = chat(&root);
    a.set_opener(fail);
    a.on_paste(root.join(B).display().to_string());
    a.composer(|n| {
        AgentMsg::input_chip(
            n,
            "Image #1".into(),
            None,
            Some(Attachment::Image(png)),
            false,
        )
    });
    fs::remove_file(root.join(B)).unwrap();
    double_click_chip(&mut a, 0);
    let (rows, _) = draw_buf(&mut a, 160, 30);
    assert!(window_text(&rows).contains("is gone"), "{rows:#?}");
    key(&mut a, KeyCode::Esc);
    double_click_chip(&mut a, 1);
    let (rows, _) = draw_buf(&mut a, 160, 30);
    assert!(
        window_text(&rows).contains("no program for it"),
        "{rows:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-62, CLAUDE-63, CLAUDE-65: the transcript shows a question with its chips as chips; a
// double-click on one opens its chip window; a chip that zendo does not know says so.
#[tokio::test]
async fn the_transcript_shows_chips_and_opens_them() {
    let root = repo("chip-transcript", &files());
    let mut a = chat(&root);
    // The answer of the mock agent holds the path of the note, so its height depends on the length
    // of the path of the temporary folder: a tall screen keeps the question above it on the screen.
    const TALL: u16 = 90;
    a.on_paste("first line\nsecond line\n".into());
    ask(&mut a, "why").await;
    let (rows, _) = draw_buf(&mut a, 160, TALL);
    let (r, _) = a
        .screen()
        .transcript_chips()
        .last()
        .cloned()
        .expect("a chip in the transcript");
    let on_screen: String = rows[r.y as usize]
        .chars()
        .skip(r.x as usize)
        .take(r.width as usize)
        .collect();
    assert!(
        on_screen.contains("first line") || rows[r.y as usize].contains("first line"),
        "the chip shows its label: {rows:#?}"
    );
    // A stopped clock: each two clicks are a double-click also on a busy machine.
    a.freeze();
    click(&mut a, r.x + 1, r.y);
    click(&mut a, r.x + 1, r.y);
    let (rows, _) = draw_buf(&mut a, 160, TALL);
    assert!(
        rows.iter().any(|r| r.contains("second line")),
        "the window: {rows:#?}"
    );
    key(&mut a, KeyCode::Esc);
    a.on_agent(agent::Event::Replay {
        key: CHAT_KEY.into(),
        user: true,
        text: "see ⟦ates/specificat⟧ there".into(),
    });
    draw_buf(&mut a, 160, TALL);
    let n = a.screen().transcript_chips().len();
    let (r, _) = a.screen().transcript_chips()[n - 1].clone();
    click(&mut a, r.x + 1, r.y);
    click(&mut a, r.x + 1, r.y);
    let (rows, _) = draw_buf(&mut a, 160, TALL);
    assert!(
        rows.iter().any(|r| r.contains("does not know")),
        "{rows:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-64: a question of an earlier session shows each `⟦…⟧` in it as a chip with a label from
// its text, and `↩` for text from the chat.
#[tokio::test]
async fn a_replayed_question_shows_its_chips() {
    let root = repo("chip-replay", &files());
    let mut a = chat(&root);
    let text = "Question: look ⟦Text from this chat:\n> the old answer⟧ again";
    a.on_agent(agent::Event::Replay {
        key: CHAT_KEY.into(),
        user: true,
        text: text.into(),
    });
    let (rows, _) = draw_buf(&mut a, 160, 30);
    assert!(
        rows.iter().any(|r| r.contains("› look"))
            && rows.iter().any(|r| r.contains("↩ the old answer")),
        "{rows:#?}"
    );
    assert!(
        !rows.iter().any(|r| r.contains("Text from")),
        "the chip, not its text: {rows:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-70, CLAUDE-46: a chip that does not fit the rest of a row of the chat input goes whole to
// the next row and keeps the color of a chip; its words do not split.
#[tokio::test]
async fn a_chip_at_the_end_of_a_long_line_wraps_whole_in_its_color() {
    let root = repo("chip-wrap", &files());
    let mut a = chat(&root);
    draw_buf(&mut a, 160, 30);
    let input = a.screen().input_rect().expect("the chat input");
    // The box has a border and `› ` before the text. A space comes before the chip; the first
    // word of its label fits the rest of the row, the whole label does not.
    let (text_x, text_w) = (input.x + 3, input.width as usize - 4);
    typ(&mut a, &"x".repeat(text_w - 10));
    a.composer(|n| {
        AgentMsg::input_chip(
            n,
            "about the text".into(),
            Some("one\ntwo".into()),
            None,
            false,
        )
    });
    typ(&mut a, " more");
    let (rows, buf) = draw_buf(&mut a, 160, 30);
    let chips = a.screen().chip_rects().to_vec();
    let [(r, label)] = &chips[..] else {
        panic!("the chip has one place: {chips:?}\n{rows:#?}");
    };
    assert_eq!(label, "⟦about the text⟧");
    assert_eq!(r.x, text_x, "the chip starts its row: {rows:#?}");
    let t = *info::theme(&a);
    for x in r.x..r.right() {
        assert_eq!(buf[(x, r.y)].bg, t.acc2, "cell {x} of the chip: {rows:#?}");
    }
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-70, CLAUDE-20: a text chip of seven lines of a note, at the default width of the chat,
// is wider than a row of the chat input: it starts its row, breaks inside its label, and each part
// keeps the color of a chip.
#[tokio::test]
async fn a_text_chip_wider_than_a_row_keeps_its_color_in_each_part() {
    let root = repo("chip-wrap-wide", &files());
    let mut a = chat(&root);
    draw_buf(&mut a, 160, 30);
    let input = a.screen().input_rect().expect("the chat input");
    let (text_x, text_w) = (input.x + 3, input.width as usize - 4);
    let lines = "The first paragraph says a lot\ntwo\nthree\nfour\nfive\nsix\nseven";
    let label = text_label(lines);
    assert!(
        label.width() + 2 > text_w,
        "the chip {label:?} is wider than {text_w} cells"
    );
    typ(&mut a, "ask about ");
    a.composer(|n| AgentMsg::input_chip(n, label.clone(), Some(lines.into()), None, false));
    typ(&mut a, " and more");
    let (rows, buf) = draw_buf(&mut a, 160, 30);
    let chips = a.screen().chip_rects().to_vec();
    assert!(chips.len() > 1, "the chip breaks: {chips:?}\n{rows:#?}");
    assert_eq!(chips[0].0.x, text_x, "the chip starts its row: {rows:#?}");
    let t = *info::theme(&a);
    for (r, _) in &chips {
        for x in r.x..r.right() {
            assert_eq!(
                buf[(x, r.y)].bg,
                t.acc2,
                "cell {x} of row {}: {rows:#?}",
                r.y
            );
        }
    }
    let cells: u16 = chips.iter().map(|(r, _)| r.width).sum();
    assert_eq!(
        usize::from(cells),
        label.width() + 2,
        "the whole chip shows"
    );
    let _ = fs::remove_dir_all(&root);
}
