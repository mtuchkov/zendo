//! The blocks of the window that a scroll reaches render before a draw (DOC-25), a resize keeps the
//! blocks after the limit with their rows (DOC-17), and the words of the blocks that are not
//! current follow the state before them (DOC-17).
use super::{BlockState, Kept, Mark};
use crate::text::markdown::plain;
use std::ops::Range;

fn src(text: &str) -> Vec<(String, Mark)> {
    plain(text)
}

/// The blocks of `text` rendered by a new `Kept`.
fn fresh(text: &str, width: usize) -> Kept {
    let mut k = Kept::new(true);
    k.update(&src(text), width, None);
    k
}

/// A note of `n` short paragraphs.
fn paragraphs(n: usize) -> String {
    (0..n)
        .map(|i| format!("paragraph {i} has five words\n\n"))
        .collect()
}

/// The note `text` with a fence opened after its fourth paragraph.
fn opened(text: &str, fence: &str) -> String {
    text.replacen(
        "paragraph 3 has five words\n\n",
        &format!("paragraph 3 has five words\n\n{fence}\n\n"),
        1,
    )
}

/// The states of the blocks of `k`.
fn states(k: &Kept) -> Vec<BlockState> {
    (0..k.block_count())
        .filter_map(|i| k.view(i))
        .map(|v| v.state)
        .collect()
}

// DOC-25 (D16-8): a scroll that reaches the blocks that are not current renders the blocks of its
// rows from the state of a new parse, and no further: the blocks above its rows keep their state,
// with no render and no skim, and the rows of its window are the ones of a new parse.
#[test]
fn a_scroll_renders_the_blocks_up_to_its_limit() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let stale = k.stale().expect("the tail is not current");
    let base = k.renders();
    k.extend(0..stale - 10);
    assert_eq!(
        (k.renders(), k.stale()),
        (base, Some(stale)),
        "a limit above the first block that is not current renders nothing"
    );
    k.extend(200..300);
    assert_eq!(
        k.stale(),
        Some(stale),
        "the blocks above the rows keep their state"
    );
    assert!(k.current_in(200..300), "the rows of the window are current");
    let after = (k.blocks_in(200..300).end..k.block_count())
        .filter_map(|i| k.view(i))
        .find(|v| v.state != BlockState::Current);
    let now = after
        .map(|v| v.row)
        .expect("the tail after the limit is not current");
    assert!(
        (300..310).contains(&now),
        "the first row after the window that is not current: {now}"
    );
    let made = k.renders() - base;
    assert!(
        made <= (310 - 200) / 2 + 2,
        "the blocks of the rows 200 to 300: {made}"
    );
    window_is_whole(&k, &open, 200..300);
    assert!(
        k.code_rows()[200..now].iter().all(|c| *c),
        "the rows are code"
    );
}

// DOC-17, DOC-25 (D18-1, part 19): a resize renders no block: each block keeps the state at its
// start, which does not depend on the width, and its rows of the old width, not current, and no
// line is a row of its source; a window far down wraps only its own blocks again, and they are the
// blocks of a new parse at the new width.
#[test]
fn a_resize_wraps_only_the_blocks_of_a_window() {
    let text = paragraphs(400);
    let mut k = fresh(&text, 80);
    let (before, base) = (k.text(), k.renders());
    k.update(&src(&text), 30, Some(100));
    assert_eq!(
        (k.renders(), k.stale()),
        (base, Some(0)),
        "no block renders; none is current"
    );
    assert!(
        !states(&k).contains(&BlockState::Raw),
        "no line is a row of its source"
    );
    assert_eq!(
        k.text(),
        before,
        "the blocks keep the rows of the old width"
    );
    let far = 700..760;
    k.extend(far.clone());
    assert!(
        k.current_in(far.clone()),
        "the blocks of the window are current"
    );
    let made = k.renders() - base;
    assert!(made <= 40, "the blocks of the window only: {made}");
    let new = fresh(&text, 30);
    for i in k.blocks_in(far) {
        let v = k.view(i).expect("a view");
        let j = new.block_of_line(v.line).expect("the block of a new parse");
        assert_eq!(
            v.text,
            new.view(j).expect("a view").text,
            "the block of the line {} at the new width",
            v.line
        );
    }
    k.update(&src(&text), 30, None);
    assert_eq!(k.text(), new.text());
}

