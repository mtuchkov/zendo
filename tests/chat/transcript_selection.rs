//! The selection in the chat transcript: a range of its rows, frozen while the transcript has the
//! keys (docs/zendo/panes/transcript-selection.md, ADR 0026).
use crate::common;
use common::{app, draw, follow_out, key, repo, status_bar, typ, until};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use zendo::core::agent::transcript;
use zendo::core::app::query;
use zendo::core::app::{At, Focus, Item, ViewMsg, info};
use zendo::core::{agent, app as core_app};
use zendo::runtime::platform::{Driver as App, clock};
use zendo::text::select::Region;

fn mouse(a: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    a.on_mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
}

fn body(a: &App) -> Rect {
    a.screen()
        .regions()
        .iter()
        .find(|(r, _)| *r == Region::Panel)
        .map(|(_, r)| *r)
        .expect("the transcript is on the screen")
}

/// The screen of 140 x 30 cells at `at` on the clock of the model.
fn draw_at(a: &mut App, at: At) -> Vec<String> {
    let mut term = ratatui::Terminal::new(TestBackend::new(140, 30)).unwrap();
    term.draw(|f| a.draw_at(f, at)).unwrap();
    let buf = term.backend().buffer();
    (0..30)
        .map(|y| (0..140).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect()
}

/// The rows of the transcript on the screen.
fn shown(screen: &[String], b: Rect) -> Vec<String> {
    screen[b.y as usize..b.bottom() as usize]
        .iter()
        .map(|r| {
            r.chars()
                .skip(b.x as usize)
                .take(b.width as usize)
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

/// The row and the column of `text` on the screen.
fn at(screen: &[String], text: &str) -> (u16, u16) {
    let y = screen
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text} is not on the screen: {screen:#?}"));
    let x = screen[y][..screen[y].find(text).unwrap()].chars().count();
    (x as u16, y as u16)
}

/// The chat pane with a thread of `n` rows of text, each with a blank row after it.
fn chat_with_rows(name: &str, n: usize) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/n.md", "# N\n")]);
    let mut a = app(&root);
    a.agent_msg(agent::Msg::View(ViewMsg::Show));
    a.focus_on(Focus::Claude);
    let k = info::key(&a);
    (0..n).for_each(|i| {
        a.transcript(transcript::Msg::Item {
            key: k.clone(),
            item: Item::Info(format!("row {i}")),
        })
    });
    follow_out(&mut a);
    (root, a)
}

/// The number of the first row of text in view.
fn first_number(rows: &[String]) -> usize {
    let row = rows
        .iter()
        .find(|r| !r.trim().is_empty())
        .expect("rows with text");
    row.trim()
        .trim_start_matches("row ")
        .parse()
        .unwrap_or_else(|_| panic!("not a numbered row: {row:?}"))
}

// PANES-50: a mouse selection in the transcript is a range of its rows, and reaches rows out of view.
// PANES-52: a drag held at the top row of the pane scrolls the transcript, and the selection grows.
#[test]
fn a_selection_in_the_transcript_reaches_rows_out_of_view() {
    let (root, mut a) = chat_with_rows("transcript-out-of-view", 50);
    let screen = draw(&mut a, 140, 30);
    let b = body(&a);
    let first = first_number(&shown(&screen, b));
    let (x, y) = at(&screen, "row 45");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x, b.y);
    for _ in 0..30 {
        a.edge_scroll();
        draw(&mut a, 140, 30);
    }
    let screen = draw(&mut a, 140, 30);
    let top = first_number(&shown(&screen, b));
    assert!(
        top + 10 < first,
        "the view shows earlier rows: {top} after {first}"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x, b.y);
    draw(&mut a, 140, 30);
    let clip = a
        .clip()
        .expect("the release copies the selection")
        .to_string();
    assert!(
        clip.starts_with(&format!("row {top}\n")),
        "from the row under the pointer: {clip}"
    );
    assert!(
        clip.ends_with("row 45") && !clip.contains("row 46"),
        "to the row of the start: {clip}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-52, VIEW-11: while a drag is held at the edge of the pane, the model asks for a wake for
// each row, and the wakes scroll the transcript with no other message.
#[test]
fn a_drag_at_the_edge_scrolls_at_its_wakes() {
    use zendo::core::app::wake::{next_wake, timers};
    let (root, mut a) = chat_with_rows("transcript-edge-wakes", 50);
    let screen = draw(&mut a, 140, 30);
    let b = body(&a);
    let first = first_number(&shown(&screen, b));
    let (x, y) = at(&screen, "row 45");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x, b.y);
    let edge = |a: &App| {
        timers(a)
            .into_iter()
            .find(|(name, _)| *name == "edge")
            .expect("the timer of the edge")
            .1
    };
    assert!(
        edge(&a).is_some(),
        "the drag at the edge waits for its next row"
    );
    for _ in 0..10 {
        let wake = next_wake(&a).expect("a wake while the drag is at the edge");
        assert!(
            edge(&a).is_some_and(|at| wake <= at),
            "the wake comes with the next row at the latest"
        );
        let now = query::now(&a).instant;
        a.send_at(
            core_app::Msg::Tick,
            clock::at(edge(&a).unwrap_or(wake).max(now)),
        );
    }
    let top = first_number(&shown(&draw(&mut a, 140, 30), b));
    assert!(
        top + 3 <= first,
        "the wakes scrolled the view: row {top} after row {first}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-52, LINK-1: a drag that starts on the top row and goes straight up scrolls up, a drag
// below the bottom row scrolls down, and a press that does not move scrolls nothing.
#[test]
fn a_drag_past_an_edge_scrolls_to_its_side_and_a_press_does_not() {
    let (root, mut a) = chat_with_rows("transcript-top-row", 50);
    draw(&mut a, 140, 30);
    let b = body(&a);
    let x = b.x + 4;
    let top = |a: &mut App| first_number(&shown(&draw(a, 140, 30), b));
    let scroll = |a: &mut App| (0..4).for_each(|_| a.edge_scroll());
    let start = top(&mut a);
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, b.y);
    assert!(
        query::pointer(&a).view(Default::default()).rows,
        "the press is in the transcript"
    );
    scroll(&mut a);
    assert_eq!(top(&mut a), start, "a press is no drag: nothing scrolls");
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        x,
        b.y.saturating_sub(1),
    );
    scroll(&mut a);
    let up = top(&mut a);
    assert!(
        up < start,
        "the drag above the top row scrolls up: row {up} after row {start}"
    );
    mouse(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        x,
        b.y.saturating_sub(1),
    );
    // The other edge: a press in the pane, and a drag below its bottom row.
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, b.y + 2);
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        x,
        b.bottom(),
    );
    scroll(&mut a);
    let down = top(&mut a);
    assert!(
        down > up,
        "the drag below the bottom row scrolls down: row {down} after row {up}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-51: while a selection is in the transcript, its rows stay, and new output waits below.
// PANES-53: the last row of the pane counts the new rows. PANES-54: `End` takes them in.
// PANES-58: the rows in view do not move.
#[tokio::test]
async fn new_output_waits_below_a_selection() {
    let (root, mut a) = chat_with_rows("transcript-new-output", 40);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello");
    key(&mut a, KeyCode::Enter);
    let screen = draw(&mut a, 140, 30);
    let b = body(&a);
    let (x, y) = at(&screen, "row 35");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        x + 3,
        y + 2,
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 3, y + 2);
    let before = shown(&draw(&mut a, 140, 30), b);
    let selected = selection_text(&a);
    assert!(
        selected.starts_with("row 35") && selected.ends_with("row"),
        "{selected}"
    );
    let frozen = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .len();
    let k = info::key(&a);
    until(&mut a, "the end of the turn with an answer", |a| {
        query::agent(a).threads().get(&k).is_some_and(|t| {
            t.busy.is_none() && t.items.iter().any(|i| matches!(i, Item::Agent(_)))
        })
    })
    .await;
    let after = shown(&draw(&mut a, 140, 30), b);
    let last = after.len() - 1;
    assert_eq!(after[..last], before[..last], "the rows in view stay");
    assert!(
        after[last].contains('↓')
            && after[last].contains("new row")
            && after[last].ends_with("· End"),
        "{}",
        after[last]
    );
    assert_eq!(
        selection_text(&a),
        selected,
        "the selection stays on its text"
    );
    end_takes_in_the_new_rows(&mut a, frozen);
    let _ = fs::remove_dir_all(&root);
}

/// The text of the selection of the transcript.
fn selection_text(a: &App) -> String {
    query::agent(a)
        .view()
        .transcript()
        .text(&query::agent(a).view().rows(query::agent(a).threads()))
}

/// `End` takes in the new rows below the `frozen` rows: the cursor goes to the last row with text,
/// and the selection keeps its start (PANES-54).
fn end_takes_in_the_new_rows(a: &mut App, frozen: usize) {
    key(a, KeyCode::End);
    draw(a, 140, 30);
    let (tr, rows) = (
        query::agent(a).view().transcript(),
        query::agent(a).view().rows(query::agent(a).threads()),
    );
    let end = rows
        .texts()
        .iter()
        .rposition(|r| !r.trim().is_empty())
        .expect("rows with text");
    assert!(rows.len() > frozen, "the new rows are in the transcript");
    assert_eq!(
        tr.cursor(),
        (end, 0),
        "the cursor is on the last row with text"
    );
    assert!(
        tr.text(&rows).starts_with("row 35"),
        "the selection keeps its start"
    );
}

// PANES-14, PANES-20, PANES-46, PANES-59: while the transcript has the keys, the wheel scrolls one
// long message of the agent, taller than several screens, from its end up to its first row: the
// cursor goes along with the view, as in read mode, and the view does not stop at the cursor.
#[test]
fn the_wheel_reaches_the_top_of_a_long_message_while_the_transcript_has_the_keys() {
    let root = repo("transcript-wheel-long", &[("docs/notes/n.md", "# N\n")]);
    let mut a = app(&root);
    a.agent_msg(agent::Msg::View(ViewMsg::Show));
    a.focus_on(Focus::Claude);
    let k = info::key(&a);
    let text: String = (0..300)
        .map(|i| format!("line {i} of the answer\n\n"))
        .collect();
    a.transcript(transcript::Msg::Item {
        key: k,
        item: Item::Agent(text),
    });
    follow_out(&mut a);
    let screen = draw(&mut a, 140, 30);
    let b = body(&a);
    let (x, y) = at(&screen, "line 299 of");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 2, y);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 2, y);
    assert!(
        query::agent(&a).view().transcript().on(),
        "the click gives the transcript the keys"
    );
    // The turns of the wheel are a fast run, 1 ms apart on the clock of the model, also on a
    // busy machine: each after the first moves the view by one row (PANES-20), so the view passes
    // each row, and 600 rows reach the top.
    let start = a.now();
    let tick = |i: u32| At {
        instant: start.instant + Duration::from_millis(u64::from(i)),
        ..start
    };
    let first = |a: &mut App, at: At| top_of_the_message(a, at, b);
    let mut tops = vec![first(&mut a, tick(0))];
    for i in 1..=700 {
        let wheel = MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: b.x + 2,
            row: b.y + 5,
            modifiers: KeyModifiers::NONE,
        };
        a.input(Event::Mouse(wheel), tick(i).instant);
        tops.push(first(&mut a, tick(i)));
    }
    assert!(
        tops.iter().any(|t| t.0.contains("line 150 of")),
        "the wheel passes the middle: {:?}",
        &tops[..5]
    );
    assert!(
        tops.last().is_some_and(|t| t.0.contains("line 0 of")),
        "the wheel reaches the top: {:?}",
        &tops[tops.len() - 5..]
    );
    one_row_for_each_turn(&tops);
    let _ = fs::remove_dir_all(&root);
}

