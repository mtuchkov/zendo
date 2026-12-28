//! The rows of the transcript from the laid rows of the model (MODEL-7, VIEW-1, VIEW-4).
use super::{Item, Items, Laid, Line, Row, Rows, Shown};
use crate::core::agent::conversation::transcript::{Frozen, FrozenMsg};
use crate::core::shared::ToolUse;
use crate::core::shared::theme;
use crate::core::times;
use crate::text::decor::Decor;
use crate::text::ink::Ink;
use crate::text::{decor, ink};
use ratatui::style::Modifier;
use std::sync::Mutex;
use std::time::Duration;
use zendo_test_support::testing;

impl Shown<'_> {
    /// The rows that the items of these rows hold in the model, for a test.
    pub fn held(&self) -> usize {
        self.laid.map_or(0, Laid::held)
    }

    /// The items whose count of rows is a guess, for a test.
    pub fn guesses(&self) -> usize {
        self.laid
            .map_or(0, |laid| (0..laid.len()).filter(|&i| !laid.sure(i)).count())
    }
}

/// The width of the rows of the tests.
pub(in crate::core) const W: usize = 10;

/// An item of `n` rows at the width `W`: words of ten chars, `....a00000` to `....a0000<n-1>`.
pub(in crate::core) fn block(name: &str, n: usize) -> Item {
    Item::Error(
        (0..n)
            .map(|k| format!("{name:.>5}{k:0>5}"))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The rows of `items` at the width `W`, all of them counted.
pub(in crate::core) fn laid(items: Vec<Item>) -> Frozen {
    Frozen::laid_by(items.into_iter().collect(), W, usize::MAX / 2)
}

/// `n` items of `rows` rows each, named `i<k>`.
pub(in crate::core) fn numbered(n: usize, rows: usize) -> Frozen {
    laid((0..n).map(|i| block(&format!("i{i}"), rows)).collect())
}

fn after(texts: &[&str]) -> Vec<Row> {
    texts
        .iter()
        .map(|t| Row::of(vec![ink::piece(*t, Ink::default())]))
        .collect()
}

fn texts(rows: &Rows) -> Vec<String> {
    rows.lines
        .iter()
        .map(|l| l.to_string().trim_end().to_string())
        .collect()
}

// VIEW-4, MODEL-7: a window has the rows of its items, an empty row after each, and the rows after
// the items; a row is the row of its item.
#[test]
fn a_window_has_the_rows_of_its_items() {
    let (f, end) = (numbered(100, 10), after(&["the end"]));
    let rows = Shown::new(f.laid(), f.items(), &end, None);
    assert_eq!(
        rows.len(),
        100 * 11 + 1,
        "the rows of the items, an empty row after each, and the end"
    );
    let window = texts(&rows.window(500..520, |row| Line::raw(row.text.clone())));
    assert_eq!(window.len(), 20);
    assert_eq!(
        (
            window[0].as_str(),
            window[5].as_str(),
            window[6].as_str(),
            window[19].as_str()
        ),
        ("..i4500005", "", "..i4600000", "..i4700002"),
        "item 45 row 5, the row after it, items 46 and 47"
    );
    let end = texts(&rows.window(1095..2000, |row| Line::raw(row.text.clone())));
    assert_eq!(
        end.last().map(String::as_str),
        Some("the end"),
        "the rows after the items"
    );
    assert_eq!(
        rows.text(733).as_deref().map(str::trim_end),
        Some("..i6600007")
    );
    assert_eq!(rows.text(1100).as_deref(), Some("the end"));
    assert_eq!(rows.text(1101), None);
}

// INTER-2, VIEW-6, CLAUDE-63: the shell blocks, the steps and the chips of a window are in rows of
// the transcript, and a step names its item; a row finds its step and its block by its item.
#[test]
fn the_places_of_a_window_are_in_rows_of_the_transcript() {
    let step = ToolUse {
        id: "t".into(),
        title: "Read a.md".into(),
        kind: "read".into(),
        open: true,
        ..Default::default()
    };
    let tools = Item::Tools {
        uses: vec![step],
        started: testing::now(),
        took: Some(Duration::from_secs(2)),
    };
    let items = vec![
        block("a", 2),
        Item::Agent("Run it:\n\n```sh\nmake all\n```".into()),
        tools,
        Item::User("see ⟦src/a.rs⟧".into()),
    ];
    let f = Frozen::laid_by(items.into_iter().collect(), 40, usize::MAX / 2);
    let rows = Shown::new(f.laid(), f.items(), &[], None).laying();
    let window = rows.window(0..rows.len(), |row| Line::raw(row.text.clone()));
    let (agent, tools, user) = (f.laid().first(1), f.laid().first(2), f.laid().first(3));
    assert_eq!(window.blocks.len(), 1, "the block of the message");
    let (a, _, command) = &window.blocks[0];
    assert!(*a > agent && command == "make all", "{:?}", window.blocks);
    assert_eq!(rows.block_at(*a).as_deref(), Some("make all"));
    // TERM-1, TERM-21 (review W53X-7): only the rows of the block find it, not the row after it.
    let (from, to) = (window.blocks[0].0, window.blocks[0].1);
    assert_eq!(
        (0..rows.len())
            .filter(|&r| rows.block_at(r).is_some())
            .collect::<Vec<_>>(),
        (from..to).collect::<Vec<_>>(),
        "the rows of the block"
    );
    assert_eq!(
        window.steps,
        vec![(tools, 2, None), (tools + 1, 2, Some(0))],
        "the line of the run and its step"
    );
    assert_eq!(rows.step_at(tools + 1), Some((2, Some(0))));
    assert!(
        !window.chips.is_empty() && window.chips.iter().all(|c| c.0 == user),
        "the chip of the question: {:?}",
        window.chips
    );
    let part = rows.window(tools + 1..rows.len(), |row| Line::raw(row.text.clone()));
    assert_eq!(
        part.steps,
        vec![(tools + 1, 2, Some(0))],
        "a window has the places that start in it"
    );
    assert!(part.blocks.is_empty());
}

// PANES-54, VIEW-4: the last row with text is in the rows after the items, or else in the last item
// with text.
#[test]
fn the_last_row_with_text() {
    let (f, end) = (numbered(3, 2), after(&["the end", ""]));
    assert_eq!(Shown::new(f.laid(), f.items(), &end, None).last_text(), 9);
    assert_eq!(
        Shown::new(f.laid(), f.items(), &after(&["", ""]), None).last_text(),
        7,
        "the last row of the last item"
    );
    assert_eq!(Shown::lines(&after(&["", ""]), None).last_text(), 0);
}

// MODEL-7, VIEW-4, VIEW-7 (review W53X-2): in the view an item whose rows the model does not hold
// shows the rows of its count empty, and nothing lays it; a step of `update` that reads it lays it
// for the read alone. The model stays as it was.
#[test]
fn the_view_shows_an_item_with_no_rows_empty() {
    let f = Frozen::laid_by((0..30).map(|i| block(&format!("i{i}"), 3)).collect(), W, 0);
    let (laid, rows) = (f.laid(), Shown::new(f.laid(), f.items(), &[], None));
    assert!(laid.rows_of(10).is_none(), "item 10 waits for its count");
    let (work, first) = (laid.work(), laid.first(10));
    let window = texts(&rows.window(first..first + 4, |row| Line::raw(row.text.clone())));
    assert_eq!(window, ["", "", "", ""], "the guess of four rows, empty");
    assert_eq!(
        (
            rows.text(first + 1).as_deref(),
            rows.drawn()
                .laying()
                .text(first + 1)
                .as_deref()
                .map(str::trim_end)
        ),
        (Some(""), Some("..i1000001"))
    );
    let window = texts(
        &rows
            .laying()
            .window(first..first + 3, |row| Line::raw(row.text.clone())),
    );
    assert_eq!(
        window,
        ["..i1000000", "..i1000001", "..i1000002"],
        "a read of a step of `update`"
    );
    assert_eq!(
        (laid.work(), laid.rows_of(10).is_none()),
        (work, true),
        "the model lays nothing"
    );
}

// ACT-1, MODEL-7: the time of a run of tools goes into the place of its clock at the read: the
// time that it took, or the time since it started; the model holds no time.
#[test]
fn the_clock_of_a_run_shows_at_the_read() {
    let started = testing::now();
    let run = |took| Item::Tools {
        uses: vec![ToolUse {
            id: "t".into(),
            kind: "read".into(),
            ..Default::default()
        }],
        started,
        took,
    };
    let f = Frozen::laid_by(
        [run(None), run(Some(Duration::from_secs(7)))]
            .into_iter()
            .collect(),
        40,
        usize::MAX / 2,
    );
    let now = times::at(started + Duration::from_secs(3));
    let rows = Shown::new(f.laid(), f.items(), &[], Some(now));
    assert_eq!(
        (rows.text(0).as_deref(), rows.text(2).as_deref()),
        (Some("read · 3 s"), Some("read · 7 s"))
    );
    let later = Shown::new(
        f.laid(),
        f.items(),
        &[],
        Some(times::at(started + Duration::from_secs(5))),
    );
    assert_eq!(
        later.window(0..1, |row| Line::raw(row.text.clone())).lines[0].to_string(),
        "read · 5 s"
    );
    assert_eq!(
        f.laid().rows_of(0).map(|r| r.rows[0].text.as_str()),
        Some("read · "),
        "the model holds the place of the clock"
    );
}

// PANES-53, VIEW-4: the rows that wait below frozen rows are the rows from their last item on: a
// count that arrived for an earlier item of the thread is no new row.
#[test]
fn the_rows_that_wait_do_not_count_the_counts_that_arrive() {
    let items: Vec<Item> = (0..20).map(|i| block(&format!("i{i}"), 3)).collect();
    let old = Frozen::laid_by(items.iter().cloned().collect(), W, 0);
    let mut more = items;
    more.push(block("new", 2));
    let mut live = Frozen::laid_by(more.into_iter().collect(), W, 0);
    live.update(FrozenMsg::Settle(0..usize::MAX));
    let (old, live) = (
        Shown::new(old.laid(), old.items(), &[], None),
        Shown::new(live.laid(), live.items(), &[], None),
    );
    assert_ne!(
        old.len() + 3,
        live.len(),
        "the guesses of the frozen rows are no counts of the live ones"
    );
    assert_eq!(
        live.new_below(&old),
        3,
        "the two rows of the new item and the empty row after it"
    );
}

// VIEW-7 (B4C-6): the last kinds of the code of a message are of its thread and its item: two
// threads with an item at the same index have two identities, and an item that goes before the
// first one changes the identity of no other item.
#[test]
fn the_code_of_a_message_is_of_its_thread_and_its_item() {
    use crate::core::agent::conversation::transcript::lay::chat_doc;
    let (mut one, mut two) = (Items::new(1), Items::new(2));
    one.push(block("a", 1));
    two.push(block("b", 1));
    assert_ne!(
        chat_doc(Some(&one), 0),
        chat_doc(Some(&two), 0),
        "two threads"
    );
    let before = chat_doc(Some(&one), 0);
    one.insert(0, block("c", 1));
    assert_eq!(
        chat_doc(Some(&one), 1),
        before,
        "the item keeps its identity"
    );
}

/// A thread whose list has the number `number`, with one message of the agent `text`, laid.
fn thread_of(number: u64, text: &str) -> Frozen {
    let mut items = Items::new(number);
    items.push(Item::Agent(text.into()));
    Frozen::laid_by(items, 40, usize::MAX / 2)
}

// VIEW-7 (B4C-20): the asks of the view and its paint of the code of a message are of its thread:
// an edited line of a thread keeps its last colors before its answer, and a thread whose message
// at the same index has a line one edit away from a line of another thread shows that line plain
// before its own answer, not in the colors of the other thread.
#[test]
fn the_view_keeps_the_code_of_each_thread_apart() {
    let (one, two) = (
        thread_of(1, "```rust\n// the comment\n```"),
        thread_of(2, "```rust\n// the comments\n```"),
    );
    fn shown(f: &Frozen) -> Shown<'_> {
        Shown::new(f.laid(), f.items(), &[], None)
    }
    let (asked_one, asked_two) = (shown(&one).asks(0..10), shown(&two).asks(0..10));
    assert_ne!(
        asked_one[0].doc, asked_two[0].doc,
        "the asks of two threads"
    );
    let decor = Mutex::new(Decor::default());
    asked_one.iter().for_each(|ask| {
        let _ = decor::fill(&decor, ask);
    });
    let decor = decor.into_inner().unwrap_or_default();
    let theme = &theme::THEMES[0];
    let italic = |f: &Frozen| {
        let rows = shown(f).lit(&decor);
        let lines = rows.window(0..rows.len(), |row| row.line(theme)).lines;
        lines
            .iter()
            .flat_map(|l| &l.spans)
            .filter(|s| s.style.add_modifier.contains(Modifier::ITALIC))
            .count()
    };
    assert!(
        italic(&one) > 0,
        "the comment of the first thread has its color"
    );
    let edited = thread_of(1, "```rust\n// the comment!\n```");
    assert!(
        italic(&edited) > 0,
        "an edit of the first thread keeps the colors of its line before its answer"
    );
    assert_eq!(
        italic(&two),
        0,
        "the second thread shows its line plain before its answer"
    );
}

// PANES-71: the line of a row of an error that the wrap broke, a long path cut over three rows, is
// the whole text, with the place of the cursor in it; the row of the next item is a line of its own.
#[test]
fn the_line_of_a_wrapped_row_is_the_whole_text() {
    let text = "see /a/very/long/path/of/a/file.md now";
    let f = laid(vec![Item::Error(text.into()), block("b", 1)]);
    let rows = Shown::new(f.laid(), f.items(), &[], None).laying();
    let all: Vec<String> = rows
        .texts()
        .iter()
        .map(|t| t.trim_end().to_string())
        .collect();
    assert_eq!(
        all[..5],
        ["see", "/a/very/lo", "ng/path/of", "/a/file.md", " now"],
        "{all:#?}"
    );
    for (row, at) in [(0, 1), (1, 5), (2, 15), (3, 25), (4, 35)] {
        assert_eq!(
            rows.line_at((row, 1)),
            Some((text.to_string(), at)),
            "row {row}"
        );
    }
    assert_eq!(rows.line_at((rows.len(), 0)), None, "past the last row");
    let last = rows.len() - 1;
    assert_eq!(
        rows.line_at((last, 0)).map(|l| l.0),
        rows.text(last).map(|t| t.trim_end().to_string()),
        "the last row"
    );
    let next = all
        .iter()
        .position(|t| t.contains("b00000"))
        .expect("the next item");
    assert_eq!(
        rows.line_at((next, 0)).map(|l| l.0),
        Some("....b00000".into())
    );
}