// DOC-17 (D18-2): the words of the blocks that are not current are the ones of a new parse: a
// fence opened at the top makes the rest code, a paste past the limit counts its words under the
// state before it, and a resize keeps the words.
#[test]
fn the_words_of_the_tail_follow_the_state_before_it() {
    let text = paragraphs(2000);
    let words = |t: &str, w| fresh(t, w).totals().1;
    for fence in ["```", "```rust"] {
        let mut k = fresh(&text, 40);
        let open = opened(&text, fence);
        k.update(&src(&open), 40, Some(100));
        assert!(k.stale().is_some(), "the tail is not current");
        assert_eq!(
            k.totals().1,
            words(&open, 40),
            "a fence {fence} at the top: the tail is code"
        );
        assert_eq!(
            k.words().iter().sum::<usize>(),
            words(&open, 40),
            "the words of the rows"
        );
    }
    let pasted: String = (0..400)
        .map(|i| format!("## Pasted {i}\n\nA pasted line {i} with **bold** words\n\n"))
        .collect();
    let paste = text.replacen(
        "paragraph 3 has five words\n\n",
        &format!("paragraph 3 has five words\n\n{pasted}"),
        1,
    );
    let mut k = fresh(&text, 40);
    k.update(&src(&paste), 40, Some(100));
    assert!(
        states(&k).contains(&BlockState::Raw),
        "the pasted lines past the limit are not rendered"
    );
    assert_eq!(k.totals().1, words(&paste, 40), "a paste");
    let mut k = fresh(&text, 40);
    k.update(&src(&text), 30, Some(100));
    assert_eq!(k.totals().1, words(&text, 30), "a resize");
}

// DOC-17, BUDGET-1: the words of a block that is not current are counted once for each state
// before it: an edit on the screen with a fence open above counts no block of the tail again.
#[test]
fn the_words_of_the_tail_are_counted_once() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let counted = k.counted();
    assert!(counted > 1000, "the blocks of the tail: {counted}");
    let edited = open.replacen("paragraph 5 has", "paragraph 5 now has", 1);
    k.update(&src(&edited), 40, Some(100));
    assert!(
        k.counted() - counted <= 2,
        "an edit on the screen: {}",
        k.counted() - counted
    );
    assert_eq!(k.totals().1, fresh(&edited, 40).totals().1);
}

/// The blocks of `k` whose rows meet the rows `rows` and are current are the blocks of a new parse
/// of `text` at the same lines, and each block before the first one that is not current starts in
/// the state of a new parse (DOC-16, DOC-17, D16-8).
fn window_is_whole(k: &Kept, text: &str, rows: Range<usize>) {
    let whole = fresh(text, 40);
    // The blocks up to the first one that is not current, and the blocks of the window after it.
    let window = k
        .blocks_in(rows.clone())
        .filter(|i| k.view(*i).is_some_and(|v| rows.contains(&v.row)));
    for i in (0..k.stale.unwrap_or(k.block_count())).chain(window) {
        let v = k.view(i).expect("a view");
        let j = whole
            .block_of_line(v.line)
            .expect("the block of a new parse");
        let w = whole.view(j).expect("a view");
        assert_eq!(
            (v.line, v.lines, v.at),
            (w.line, w.lines, w.at),
            "the block {i} starts in the state of a new parse"
        );
        if rows.contains(&v.row) {
            assert_eq!(
                v.state,
                BlockState::Current,
                "the block {i} of the window is current"
            );
            assert_eq!(v.text, w.text, "the rows of the block {i}");
        }
    }
    assert_eq!(k.totals().1, whole.totals().1, "the words of a new parse");
}

// DOC-25, BUDGET-1 (D16-8): a jump far below the first block that is not current renders only the
// blocks of its window: the blocks of the gap above it get the state of a new parse and their words
// with no render, and a scroll up renders the blocks that it reaches from their states.
#[test]
fn a_jump_past_a_gap_renders_only_its_window() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let (base, counted) = (k.renders(), k.counted());
    let far = 3000..3100;
    k.extend(far.clone());
    let made = k.renders() - base;
    assert!(
        made <= 60,
        "the blocks of the window, not of the gap: {made}"
    );
    assert!(
        k.counted() - counted <= 2,
        "the words of the gap are not counted again: {}",
        k.counted() - counted
    );
    window_is_whole(&k, &open, far.clone());
    let base = k.renders();
    let up = far.start - 100..far.start;
    k.extend(up.clone());
    assert!(
        k.renders() - base <= 60,
        "a scroll up renders its window: {}",
        k.renders() - base
    );
    window_is_whole(&k, &open, up);
}

