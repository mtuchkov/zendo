use super::{
    Ink, Mark, Rendered, TABLE_STRIPE, diff_lines, inline, new_text, plain, render, render_live,
};
use crate::core::shared::theme;
use crate::core::shared::theme::{THEMES, Theme};
use crate::text::code;
use ratatui_core::style;
use ratatui_core::style::Modifier;
use ratatui_core::text::Line;
use std::time::Duration;
use unicode_width::UnicodeWidthStr;
use zendo_test_support::testing;

fn text(l: &Line) -> String {
    l.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn wraps_at_width_with_hanging_indent() {
    let src = plain("- one two three four five six seven eight nine ten");
    let r = render(&src, 20, &THEMES[0], false);
    let lines: Vec<String> = r.lines.iter().map(text).collect();
    assert!(lines.len() > 1, "{lines:?}");
    assert!(lines[0].starts_with("• one"));
    assert!(lines[1].starts_with("  "));
    assert!(
        lines.iter().all(|l| l.trim_end().width() <= 20),
        "{lines:?}"
    );
}

// NOTE-52 (#74): the title line is a heading of the text in its place, as every other heading.
#[test]
fn the_title_shows_in_its_place_and_code_is_padded() {
    let src = plain("# Title\n\ntext\n```\nlet x = 1;\n```");
    let r = render(&src, 30, &THEMES[0], true);
    let lines: Vec<String> = r.lines.iter().map(text).collect();
    assert_eq!(lines[0].trim(), "Title", "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("let x = 1;") && l.width() == 30),
        "{lines:?}"
    );
}

// NOTE-52, NOTE-2 (#74): no heading of the text is hidden: the first `# ` line after the front
// matter, a second `# ` line and a heading of a lower level each have their row, in the order of
// the file, under the rows of the front matter.
#[test]
fn every_heading_shows_in_its_place_after_front_matter() {
    let src = plain("---\ntitle: x\n---\n# other\n\n# zendo\n\n## part\n\ntext");
    let r = render(&src, 30, &THEMES[0], true);
    let lines: Vec<String> = r.lines.iter().map(|l| text(l).trim().to_string()).collect();
    let at = |s: &str| {
        let found: Vec<usize> = (0..lines.len()).filter(|k| lines[*k] == s).collect();
        assert_eq!(found.len(), 1, "one row `{s}`: {lines:?}");
        found[0]
    };
    let rows = [
        at("title: x"),
        at("other"),
        at("zendo"),
        at("part"),
        at("text"),
    ];
    assert!(rows.windows(2).all(|p| p[0] < p[1]), "in order: {lines:?}");
}

// LENGTH-4, NOTE-52 (#74): the title line, the first line with text after the front matter, shows as
// a heading and counts no words; a second `# ` line and the prose count theirs.
#[test]
fn the_title_shows_and_counts_no_words() {
    for (src, title, rest) in [
        (
            "---\ntitle: x\n---\n# other title\n\n# zendo\n\none two",
            "other title",
            3,
        ),
        ("# other title\n\none two three", "other title", 3),
        ("one\n\n# zendo", "zendo", 2),
    ] {
        let r = super::inked(&plain(src), 30, true);
        let rows: Vec<(String, usize)> = r
            .lines
            .iter()
            .map(|l| l.text.trim().to_string())
            .zip(r.words.iter().copied())
            .collect();
        let shown = rows.iter().find(|(t, _)| t == title).map(|r| r.1);
        let first = !src.starts_with("one");
        assert_eq!(
            shown,
            Some(usize::from(!first)),
            "the row `{title}` of {src:?}: {rows:?}"
        );
        assert_eq!(
            r.words.iter().sum::<usize>(),
            rest,
            "the words of {src:?}: {rows:?}"
        );
    }
}

#[test]
fn inline_links_and_code() {
    let spans = inline(
        "see [[outbox-pattern]] and `order_log` WHEN done",
        Ink::default(),
    );
    let s: String = spans.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(s, "see outbox-pattern and  order_log  WHEN done");
}

/// The rows of the markdown `src` rendered at `width` in the first theme, as text.
fn table_rows(src: &str, width: usize) -> Vec<String> {
    render(&plain(src), width, &THEMES[0], false)
        .lines
        .iter()
        .map(text)
        .collect()
}

#[test]
fn bold_italic_underline_and_tables_render() {
    let t = THEMES[0];
    let spans = inline(
        "a *b* _c_ snake_case **d** ***e*** <u>f</u>",
        Ink::default(),
    );
    let style_of = |w: &str| {
        spans
            .iter()
            .find(|s| s.0 == w)
            .map(|s| s.1.ink.style(&t).add_modifier)
            .unwrap_or_else(|| panic!("{w}: {spans:?}"))
    };
    assert!(style_of("b").contains(Modifier::ITALIC) && style_of("c").contains(Modifier::ITALIC));
    assert!(
        style_of("d").contains(Modifier::BOLD)
            && style_of("e").contains(Modifier::BOLD | Modifier::ITALIC)
    );
    assert!(style_of("f").contains(Modifier::UNDERLINED));
    assert!(
        spans.iter().any(|s| s.0.contains("snake_case")),
        "a _ inside a word stays"
    );
    let r = render(
        &plain("| a | b |\n|---|--:|\n| one | 2 |\n| two words here | 30 |"),
        30,
        &t,
        false,
    );
    let text: Vec<String> = r.lines.iter().map(text).collect();
    assert!(
        text[0].starts_with('┌') && text.last().unwrap().starts_with('└'),
        "{text:#?}"
    );
    assert!(text.iter().all(|l| l.width() <= 30), "fits: {text:#?}");
    assert!(
        text.iter().any(|l| l.contains("│  2 │")),
        "right aligned: {text:#?}"
    );
    let rows = table_rows(
        "| a | text |\n|---|---|\n| x | When a visit that counts ends, the system shall keep the text |",
        30,
    );
    let w0 = rows[0].width();
    assert!(
        rows.iter().all(|l| l.width() == w0),
        "every row of a table is as wide as its border: {rows:#?}"
    );
    assert_eq!(
        r.rows,
        vec![1, 2, 3, 4],
        "each source row knows its rendered row"
    );
    // Inline code that wraps keeps the borders in place.
    for w in [30, 34, 40, 46, 52] {
        let rows = table_rows(
            "| Run | How |\n|---|---|\n| one | LangGraph receives it as `configurable.thread_id`. For a Job, `jobs.thread_id` stores the Execution thread ID. |",
            w,
        );
        let w0 = rows[0].width();
        assert!(
            rows.iter()
                .all(|l| l.width() == w0 && l.ends_with(['┐', '┤', '│', '┘'])),
            "width {w}: {rows:#?}"
        );
        assert!(
            rows.iter()
                .all(|l| !l.contains("│  c") && !l.contains("│  j")),
            "no pad space at the start of a cell row: {rows:#?}"
        );
    }
}

#[test]
fn hard_wrapped_paragraphs_and_items_are_rewrapped() {
    let src = plain(
        "Most tools push you\nto the extremes. A doc\neditor leaves you alone.\n\n- one item that\n  goes on here\n- two\n\n> a quote\n> more\n\nhard break  \nnext line\n\n| a | b |\n| c | d |",
    );
    let r = render(&src, 80, &THEMES[0], false);
    let lines: Vec<String> = r.lines.iter().map(text).collect();
    assert_eq!(
        lines[0],
        "Most tools push you to the extremes. A doc editor leaves you alone."
    );
    assert_eq!(lines[2], "• one item that goes on here");
    assert_eq!(lines[3], "• two");
    assert!(lines[5].ends_with("a quote more"), "{lines:?}");
    assert!(
        lines.iter().any(|l| l.trim_end() == "hard break"),
        "{lines:?}"
    );
    assert!(lines.iter().any(|l| l == "next line"));
    assert!(
        lines.iter().any(|l| l.contains("| a | b |"))
            && lines.iter().any(|l| l.contains("| c | d |"))
    );
    // Each source line still maps to a row: the row of its paragraph.
    assert_eq!(r.rows.len(), src.len());
    assert_eq!((r.rows[0], r.rows[1], r.rows[2]), (0, 0, 0));
}

#[test]
fn front_matter_and_code_stay_as_they_are() {
    let src = plain("---\ntitle: x\ndate: 2026\n---\n\n```\nlet a = 1;\nlet b = 2;\n```");
    let r = render(&src, 60, &THEMES[0], false);
    let lines: Vec<String> = r.lines.iter().map(text).collect();
    assert_eq!(&lines[..4], &["---", "title: x", "date: 2026", "---"]);
    assert!(
        lines.iter().any(|l| l.contains("let a = 1;"))
            && lines.iter().any(|l| l.contains("let b = 2;"))
    );
}

#[test]
fn diff_marks_added_lines() {
    let d = diff_lines("a\nb\n", "a\nx\nb\n");
    assert_eq!(
        d,
        vec![
            ("a".into(), Mark::None),
            ("x".into(), Mark::Added),
            ("b".into(), Mark::None)
        ]
    );
}

// NOTE-32: each row of a joined paragraph knows where it starts in the source: line and char.
#[test]
fn rows_know_their_start_in_the_source() {
    let src = plain("aaa bbb\nccc **ddd**\neee\n\n- one two three four");
    let r = render_live(&src, 12, &THEMES[0], Some(1));
    let lines: Vec<String> = r.lines.iter().map(text).collect();
    assert_eq!(
        lines[0].trim_end(),
        "aaa bbb ccc",
        "the cursor line does not break the paragraph: {lines:?}"
    );
    assert_eq!(r.starts[0], Some((0, 0)));
    assert_eq!(
        r.starts[1],
        Some((1, 4)),
        "the markup goes with its word: {lines:?}"
    );
    let item = lines.iter().position(|l| l.starts_with("• one")).unwrap();
    assert_eq!(r.starts[item], Some((4, 0)));
    assert_eq!(r.starts[item + 1].map(|s| s.0), Some(4));
}

// NOTE-34: the body rows of a table alternate two backgrounds of the tone of the page.
#[test]
fn table_rows_alternate_backgrounds() {
    let t = THEMES[0];
    let r = render(
        &plain("| a | b |\n|---|---|\n| one | 1 |\n| two | 2 |\n| three | 3 |\n| four | 4 |"),
        30,
        &t,
        false,
    );
    let bg = |row: usize| -> Vec<Option<style::Color>> {
        r.lines[row]
            .spans
            .iter()
            .filter(|s| !s.content.is_empty())
            .map(|s| s.style.bg)
            .collect()
    };
    let stripe = theme::mix(t.bg, t.fg, TABLE_STRIPE);
    // Rows: 0 top border, 1 head, 2 rule, 3..=6 body, 7 bottom border.
    for row in [0, 1, 2, 3, 5, 7] {
        assert!(
            bg(row).iter().all(Option::is_none),
            "row {row} keeps the page background: {:?}",
            r.lines[row]
        );
    }
    for row in [4, 6] {
        assert!(
            bg(row).iter().all(|b| *b == Some(stripe)),
            "row {row} is striped: {:?}",
            r.lines[row]
        );
    }
    use ratatui_core::style::Color;
    let (Color::Rgb(r0, g0, b0), Color::Rgb(r1, g1, b1)) = (t.bg, stripe) else {
        panic!("rgb theme")
    };
    let delta = [r0.abs_diff(r1), g0.abs_diff(g1), b0.abs_diff(b1)];
    assert!(
        delta.iter().all(|d| (4..=24).contains(d)),
        "the same tone, a small step from the page: {delta:?}"
    );
}

// NOTE-34, FLOAT-16: the render cache tells apart two themes that differ only in the page color, so
// the stripes of a table follow the page: the float and its theme share a name and a code panel.
#[test]
fn the_cache_tells_apart_themes_with_another_page() {
    let src = plain("| a | b |\n|---|---|\n| one | 1 |\n| two | 2 |");
    let t = THEMES[0];
    let other = Theme {
        bg: style::Color::Rgb(90, 40, 40),
        ..t
    };
    let stripe = |t: &Theme| {
        render(&src, 30, t, false).lines[4]
            .spans
            .iter()
            .find_map(|s| s.style.bg)
    };
    assert_eq!(stripe(&t), Some(theme::mix(t.bg, t.fg, TABLE_STRIPE)));
    assert_eq!(
        stripe(&other),
        Some(theme::mix(other.bg, other.fg, TABLE_STRIPE)),
        "the stripe of the other page"
    );
}

// DOC-2, DOC-3, DOC-8: the theme changes the colors, not the rows: the geometry of a document (the
// text of its rows, the row of each source line, the words of each row) is the same in each theme,
// for markdown with tabs and a table wider than the column, and for a code file, so the model can
// keep it, and the view styles it.
#[test]
fn each_theme_has_the_rows_of_the_geometry() {
    let doc = "# Title\n\nA paragraph with **bold**, `code` and a [link](http://x.y) that wraps at the width of the column.\n\n- an item\n  - a sub item\n\n> a quote\n\n```rust\nfn main() {\n\tprintln!(\"x\");\n}\n```\n\ta tab\there\n\n| a | b | a wide column of the table | and one more wide column |\n|---|---|---|---|\n| 1 | 2 | three | four |\n";
    let code: Vec<String> = [
        "fn main() {",
        "\tlet x = \"a long string that wraps at the width of the column\";",
        "}",
    ]
    .map(String::from)
    .to_vec();
    let geometry = |r: Rendered| {
        (
            r.lines.iter().map(text).collect::<Vec<_>>(),
            r.rows,
            r.words,
        )
    };
    let rows = |t: &Theme| {
        (
            geometry(render(&plain(doc), 30, t, true)),
            geometry(code::render(&code, "rs", 30, t)),
        )
    };
    let first = rows(&THEMES[0]);
    assert!(
        first.0.0.iter().any(|row| row.contains("wide")) && first.1.0.len() > code.len(),
        "the table and the code wrap: {first:#?}"
    );
    for t in THEMES.iter() {
        assert_eq!(rows(t), first, "the rows of a theme");
    }
}

// BUDGET-1: a paragraph of 4,000 lines with no blank line renders in time: the lines join in
// linear time (a join copied the whole paragraph for each line).
#[test]
fn a_long_paragraph_renders_in_linear_time() {
    let text: String = (0..4000)
        .map(|n| format!("line {n} of one long paragraph\n"))
        .collect();
    in_time("the paragraph", 5, || {
        let r = render(&plain(&text), 80, &THEMES[0], false);
        assert!(
            r.lines.len() > 1000,
            "the paragraph wraps: {}",
            r.lines.len()
        );
    });
}

/// `render` runs within `secs` seconds. A bound on the time of a run: the first of at most three
/// runs within it counts (AGENTS.md, Tests).
fn in_time(what: &str, secs: u64, mut render: impl FnMut()) {
    testing::within_three_runs_now(|| {
        let started = testing::now();
        render();
        testing::over(what, testing::since(started), Duration::from_secs(secs))
    });
}

// BUDGET-1: a long paragraph with marks on each line renders in time too: a mark looks at the rest
// of the line with no copy of it, and a closing mark that is not there is looked for once.
#[test]
fn a_long_paragraph_with_marks_renders_in_linear_time() {
    for line in [
        "`code` and **bold** {n}",
        "a * b * c {n}",
        "snake_case a < b {n}",
        "[x] and [y] {n}",
    ] {
        let text: String = (0..4000)
            .map(|n| format!("{}\n", line.replace("{n}", &n.to_string())))
            .collect();
        in_time(line, 3, || {
            let r = render(&plain(&text), 80, &THEMES[0], false);
            assert!(r.lines.len() > 400, "{line}: {}", r.lines.len());
        });
    }
    // Brackets on each line, and one `](` at the end with no `)`: a closing mark is looked for
    // once, found or not.
    // Each part of the memo: a closing mark that is missing, and one that was found ahead.
    for end in ["", "[last]("] {
        let mut text: String = (0..16000).map(|n| format!("[x] and [y] {n}\n")).collect();
        text.push_str(end);
        in_time(&format!("brackets, end {end:?}"), 3, || {
            drop(render(&plain(&text), 80, &THEMES[0], false))
        });
    }
}

// BUDGET-1, NOTE-31: a long quote renders with the start of each row in linear time: the bar of
// each row matches no source char, and the far look for it does not scan the quote each time.
#[test]
fn a_long_quote_renders_its_starts_in_linear_time() {
    let text: String = (0..8000)
        .map(|n| format!("> line {n} of one long quote\n"))
        .collect();
    in_time("the quote", 3, || {
        let r = render_live(&plain(&text), 80, &THEMES[0], None);
        assert_eq!(r.starts.len(), r.lines.len());
    });
}

// BUDGET-1, NOTE-31: a word longer than a row (a pasted base64 image) renders with the start of each
// row in linear time: a row of the word starts in the word, not at its start.
#[test]
fn a_long_word_renders_its_starts_in_linear_time() {
    let text = format!("before {} after\n", "a".repeat(200_000));
    in_time("the long word", 3, || {
        let r = render_live(&plain(&text), 80, &THEMES[0], None);
        let starts: Vec<usize> = r.starts.iter().flatten().map(|s| s.1).collect();
        assert!(
            starts.windows(2).all(|w| w[0] < w[1]),
            "each row starts after the row before"
        );
    });
}

// BUDGET-1: a quote line with a pasted image in write mode costs about what read mode costs: the
// far look scans, and makes no index for a source it reads only a few times.
#[test]
fn a_quote_with_a_long_url_renders_its_starts_near_the_read_time() {
    let image = "QUJD".repeat(75_000);
    let link = format!(
        "> a quote\n> with [an image](data:image/png;base64,{image}) in it\n> and its end\n"
    );
    // A word longer than many rows: each row starts with the bar, which the source does not have.
    let word = format!("> {image}\n");
    for text in [link, word] {
        let src = plain(&text);
        live_near_read(&src);
    }
}

// NOTE-31: a row after a link starts at the markup of the link, not in its hidden URL.
#[test]
fn a_row_after_a_link_starts_at_its_markup() {
    let line = "aaaa bbbb cccc dddd eeee ffff, see [zendo](../../zendo/zendo.md).";
    let r = render_live(&plain(line), 40, &THEMES[0], None);
    let last = r.starts.iter().flatten().last().copied().expect("rows");
    assert_eq!(&line[last.1..last.1 + 1], "[", "{:?}", r.starts);
}

// NOTE-28, NOTE-31: in a quote and in a list item, a link that closes at the end of a source line
// keeps the map: each later row starts at its own word.
#[test]
fn a_link_at_the_end_of_a_quote_line_keeps_the_starts() {
    let quote = "> See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n> The note in write mode is a file. More words here and there to wrap.\n> As said (TERM-24). The end.\n";
    let item = "- See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n  The note in write mode is a file. More words here and there to wrap.\n  As said (TERM-24). The end.\n";
    for (text, mark) in [(quote, "> "), (item, "  ")] {
        let r = render_live(&plain(text), 30, &THEMES[0], None);
        let lines: Vec<&str> = text.lines().collect();
        for (row, start) in r.lines.iter().zip(&r.starts).skip(1) {
            let row: String = row.spans.iter().map(|s| s.content.as_ref()).collect();
            let (line, ch) = start.expect("a start");
            let word = row
                .trim_start_matches(['│', '•', ' '])
                .split(' ')
                .next()
                .unwrap_or_default();
            // A row that starts with the end of a link starts at its markup: only rows that start
            // with a word are checked.
            if !word.starts_with(|c: char| c.is_alphanumeric() || c == '(') {
                continue;
            }
            let source = &lines[line][ch..];
            assert!(
                source.trim_start_matches(mark).starts_with(word),
                "{text:?}: row {row:?} starts at {source:?}"
            );
        }
    }
}

// BUDGET-1: a long quote of prose with links renders its starts in about the time of read mode.
#[test]
fn a_long_quote_with_links_renders_its_starts_near_the_read_time() {
    let links: String = (0..2000)
        .map(|n| format!("> line {n} with a [link](a{n}.md)\n> and (TERM-{n}). More words\n"))
        .collect();
    let ends = "> See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n> The note in write mode is a file. More words here and there to wrap.\n> As said (TERM-24). The end.\n".repeat(1000);
    for text in [links, ends] {
        let src = plain(&text);
        live_near_read(&src);
    }
}

// NOTE-31: in an item, a row that starts after a link at the end of a line starts at its own
// word: the hang of the row is no text to match.
#[test]
fn a_row_after_a_link_in_an_item_starts_at_its_word() {
    for text in [
        "- See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n  x\n  *it* see the end of it\n",
        "> See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n> x\n> *it* see the end of it\n",
    ] {
        row_after_a_link_starts_at_x(text);
    }
}

fn row_after_a_link_starts_at_x(text: &str) {
    let r = render_live(&plain(text), 31, &THEMES[0], None);
    let lines: Vec<&str> = text.lines().collect();
    let rows: Vec<String> = r
        .lines
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    let row = rows
        .iter()
        .position(|row| row.trim_start_matches(['│', ' ']).starts_with("x "))
        .expect("the row of x");
    let (line, ch) = r.starts[row].expect("a start");
    assert_eq!(lines[line].chars().nth(ch), Some('x'), "{:?}", r.starts);
}

// NOTE-31: the rows of a wrapped code line start at their own chars: the first row has the indent of
// the panel before its chars, the others none.
#[test]
fn the_rows_of_a_code_line_start_at_their_chars() {
    let text = "```\nabcdefghijklmnopqrstuvwxyz\n```";
    let r = render_live(&plain(text), 12, &THEMES[0], None);
    let code: Vec<(usize, usize)> = r
        .starts
        .iter()
        .zip(&r.code)
        .filter(|(_, c)| **c)
        .filter_map(|(s, _)| *s)
        .collect();
    assert_eq!(code, [(1, 0), (1, 10), (1, 22)], "{:?}", r.starts);
}

// BUDGET-1: a long code block renders its starts in about the time of read mode.
#[test]
fn a_long_code_block_renders_its_starts_near_the_read_time() {
    let text = format!(
        "```\n{}```\n",
        (0..16000)
            .map(|n| format!("let x{n} = {n};\n"))
            .collect::<String>()
    );
    let src = plain(&text);
    live_near_read(&src);
}

/// The time of `f` on the CPU: the time of the wall less the wait of the thread for a CPU, so that
/// other programs of a loaded machine do not count (as `runtime::platform::budget::without_stalls`
/// does).
fn on_cpu(f: impl FnOnce()) -> Duration {
    let (stalled, started) = (testing::stalled(), testing::now());
    f();
    testing::since(started).saturating_sub(testing::stalled().saturating_sub(stalled))
}

/// BUDGET-1: the render of write mode (live) of `src` takes at most four times the render of read
/// mode and 20 ms. The time is the point of the test: each run is counted on the CPU, and a try
/// takes the shortest of five runs of each mode, one mode after the other, so that a burst of load
/// meets both; a live render that is not near linear is long in each run. A bound on time counts
/// the first of at most three tries (AGENTS.md, Tests).
fn live_near_read(src: &[(String, Mark)]) {
    testing::within_three_runs_now(|| {
        let (mut read, mut live) = (Duration::MAX, Duration::MAX);
        for _ in 0..5 {
            read = read.min(on_cpu(|| drop(render(src, 80, &THEMES[0], true))));
            live = live.min(on_cpu(|| drop(render_live(src, 80, &THEMES[0], None))));
        }
        if live < read * 4 + Duration::from_millis(20) {
            Ok(())
        } else {
            Err(format!("read {read:?}, live {live:?}"))
        }
    });
}

// FILES-19, STRUCT-13: a new note starts with its title alone, or with the text of the template of
// its folder, where the first heading becomes the title.
#[test]
fn a_new_note_starts_with_its_title_in_its_template() {
    assert_eq!(new_text("Audit log", None), "# Audit log\n\n");
    let template = "---\nstatus: draft\n---\n# [Title]\n\n## Scope\n";
    assert_eq!(
        new_text("Audit log", Some(template)),
        "---\nstatus: draft\n---\n# Audit log\n\n## Scope\n"
    );
    assert_eq!(
        new_text("Plain", Some("## Scope\n")),
        "# Plain\n\n## Scope\n",
        "a template with no heading"
    );
}
