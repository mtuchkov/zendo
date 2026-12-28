//! A property of the line ends of write mode over the kinds of block and the places of the
//! cursor: after `write.newline`, the text before the cursor and the text after it never show on
//! one line of read mode again: not while the user types, not when the line wraps (NOTE-29), not
//! after a save, an undo, a redo, a new open of the file or a leave of the empty line (TEXT-8,
//! TEXT-9, TEXT-12, TEXT-19 to TEXT-27).
use super::Editor;
use crate::text::markdown;
use proptest::prelude::{ProptestConfig, prop, prop_assert, proptest};
use proptest::test_runner::RngSeed;
use zendo_test_support::testing;

/// The kinds of block: paragraph, heading, quote, bullet, numbered and task item, a later
/// paragraph of an item, code, front matter, table, a list that ends with an empty item, a quote
/// that ends with an empty quote line.
const KINDS: u8 = 12;

/// The width of the text column while the user types: the line wraps (NOTE-29).
const COLUMN: usize = 24;

/// A text of blocks, with the place of each word of the block under test.
struct Doc {
    lines: Vec<String>,
    /// The words of the block under test: (row, first char, char after the last).
    words: Vec<(usize, usize, usize)>,
    /// The rows of the empty lines before and after the block, and the last word before it and
    /// the first word after it.
    gaps: Vec<(usize, Option<String>, Option<String>)>,
}

/// The lines of a block of the kind `kind` with the words `words`, `per` words on each line;
/// the place of each word, as (line, first char).
fn block(kind: u8, words: &[String], per: usize) -> (Vec<String>, Vec<(usize, usize)>) {
    let (first, rest, top, bottom): (&str, &str, Vec<&str>, Vec<&str>) = match kind {
        1 => ("## ", "", vec![], vec![]),
        2 => ("> ", "> ", vec![], vec![]),
        3 => ("- ", "  ", vec![], vec![]),
        4 => ("3. ", "   ", vec![], vec![]),
        5 => ("- [ ] ", "      ", vec![], vec![]),
        6 => ("  ", "  ", vec!["- item", ""], vec![]),
        7 => ("", "", vec!["```"], vec!["```"]),
        8 => ("key: ", "  ", vec!["---"], vec!["---"]),
        9 => ("| ", "| ", vec!["| h | i |", "| - | - |"], vec![]),
        10 => ("- ", "  ", vec![], vec!["- "]),
        11 => ("> ", "> ", vec![], vec![">", "> "]),
        _ => ("", "", vec![], vec![]),
    };
    let per = match kind {
        1 => words.len(),
        9 => 2,
        _ => per,
    };
    let mut lines: Vec<String> = top.iter().map(|l| l.to_string()).collect();
    let mut places = Vec::new();
    for (i, chunk) in words.chunks(per).enumerate() {
        let mut line = (if i == 0 { first } else { rest }).to_string();
        for (k, w) in chunk.iter().enumerate() {
            let sep = if kind == 9 { " | " } else { " " };
            if k > 0 {
                line.push_str(sep);
            }
            places.push((lines.len(), line.chars().count()));
            line.push_str(w);
        }
        if kind == 9 {
            line.push_str(if chunk.len() == 1 { " | z |" } else { " |" });
        }
        lines.push(line);
    }
    lines.extend(bottom.iter().map(|l| l.to_string()));
    (lines, places)
}

/// The text: a block before (none, a paragraph or a list), the block under test, a block after,
/// with `gap` empty lines between the blocks.
fn doc(kind: u8, n: usize, per: usize, around: (u8, u8), gap: usize) -> Doc {
    let words = |p: &str, n: usize| (0..n).map(|i| format!("{p}{i}x")).collect::<Vec<_>>();
    let other = |k: u8, p: &str| match k {
        1 => vec![format!("{p}0x {p}1x")],
        2 => vec![format!("- {p}0x"), format!("- {p}1x")],
        _ => vec![],
    };
    let before = if kind == 8 {
        vec![]
    } else {
        other(around.0, "b")
    };
    let after = other(around.1, "a");
    let mut lines = before.clone();
    let mut gaps = Vec::new();
    if !before.is_empty() {
        lines.extend(vec![String::new(); gap]);
    }
    let start = lines.len();
    let target = words("w", n);
    let (body, places) = block(kind, &target, per);
    lines.extend(body);
    let first = Some(target[0].clone());
    let last = target.last().cloned();
    // The empty item or the empty quote line that ends the block is a place of the cursor too.
    let ends = (kind >= 10).then(|| lines.len() - 1);
    if !before.is_empty() {
        gaps.push((start - gap, Some("b1x".to_string()), first));
    }
    // The text after an empty item or an empty quote line may stand right under it.
    let gap_after = if kind >= 10 { gap - 1 } else { gap };
    if !after.is_empty() {
        if gap_after > 0 {
            gaps.push((lines.len(), last.clone(), Some("a0x".to_string())));
        }
        lines.extend(vec![String::new(); gap_after]);
        lines.extend(after.iter().cloned());
    }
    if let Some(row) = ends {
        let next = (!after.is_empty()).then(|| "a0x".to_string());
        gaps.push((row, last, next));
    }
    let words = places
        .iter()
        .zip(&target)
        .map(|((row, col), w)| (start + row, *col, *col + w.len()))
        .collect();
    Doc { lines, words, gaps }
}

/// The place of the cursor: (row, col), the last word before it and the first word after it.
type Place = ((usize, usize), Option<String>, Option<String>);