// DOC-9: an open renders only the blocks of the window of its place, the first screen or the
// screen at a line far down; the other blocks keep their source as rows, and the words are the
// ones of a new parse.
#[test]
fn an_open_renders_only_the_window_of_its_place() {
    let text = paragraphs(2000);
    for line in [0, 3000] {
        let mut k = Kept::new(true);
        k.open(&src(&text), 40, line, (50, 60));
        assert!(
            k.renders() <= 60,
            "at the line {line}: the blocks of the window: {}",
            k.renders()
        );
        let row = k.row_of_line(line);
        window_is_whole(&k, &text, row.saturating_sub(50)..row + 60);
        assert_eq!(
            k.view(k.block_of_line(line).expect("a block"))
                .expect("a view")
                .state,
            BlockState::Current,
            "the block of the line {line} is rendered"
        );
    }
}

// DOC-10, BUDGET-1 (D16-8): an edit far below the first block that is not current renders only
// the blocks of its window: the gap above it is skimmed with no render.
#[test]
fn an_edit_far_below_a_gap_renders_only_its_window() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let base = k.renders();
    let edited = open.replacen("paragraph 1520 has", "paragraph 1520 now has", 1);
    k.skim_above(3000);
    k.update(&src(&edited), 40, Some(3100));
    let made = k.renders() - base;
    assert!(
        made <= 60,
        "the blocks of the window, not of the gap: {made}"
    );
    window_is_whole(&k, &edited, 3000..3100);
}

// DOC-25, BUDGET-1 (D16-8, D22-4): a jump past a gap whose old rows are many more than its source
// lines renders only the blocks of its window: the skim of the gap takes its wrapped rows away,
// and the end of the window moves by the same rows, so the window keeps its size in the new rows.
#[test]
fn a_jump_past_a_gap_of_wrapped_rows_renders_only_its_window() {
    let text: String = (0..2000)
        .map(|i| {
            format!(
                "paragraph {i} {}\n\n",
                "with words that wrap over the rows ".repeat(4)
            )
        })
        .collect();
    let mut k = fresh(&text, 40);
    let open = text.replacen("paragraph 3 ", "```\n\nparagraph 3 ", 1);
    k.update(&src(&open), 40, Some(100));
    let base = k.renders();
    k.extend(6000..6100);
    let made = k.renders() - base;
    assert!(
        made <= 30,
        "the blocks of the window, not of the rows after it: {made}"
    );
    let window: usize = (0..k.block_count())
        .filter_map(|i| k.view(i))
        .filter(|v| v.line > 100 && v.state == BlockState::Current)
        .map(|v| v.rows)
        .sum();
    assert!(
        (100..130).contains(&window),
        "the rows of the window, about the 100 rows asked for: {window}"
    );
}

// DOC-25 (D22-1, D22-2): the place of each row of a block that is current or not rendered is a
// source line and the rows of that line above it, and the place leads back to the row; a render of
// the blocks above it moves the place by the rows that they gained.
#[test]
fn a_row_has_a_place_that_a_render_above_keeps() {
    let text: String = (0..300)
        .map(|i| {
            format!(
                "paragraph {i} {}\n\n| a{i} | b |\n|---|---|\n| c | d |\n\n",
                "with words that wrap over the rows ".repeat(3)
            )
        })
        .collect();
    let mut k = fresh(&text, 40);
    let rows = k.totals().0;
    for row in 0..rows {
        let place = k.place_of_row(row).expect("a place");
        assert_eq!(
            k.row_of_place(place),
            Some(row),
            "the row {row} at {place:?}"
        );
    }
    let open = text.replacen("paragraph 3 ", "```\n\nparagraph 3 ", 1);
    k.update(&src(&open), 40, Some(100));
    k.extend(1500..1600);
    let window = (0..k.block_count())
        .filter_map(|i| k.view(i))
        .find(|v| v.line > 100 && v.state == BlockState::Current && v.rows > 2)
        .expect("a block of the window");
    let row = window.row + 2;
    let (place, text) = (k.place_of_row(row).expect("a place"), k.text()[row].clone());
    k.extend(row - 300..row - 200);
    let now = k.row_of_place(place).expect("the row of the place");
    assert_eq!(k.text()[now], text, "the place keeps its row of text");
    assert_ne!(now, row, "the rows above the place changed");
}

