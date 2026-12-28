//! The code of a message of the chat from the cache of the view (DOC-3, ASYNC-4).
use super::{CHUNK, Code, Decor, Mark, Row};
use crate::core::shared::theme;
use crate::testing;
use crate::text::decor::fill;
use crate::text::decor::fill::Filled;
use crate::text::markdown::plain;
use crate::text::{highlight, markdown};
use ratatui_core::style::Style;
use std::sync::Mutex;

/// A message of the agent with prose, a fence of rust of `n` lines, a fence of no language, and a
/// fence of python.
fn message(n: usize) -> Vec<(String, Mark)> {
    let rust: String = (0..n)
        .map(|i| {
            if i == 3 {
                "/* a comment\n".to_string()
            } else if i == 6 {
                "*/\n".to_string()
            } else {
                format!("let x{i} = \"a string that is long enough to wrap\"; // n\n")
            }
        })
        .collect();
    plain(&format!(
        "Some prose with `code` in it.\n\n```rust\n{rust}```\n\n```\nno language\n```\n\nMore prose.\n\n```python\ndef f(x):\n    return x  # a note\n```\n"
    ))
}

/// The rows of `src` at the width `w` with the kinds of `decor`, as the view paints them.
fn painted(src: &[(String, Mark)], w: usize, decor: &Decor) -> Vec<Row> {
    let inked = markdown::inked_light(src, w);
    let code = Code::of(src, &inked);
    let lit = code.lit(decor, 7, 0..inked.lines.len());
    inked
        .lines
        .iter()
        .enumerate()
        .map(|(k, row)| code.paint(&lit, k, row).unwrap_or_else(|| row.clone()))
        .collect()
}

/// The cells of `rows` in the first theme.
fn cells(rows: &[Row]) -> Vec<Vec<(char, Style)>> {
    let theme = &theme::THEMES[0];
    testing::styled_chars(&rows.iter().map(|r| r.line(theme)).collect::<Vec<_>>())
}

// DOC-3, ASYNC-4 (B4C-1): the rows of a message have no colors of code and the same text as the
// whole render; after the parses of the asks of its rows, the view paints each row of code as the
// whole render has it, cell by cell, also the rows of a wrapped line and of a fence of another
// language, and the fence with no language stays as it is.
#[test]
fn the_code_of_a_message_is_painted_as_the_whole_render() {
    let (src, w) = (message(150), 40);
    let whole = markdown::inked(&src, w, false);
    let plain = painted(&src, w, Decor::none());
    assert_eq!(
        plain.iter().map(|r| &r.text).collect::<Vec<_>>(),
        whole.lines.iter().map(|r| &r.text).collect::<Vec<_>>(),
        "the same rows"
    );
    assert!(
        plain.iter().all(|r| r.kinds.is_empty()),
        "no colors of code before the answer"
    );
    let inked = markdown::inked_light(&src, w);
    let code = Code::of(&src, &inked);
    let asks = code.asks(7, 0..inked.lines.len());
    assert_eq!(
        asks.iter().map(|a| a.lang.as_str()).collect::<Vec<_>>(),
        ["rust", "python"],
        "an ask for each fence with a language"
    );
    let decor = Mutex::new(Decor::default());
    asks.iter().for_each(|a| {
        let _ = fill(&decor, a);
    });
    assert_eq!(
        cells(&painted(&src, w, &decor.lock().unwrap())),
        cells(&whole.lines),
        "the rows of the whole render"
    );
}

// DOC-3, TICKET-9, BUDGET-1 (B4C-1): a message that grows by a line of its fence changes only the
// chunk of that line: the ask of the message after it parses that chunk alone.
#[test]
fn a_growing_message_parses_the_chunk_of_its_new_line() {
    let decor = Mutex::new(Decor::default());
    let ask = |src: &[(String, Mark)]| {
        let inked = markdown::inked_light(src, 60);
        Code::of(src, &inked)
            .asks(7, 0..inked.lines.len())
            .remove(0)
    };
    let mut src = message(200);
    let _ = fill(&decor, &ask(&src));
    let at = src
        .iter()
        .position(|(l, _)| l.starts_with("let x199"))
        .expect("the last line of the fence");
    src.insert(at + 1, ("let y = 1; // a new line".to_string(), Mark::None));
    let parsed = highlight::parsed();
    assert_eq!(fill(&decor, &ask(&src)), Filled::New);
    assert_eq!(
        highlight::parsed() - parsed,
        201 - 3 * CHUNK,
        "the last chunk only"
    );
}

// NOTE-54, DOC-3: the fences of a message follow the rule of the render: a block of tildes, and a
// block of four backticks that holds a fence of three, are each one fence with a language, painted
// as the whole render paints them.
#[test]
fn the_fences_of_a_message_follow_the_rule_of_the_render() {
    let (src, w) = (
        plain(
            "~~~rust\nlet a = 1;\n```\nlet b = 2;\n~~~\n\n````python\n```\nx = 1\n````\n\n```\nend\n```",
        ),
        40,
    );
    let inked = markdown::inked_light(&src, w);
    let code = Code::of(&src, &inked);
    let asks = code.asks(7, 0..inked.lines.len());
    assert_eq!(
        asks.iter()
            .map(|a| (a.lang.as_str(), a.first))
            .collect::<Vec<_>>(),
        [("rust", 1), ("python", 7)],
        "an ask for each fence with a language, from its first line"
    );
    let decor = Mutex::new(Decor::default());
    asks.iter().for_each(|a| {
        let _ = fill(&decor, a);
    });
    assert_eq!(
        cells(&painted(&src, w, &decor.lock().unwrap())),
        cells(&markdown::inked(&src, w, false).lines),
        "the rows of the whole render"
    );
}