/// The place `pick` of the cursor in `d`: the start, a place between two words, the end, or an
/// empty line beside the block.
fn place(d: &Doc, pick: usize, at_end: bool) -> Place {
    let word = |i: usize| Some(format!("w{i}x"));
    let n = d.words.len();
    let choices = n + 1 + d.gaps.len();
    match pick % choices {
        0 => ((d.words[0].0, d.words[0].1), None, word(0)),
        k if k < n => {
            let (prev, next) = (d.words[k - 1], d.words[k]);
            let at = if prev.0 != next.0 && at_end {
                (prev.0, d.lines[prev.0].chars().count())
            } else {
                (next.0, next.1)
            };
            (at, word(k - 1), word(k))
        }
        k if k == n => {
            let (row, ..) = d.words[n - 1];
            ((row, d.lines[row].chars().count()), word(n - 1), None)
        }
        k => {
            let (row, before, after) = d.gaps[k - n - 1].clone();
            ((row, 0), before, after)
        }
    }
}

/// The text of each row of read mode.
fn read_rows(text: &str) -> Vec<String> {
    markdown::inked(&markdown::plain(text), 300, false)
        .lines
        .iter()
        .map(|row| row.pieces().into_iter().map(|p| p.0).collect())
        .collect()
}

/// No row of read mode holds both a word of `a` and a word of `b`.
fn apart(text: &str, a: &[String], b: &[String]) -> bool {
    read_rows(text).iter().all(|row| {
        let has = |ws: &[String]| row.split_whitespace().any(|t| ws.iter().any(|w| t == w));
        !(has(a) && has(b))
    })
}

fn empty_lines(lines: &[String]) -> usize {
    lines.iter().filter(|l| l.trim().is_empty()).count()
}

/// The most empty lines in a row.
fn longest_run(lines: &[String]) -> usize {
    lines
        .iter()
        .scan(0, |run, l| {
            *run = if l.trim().is_empty() { *run + 1 } else { 0 };
            Some(*run)
        })
        .max()
        .unwrap_or(0)
}

/// Type `s` as the user types it in write mode: each char, and the wrap of the line (NOTE-29).
fn type_text(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.type_char(c);
        e.hard_wrap(COLUMN);
        e.commit();
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 400,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // TEXT-8, TEXT-9, TEXT-12, TEXT-19 to TEXT-26: after `write.newline`, the text before the
    // cursor and the text after it, and the text that the user types then, show apart in read
    // mode: while the line wraps, after a save, an undo and a redo, and in the file opened again.
    #[test]
    fn a_new_line_keeps_the_text_before_and_after_apart(
        kind in 0..KINDS,
        n in 1usize..6,
        per in 1usize..4,
        around in (0u8..3, 0u8..3),
        pick in 0usize..16,
        at_end in prop::bool::ANY,
    ) {
        let d = doc(kind, n, per, around, 1);
        let ((row, col), before, after) = place(&d, pick, at_end);
        let mut e = Editor::new(&d.lines.join("\n"));
        (e.row, e.col) = (row, col);
        e.newline();
        e.commit();
        let split = e.text();
        let before: Vec<String> = before.into_iter().collect();
        let after: Vec<String> = after.into_iter().collect();
        prop_assert!(apart(&split, &before, &after), "split {split:?}");
        let typed: Vec<String> = (0..8).map(|i| format!("t{i}y")).collect();
        type_text(&mut e, &typed.join(" "));
        let text = e.text();
        prop_assert!(apart(&text, &before, &typed), "typed {text:?}");
        prop_assert!(apart(&text, &before, &after), "typed {text:?}");
        let (saved, _) = e.saved_text();
        let opened = Editor::new(saved.as_str()).text();
        prop_assert!(apart(&opened, &before, &typed), "opened {opened:?}");
        prop_assert!(apart(&opened, &before, &after), "opened {opened:?}");
        for _ in 0..64 {
            if e.text() == split || !e.undo() {
                break;
            }
        }
        prop_assert!(e.text() == split, "undo {:?}", e.text());
        prop_assert!(apart(&e.text(), &before, &after), "undo {:?}", e.text());
        while e.redo() {}
        prop_assert!(e.text() == text, "redo {:?}", e.text());
    }

    // TEXT-27: when the cursor leaves the empty line that `write.newline` made, the empty lines
    // that it added go, and the empty lines of the user stay; the text before and after stays
    // apart. Between the blocks are one or two empty lines.
    #[test]
    fn a_left_empty_line_keeps_the_text_apart(
        gap in 1usize..3,
        moved in 0u8..4,
        kind in 0..KINDS,
        n in 1usize..6,
        per in 1usize..4,
        around in (0u8..3, 0u8..3),
        pick in 0usize..16,
        at_end in prop::bool::ANY,
    ) {
        let d = doc(kind, n, per, around, gap);
        let ((row, col), before, after) = place(&d, pick, at_end);
        let mut e = Editor::new(&d.lines.join("\n"));
        (e.row, e.col) = (row, col);
        e.newline();
        // The cursor goes one line up or down, or to the first or the last line.
        let last = e.lines.len() - 1;
        e.row = match (moved, e.row) {
            (0, row) if row > 0 => row - 1,
            (1, row) if row < last => row + 1,
            (2, row) if row > 0 => 0,
            (_, row) => if row < last { last } else { 0 },
        };
        e.col = 0;
        e.leave_made_line();
        let before: Vec<String> = before.into_iter().collect();
        let after: Vec<String> = after.into_iter().collect();
        prop_assert!(apart(&e.text(), &before, &after), "left {:?}", e.text());
        // The empty lines of the user stay, and no run of empty lines is longer than in the text
        // before, or than the one empty line of the cursor.
        let (count, run) = (empty_lines(&d.lines), longest_run(&d.lines));
        prop_assert!(empty_lines(&e.lines) >= count, "lost an empty line {:?}", e.text());
        prop_assert!(longest_run(&e.lines) <= run.max(1), "empty lines {:?}", e.text());
    }
}