// DOC-25 (D22-4): after a resize, `extend` makes the blocks that were at its rows current. The
// skim of the blocks above takes rows away, so the same rows can then be of other blocks: a
// second call for the rows makes those current, as the fit of the model does before a draw
// (`fit::FITS`), and the rows are then the ones of a whole render.
#[test]
fn a_second_extend_after_a_resize_makes_its_rows_current() {
    for code in [true, false] {
        let mut lines: Vec<String> = vec![String::new(); 73];
        for (i, l) in [
            (6, "  - [ ] nested task"),
            (7, "  - [ ] nested task"),
            (10, "  - [ ] nested task"),
            (26, "1. numbered **bold**"),
            (27, "prose that wraps at a narrow width of the column"),
            (36, "prose that wraps at a narrow width of the column"),
            (70, "prose that wraps at a narrow width of the column"),
            (72, "# Title"),
        ] {
            lines[i] = l.to_string();
        }
        let new = || {
            if code {
                Kept::code("rs")
            } else {
                Kept::new(true)
            }
        };
        let mut k = new();
        k.open(&src(&lines.join("\n")), 12, 0, (0, 1));
        lines.insert(lines.len() / 2, String::new());
        k.update(&src(&lines.join("\n")), 12, None);
        lines.insert(lines.len() / 3, String::new());
        k.update(&src(&lines.join("\n")), 12, Some(0));
        k.update(&src(&lines.join("\n")), 19, Some(0));
        let mut calls = 0;
        while !k.current_in(50..51) {
            k.extend(50..51);
            calls += 1;
            assert!(
                calls <= 2,
                "code {code}: the rows are not current after two calls"
            );
        }
        let mut whole = new();
        whole.update(&src(&lines.join("\n")), 19, None);
        k.update(&src(&lines.join("\n")), 19, None);
        assert_eq!(
            k.text(),
            whole.text(),
            "code {code}: the rows of a whole render"
        );
    }
}

// DOC-8, DOC-17: a code file has no words, also in its blocks that are not current: a whole
// render of it counts none.
#[test]
fn the_blocks_of_a_code_file_that_are_not_current_have_no_words() {
    let text: String = (0..200)
        .map(|i| format!("let value_{i} = compute(\"text {i}\"); // a note of some words\n"))
        .collect();
    let mut k = Kept::code("rs");
    k.open(&src(&text), 40, 0, (2, 4));
    assert!(
        !k.current_in(150..151),
        "the rows far below the window are not current"
    );
    assert_eq!(k.totals().1, 0, "the words of a code file after its open");
    let edited = text.replacen("value_150", "value_150 /* more words here */", 1);
    k.update(&src(&edited), 40, Some(8));
    assert_eq!(
        k.totals().1,
        0,
        "the words of a code file after an edit below the window"
    );
    assert!(k.words().iter().all(|n| *n == 0));
}

/// The change `change` of `k`, which keeps the blocks at the end from `Remade::to`: they have the
/// rows and the code rows at the end of before, and `to` is not after the block `most`: the blocks
/// after the ones that the change touched (DOC-7, BUDGET-1).
fn keeps_the_end(k: &mut Kept, most: usize, what: &str, change: impl FnOnce(&mut Kept)) {
    let (text, code) = (k.text(), k.code_rows());
    change(k);
    let r = k.remade();
    let count = k.block_count();
    assert!(
        r.from <= r.to && r.to <= count,
        "{what}: the blocks {}..{} of {count}",
        r.from,
        r.to
    );
    assert!(
        r.to <= most,
        "{what}: the blocks {}..{} of {count}",
        r.from,
        r.to
    );
    let start = k.start_of(r.to).1;
    let tail = k.totals().0 - start;
    assert!(
        tail <= text.len(),
        "{what}: the rows at the end are rows of before"
    );
    assert_eq!(
        k.text()[start..],
        text[text.len() - tail..],
        "{what}: the rows at the end"
    );
    assert_eq!(
        k.code_rows()[start..],
        code[code.len() - tail..],
        "{what}: the code rows at the end"
    );
}