/// The first row of the message on the screen at `at`, with the transcript in `b`, and the row of
/// the message at the top of the view: line N is its row 2N.
fn top_of_the_message(a: &mut App, at: At, b: Rect) -> (String, isize) {
    let rows = shown(&draw_at(a, at), b);
    let (k, row) = rows
        .iter()
        .enumerate()
        .find(|(_, r)| r.contains("line "))
        .map(|(k, r)| (k, r.clone()))
        .unwrap_or_default();
    let n: usize = row
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or_default();
    (row, 2 * n as isize - k as isize)
}

/// After the first turn, each turn of the fast run moves the view by one row, until the top.
fn one_row_for_each_turn(tops: &[(String, isize)]) {
    let steps: Vec<isize> = tops.windows(2).skip(1).map(|w| w[0].1 - w[1].1).collect();
    let (moved, rest) = steps.split_at(steps.iter().position(|s| *s == 0).unwrap_or(steps.len()));
    assert!(
        moved.iter().all(|s| *s == 1) && rest.iter().all(|s| *s == 0),
        "one row for each turn: {steps:?}"
    );
}

// PANES-50, PANES-52: a turn of the wheel during a drag in the transcript keeps the selection: its
// end goes to the char under the pointer in the rows that the wheel shows, and the release copies
// the selection that shows.
#[test]
fn the_wheel_during_a_drag_keeps_the_selection_that_shows() {
    let (root, mut a) = chat_with_rows("transcript-wheel-drag", 50);
    let screen = draw(&mut a, 140, 30);
    let (x, y) = at(&screen, "row 48");
    let (_, y46) = at(&screen, "row 46");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 3, y46);
    mouse(&mut a, MouseEventKind::ScrollUp, x + 3, y46);
    draw(&mut a, 140, 30);
    let shows = query::agent(&a)
        .view()
        .transcript()
        .text(&query::agent(&a).view().rows(query::agent(&a).threads()));
    assert!(
        shows.contains("row 45") && shows.ends_with("row 48"),
        "the selection grows to the rows under the pointer: {shows:?}"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 3, y46);
    assert_eq!(
        a.clip(),
        Some(shows.as_str()),
        "the release copies the selection that shows"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The selection of the transcript: its text, or none when its ends are one char (PANES-50).
fn selected(a: &App) -> Option<String> {
    let t = query::agent(a).view().transcript();
    t.selection()
        .filter(|(from, to)| from != to)
        .map(|_| t.text(&query::agent(a).view().rows(query::agent(a).threads())))
}

/// The status bar shows the mouse selection (PANES-45).
fn label(a: &mut App) -> bool {
    status_bar(&draw(a, 140, 30)).contains("MOUSE SELECTION")
}

// PANES-45, PANES-50: after the wheel scrolled the view in a drag, a move back to the cell of the
// press still selects the rows between: the label shows, and the release copies the selection
// that shows.
#[test]
fn a_drag_back_to_the_cell_of_the_press_after_the_wheel_still_selects() {
    let (root, mut a) = chat_with_rows("transcript-wheel-back", 50);
    let screen = draw(&mut a, 140, 30);
    let (x, y) = at(&screen, "row 48");
    let (_, y46) = at(&screen, "row 46");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 3, y46);
    mouse(&mut a, MouseEventKind::ScrollUp, x + 3, y46);
    draw(&mut a, 140, 30);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 5, y);
    let shows = selected(&a).expect("rows stay selected");
    assert!(
        label(&mut a),
        "the label shows while rows are selected: {shows:?}"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 5, y);
    assert_eq!(
        a.clip(),
        Some(shows.as_str()),
        "the release copies the selection that shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-45, PANES-50, PANES-52: after the edge scroll in a drag, a move back to the cell of the
// press still selects the rows between: the label shows, and the release copies them.
#[test]
fn a_drag_back_to_the_cell_of_the_press_after_the_edge_scroll_still_selects() {
    let (root, mut a) = chat_with_rows("transcript-edge-back", 50);
    let screen = draw(&mut a, 140, 30);
    let b = body(&a);
    let (x, y) = at(&screen, "row 45");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x, b.y);
    for _ in 0..4 {
        a.edge_scroll();
        draw(&mut a, 140, 30);
    }
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 5, y);
    let shows = selected(&a).expect("rows stay selected");
    assert!(
        label(&mut a),
        "the label shows while rows are selected: {shows:?}"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 5, y);
    assert_eq!(
        a.clip(),
        Some(shows.as_str()),
        "the release copies the selection that shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-50, PANES-52: a turn of the wheel after a drag of one char keeps the selection: it grows
// to the char under the pointer, and the release copies the selection that shows.
#[test]
fn the_wheel_after_a_drag_of_one_char_keeps_the_selection() {
    let (root, mut a) = chat_with_rows("transcript-wheel-char", 50);
    let screen = draw(&mut a, 140, 30);
    let (x, y) = at(&screen, "row 48");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 4, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::ScrollUp, x + 5, y);
    draw(&mut a, 140, 30);
    let shows = selected(&a).expect("rows are selected");
    assert!(
        shows.contains("row 47") && label(&mut a),
        "the selection grows with the wheel, and the label shows: {shows:?}"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 5, y);
    assert_eq!(
        a.clip(),
        Some(shows.as_str()),
        "the release copies the selection that shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-45, PANES-50: a drag that comes back to the char of the press selects nothing: no label
// while the button is down, and after the release nothing is copied and nothing stays selected.
#[test]
fn a_drag_back_to_the_char_of_the_press_leaves_no_selection() {
    let (root, mut a) = chat_with_rows("transcript-drag-back", 50);
    let screen = draw(&mut a, 140, 30);
    let (x, y) = at(&screen, "row 48");
    let (_, y46) = at(&screen, "row 46");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 3, y46);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 5, y);
    assert!(
        !label(&mut a),
        "a drag back to the char of the press selects nothing"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 5, y);
    assert_eq!(a.clip(), None, "the release copies nothing");
    assert_eq!(
        query::agent(&a).view().transcript().selection(),
        None,
        "nothing stays selected"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-50: a turn of the wheel after a drag back to the char of the press ends the press: no
// selection grows with the cursor, and the release copies nothing.
#[test]
fn the_wheel_after_a_drag_back_to_the_char_of_the_press_selects_nothing() {
    let (root, mut a) = chat_with_rows("transcript-back-wheel", 50);
    let screen = draw(&mut a, 140, 30);
    let (x, y) = at(&screen, "row 48");
    let (_, y46) = at(&screen, "row 46");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 3, y46);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 5, y);
    mouse(&mut a, MouseEventKind::ScrollUp, x + 5, y);
    draw(&mut a, 140, 30);
    assert_eq!(
        query::agent(&a).view().transcript().selection(),
        None,
        "no selection grows with the wheel"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 5, y);
    assert_eq!(
        (a.clip(), query::agent(&a).view().transcript().selection()),
        (None, None),
        "the release copies and selects nothing"
    );
    let _ = fs::remove_dir_all(&root);
}