// DOC-7, BUDGET-1 (D27-1): an update or a render of a window names the blocks at the end that it
// did not change: an edit, a walk that stops at the limit, a window, a skim of the rest of a code
// file, and an update with no limit; a reader of the rows of before takes the rows of those blocks
// with no compare.
#[test]
fn a_change_names_the_blocks_that_it_kept_at_the_end() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let edited = text.replacen("paragraph 1000 has", "paragraph 1000 now has", 1);
    keeps_the_end(&mut k, 1001, "an edit", |k| {
        k.update(&src(&edited), 40, None)
    });
    let open = opened(&edited, "```");
    keeps_the_end(&mut k, 60, "a fence at the top, up to the limit", |k| {
        k.update(&src(&open), 40, Some(100))
    });
    keeps_the_end(&mut k, 160, "a window", |k| k.extend(200..300));
    keeps_the_end(&mut k, 1560, "a window far down", |k| k.extend(3000..3100));
    keeps_the_end(&mut k, usize::MAX, "no limit", |k| {
        k.update(&src(&open), 40, None)
    });
    let lines: String = (0..5000)
        .map(|i| format!("let value_{i} = compute({i});\n"))
        .collect();
    let mut k = Kept::code("rs");
    keeps_the_end(&mut k, usize::MAX, "an open", |k| {
        k.open(&src(&lines), 120, 0, (40, 80))
    });
    keeps_the_end(&mut k, 170, "a page down", |k| k.extend(80..160));
    keeps_the_end(&mut k, 210, "the next page down", |k| k.extend(120..200));
    let edited = lines.replacen("value_2500 ", "value_2500_more ", 1);
    keeps_the_end(&mut k, 2501, "an edit of a line", |k| {
        k.update(&src(&edited), 120, Some(2600))
    });
}

// DOC-7, BUDGET-1 (D27-1): a change that the editor names wider than the lines that changed keeps
// an old block before new lines that are not rendered, or before an old block that it takes away:
// the blocks at the end that the update names as kept start after those lines and that block.
#[test]
fn a_wide_change_names_only_the_blocks_after_it_as_kept() {
    let lines: Vec<String> = (0..300).map(|i| format!("let value_{i} = {i};")).collect();
    let open = |lines: &[String]| {
        let mut k = Kept::code("rs");
        k.update_lines(lines, None, 120, None);
        k
    };
    // The line 201 again and a new line after the line 200; the editor names the old line 201 as
    // changed into the three lines.
    let mut put = lines.clone();
    put.splice(201..201, [lines[201].clone(), "let new = 0;".to_string()]);
    let mut k = open(&lines);
    keeps_the_end(&mut k, usize::MAX, "new lines", |k| {
        k.update_lines(&put, Some((201, 98)), 120, Some(10))
    });
    // The line 201 is the line 202; the editor names the old line 201 as taken away.
    let mut twice = lines.clone();
    twice[201] = lines[202].clone();
    let mut gone = twice.clone();
    gone.remove(201);
    let mut k = open(&twice);
    keeps_the_end(&mut k, usize::MAX, "a line taken away", |k| {
        k.update_lines(&gone, Some((201, 98)), 120, Some(10))
    });
}

// BUDGET-1, DOC-25, DOC-10: a window past the rows that are current, as a page down in a long note
// in read mode asks for, walks only the blocks of the window: the blocks after it stay in their
// places, and the work does not grow with the length of the note.
#[test]
fn a_window_walks_only_its_own_blocks() {
    let taken = |n: usize, rows: Range<usize>| {
        let mut k = Kept::new(true);
        k.update(&src(&paragraphs(n)), 40, Some(100));
        let before = super::walk::blocks_taken();
        k.extend(rows);
        super::walk::blocks_taken() - before
    };
    let (short, long) = (taken(2_000, 140..188), taken(20_000, 140..188));
    assert!(
        short <= 100,
        "the blocks of the window and its margin: {short}"
    );
    assert_eq!(short, long, "the same work in a note ten times as long");
}

/// The blocks and the sums that the window `rows` of a note of `n` paragraphs, opened at its first
/// screen, looks at, with the paragraphs of the note; the window is checked against a new parse.
fn window_work(n: usize, rows: impl Fn(usize) -> Range<usize>) -> usize {
    let text = opened(&paragraphs(n), "```");
    let mut k = Kept::new(true);
    k.update(&src(&text), 40, Some(100));
    let rows = rows(k.totals().0);
    let before = super::worked();
    k.extend(rows.clone());
    let work = super::worked() - before;
    assert!(
        k.current_in(rows.clone()),
        "the rows of the window are current"
    );
    window_is_whole(&k, &text, rows);
    work
}

// BUDGET-1, DOC-25, DOC-10: a page down in a long note looks at the blocks and the sums of its
// window: the count of the words and the sums of the blocks after it stay, with no look at them.
#[test]
fn a_page_down_looks_only_at_its_window() {
    let page = |_| 140..188;
    let (short, long) = (window_work(2_000, page), window_work(20_000, page));
    assert!(
        short <= 200,
        "the blocks and the sums of the window: {short}"
    );
    assert_eq!(short, long, "the same work in a note ten times as long");
}

// BUDGET-1, D16-8, DOC-25: the end of a long note renders its last rows from the states at the
// start of their blocks that the count of the words found, with no walk and no skim of the blocks
// above them: the rows are the final rows at once, and the work does not grow with the length.
#[test]
fn the_end_of_a_long_note_looks_only_at_its_window() {
    let end = |rows: usize| rows - 96..rows;
    let (short, long) = (window_work(2_000, end), window_work(20_000, end));
    assert!(
        short <= 300,
        "the blocks and the sums of the window: {short}"
    );
    assert_eq!(short, long, "the same work in a note ten times as long");
}

// DOC-25, DOC-17: after an edit that opens a fence above, the end of the note renders its last
// block too, also one that has no rows before the render: its rows are the rows of a new parse.
#[test]
fn the_end_renders_a_last_block_of_no_rows() {
    let text = format!("{}#tag #other\n", paragraphs(400));
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let t = k.totals().0;
    k.extend(t - 48..t);
    let last = k.view(k.block_count() - 1).expect("the last block");
    let whole = fresh(&open, 40);
    let want = whole
        .view(whole.block_count() - 1)
        .expect("the last block of a new parse");
    assert_eq!(
        (last.state, last.text),
        (BlockState::Current, want.text),
        "the last block of the window"
    );
    assert_eq!(
        k.text().last(),
        whole.text().last(),
        "the last row is the row of a new parse"
    );
}

/// The blocks and the sums that `key` looks at, and the blocks that its walks take and render, in
/// a note of `n` paragraphs with a fence opened after its fourth paragraph, after End: the last
/// rows render from the states that the count of the words found (D16-8). `key` gets the text and
/// the rows of the note; the rows that it names are checked against a new parse at `width`.
fn work_after_end(
    n: usize,
    width: usize,
    key: impl Fn(&mut Kept, &str, usize) -> (String, Range<usize>),
) -> usize {
    let text = opened(&paragraphs(n), "```");
    let mut k = Kept::new(true);
    k.update(&src(&text), 40, Some(100));
    let t = k.totals().0;
    k.extend(t - 96..t);
    let before = (super::worked(), super::walk::blocks_taken(), k.renders());
    let (now, rows) = key(&mut k, &text, t);
    let work = super::worked() + super::walk::blocks_taken() + k.renders()
        - before.0
        - before.1
        - before.2;
    let rows = rows.start..rows.end.min(k.totals().0);
    assert!(
        k.current_in(rows.clone()),
        "the rows of the window are current"
    );
    let whole = fresh(&now, width);
    let last = (k.blocks_in(rows.clone()).start..k.block_count())
        .filter_map(|i| k.view(i))
        .filter(|v| rows.contains(&v.row));
    for v in last {
        let w = whole
            .view(
                whole
                    .block_of_line(v.line)
                    .expect("the block of a new parse"),
            )
            .expect("a view");
        assert_eq!(
            (v.line, v.lines, v.at, v.text),
            (w.line, w.lines, w.at, w.text),
            "a block of the window is the block of a new parse"
        );
    }
    assert_eq!(k.totals().1, whole.totals().1, "the words of a new parse");
    work
}

/// The work of `key` after End in a short note and in a note ten times as long: the same.
fn same_work_at_the_end(
    width: usize,
    key: impl Fn(&mut Kept, &str, usize) -> (String, Range<usize>),
    what: &str,
) {
    let (short, long) = (
        work_after_end(2_000, width, &key),
        work_after_end(20_000, width, &key),
    );
    assert!(
        short <= 400,
        "{what}: the blocks and the sums of the window: {short}"
    );
    assert_eq!(
        short, long,
        "{what}: the same work in a note ten times as long"
    );
}

// BUDGET-1, DOC-25 (A6R-1): at the end of a long note, a new head (the recap shown or hidden) is a
// new key of the same text: the rows of the window are made current with no walk, and the work
// does not grow with the length of the note.
#[test]
fn a_new_head_at_the_end_looks_only_at_its_window() {
    same_work_at_the_end(
        40,
        |k, text, t| {
            let taken = super::walk::blocks_taken();
            k.skim_above(t - 140);
            k.update(&src(text), 40, Some(t + 96));
            assert_eq!(super::walk::blocks_taken(), taken, "no walk");
            (text.to_string(), t - 96..t)
        },
        "a new head",
    );
}

// BUDGET-1, DOC-25, DOC-17 (A6R-1): a resize at the end of a long note wraps only the blocks of
// its window again, from the states at their start, at the new width.
#[test]
fn a_resize_at_the_end_looks_only_at_its_window() {
    same_work_at_the_end(
        30,
        |k, text, t| {
            k.skim_above(t - 140);
            k.update(&src(text), 30, Some(t + 96));
            (text.to_string(), k.totals().0 - 96..k.totals().0)
        },
        "a resize",
    );
}

// BUDGET-1, DOC-7, DOC-25 (A6R-6): write mode and the way back at the end of a long note: the lines
// of the editor with no change (`i`, Esc), and a typed key in the last paragraph, make the rows of
// the window current with no walk over the blocks above them.
#[test]
fn write_mode_at_the_end_looks_only_at_its_window() {
    let lines = |text: &str| text.lines().map(String::from).collect::<Vec<_>>();
    same_work_at_the_end(
        40,
        |k, text, t| {
            k.skim_above(t - 140);
            k.update_lines(&lines(text), None, 40, Some(t + 96));
            (text.to_string(), t - 96..t)
        },
        "write mode",
    );
    same_work_at_the_end(
        40,
        |k, text, t| {
            let mut typed = lines(text);
            let last = typed.len() - 1;
            typed[last - 2].push('x');
            k.skim_above(t - 140);
            k.update_lines(&typed, Some((last - 2, 2)), 40, Some(t + 96));
            (typed.join("\n") + "\n", t - 96..t)
        },
        "a typed key",
    );
}

// BUDGET-1, DOC-25 (A6R-4): an edit that changes the state of the blocks after it walks up to the
// limit, and the old blocks after the limit stay at their places with one splice: the walk takes no
// more of them in a note ten times as long.
#[test]
fn the_walk_keeps_the_blocks_after_the_limit_with_one_splice() {
    let taken = |n: usize| {
        let text = paragraphs(n);
        let mut k = fresh(&text, 40);
        let before = super::walk::blocks_taken();
        k.update(&src(&opened(&text, "```")), 40, Some(100));
        assert!(
            k.stale().is_some(),
            "the blocks after the limit are not current"
        );
        super::walk::blocks_taken() - before
    };
    let (short, long) = (taken(2_000), taken(20_000));
    assert!(short <= 100, "the blocks up to the limit: {short}");
    assert_eq!(short, long, "the same walk in a note ten times as long");
}

// DOC-7, BUDGET-1 (A6R-12): the delete of the first line of a code file takes its block away: the
// update changes no block between its ends, and the count of the blocks. The change since the anchor
// of a reader takes it in, also after a later update of the same text: no block keeps its place.
#[test]
fn a_block_taken_away_stays_in_the_change_since_the_anchor() {
    let lines: String = (0..500)
        .map(|i| format!("let value_{i} = compute({i});\n"))
        .collect();
    let mut k = Kept::code("rs");
    k.update(&src(&lines), 120, None);
    k.anchor_rows();
    let (anchor, count) = (k.remade().number, k.block_count());
    let gone = lines.replacen("let value_0 = compute(0);\n", "", 1);
    k.update(&src(&gone), 120, None);
    let r = k.remade();
    assert_eq!(
        (r.from, r.to),
        (0, 0),
        "the update changes no block between its ends"
    );
    assert_eq!(k.block_count(), count - 1, "the update takes a block away");
    k.update(&src(&gone), 120, None);
    assert_eq!(
        k.remade().number,
        anchor + 2,
        "two updates since the anchor: {:?}",
        k.remade()
    );
    let since = k
        .remade_since(anchor)
        .expect("the change since the anchor is known");
    assert_eq!(
        since.from, 0,
        "no block stays at its place of the anchor: {since:?}"
    );
}
