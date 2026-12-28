//! The layout of the items of the chat reads no theme (MODEL-7): the rows of an item with no
//! theme, in the colors of each theme, are its render in that theme.
use super::{Item, Line, MessageChips, PLAY, Theme, agent_inked, user_inked};
use crate::core::agent::conversation::transcript::lay::item_inked;
use crate::core::agent::conversation::transcript::lay::steps::shown_time;
use crate::core::app::{Ask, ToolUse, chips};
use crate::core::shared::agent;
use crate::core::shared::agent::{ToolInfo, ToolState};
use crate::core::shared::ink;
use crate::core::shared::paint::{cursor_line, tint_keep};
use crate::core::shared::theme::THEMES;
use crate::testing;
use crate::testing::assert_cells;
use crate::text::markdown;
use proptest::prelude::{
    ProptestConfig, Strategy, any, prop, prop_assert, prop_assert_eq, prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Span;
use std::mem;
use std::time::Duration;
use unicode_width::UnicodeWidthStr;
use zendo_test_support::testing as support;

const LINES: [&str; 24] = [
    "",
    "# Title",
    "Hello **world**, this is a line that is long enough to wrap at a narrow width of the pane.",
    "- one",
    "- two with `code`",
    "```sh",
    "ls -la | grep x",
    "```",
    "```rust",
    "fn main() { let s = \"a\"; } // done",
    "| a | b |",
    "| - | - |",
    "| 1 | `2` |",
    "> a quote with a [[link]]",
    "---",
    "key: \"a value\"",
    "漢字の行が長く続いてペインの幅を超える 😀",
    "WHEN it #tag THEN *it* SHALL.",
    "averyveryveryverylongwordwithnospacesthatmusthardwrapatanywidth",
    "why ⟦src/a.rs⟧ and ⟦↩ a chip from the chat⟧ here",
    "a ⟦a long chip label with words⟧ b ⟦x⟧⟦y⟧ and a long tail of words that wraps",
    "Question: what is it?",
    "```",
    "$ echo",
];

/// A message of the agent as the chat rendered it before the rows with no theme: markdown in a
/// theme whose panel is the page.
fn agent_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    let on_panel = Theme { panel: t.bg, ..*t };
    // A message of the chat has no front matter: a first `---` is a rule.
    testing::render_chat(&markdown::plain(s.trim_end()), w, &on_panel).lines
}

fn text() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(LINES.to_vec()), 0..12).prop_map(|l| l.join("\n"))
}

fn tool() -> impl Strategy<Value = ToolUse> {
    let state = prop::sample::select(vec![ToolState::Done, ToolState::Running, ToolState::Failed]);
    let title = prop::sample::select(vec![
        "Read f.md",
        "",
        "A long title of a step that wraps at the narrow widths of the pane for sure",
    ]);
    let kind = prop::sample::select(vec!["read", "edit", "execute", "think", "other"]);
    let info = (
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        0usize..12,
        any::<bool>(),
    )
        .prop_map(|(place, error, input, output, exit)| ToolInfo {
            place: place.then(|| "docs/a.md".to_string()),
            line: None,
            error: error.then(|| {
                "it failed: a long error text that wraps at the narrow widths".to_string()
            }),
            input: input.then(|| "ls -la /a/long/path/of/a/command/that/wraps".to_string()),
            output: (0..output)
                .map(|i| format!("line {i} of the output 漢字"))
                .collect(),
            exit: exit.then_some(1),
        });
    (state, title, kind, info, any::<bool>()).prop_map(|(state, title, kind, info, open)| ToolUse {
        id: "t".into(),
        title: title.into(),
        kind: kind.into(),
        state,
        info,
        open,
        ..Default::default()
    })
}

fn ask() -> impl Strategy<Value = Ask> {
    let question = |many: bool| agent::Question {
        field: "f".into(),
        text: "Which of these is the one that you want, at a long width?".into(),
        choices: vec![
            ("a".into(), "A".into()),
            (
                "b".into(),
                "B is a long choice that wraps at the narrow widths".into(),
            ),
        ],
        many,
        other: None,
    };
    (
        any::<bool>(),
        0usize..3,
        0usize..2,
        any::<bool>(),
        0usize..3,
        any::<bool>(),
    )
        .prop_map(move |(many, at, cursor, done, pick, own)| {
            let mut a = Ask::new(1, vec![question(false), question(true), question(many)]);
            (a.at, a.cursor, a.done) = (at, cursor, done);
            a.picks[pick].values = vec!["b".into()];
            a.picks[at].own = if own { "my own".into() } else { String::new() };
            a
        })
}

/// An item of each kind, and the time of a run of tools.
fn item() -> impl Strategy<Value = (Item, Duration)> {
    let took = (0u64..90_000).prop_map(Duration::from_millis);
    let now = support::now();
    let it = prop_oneof![
        2 => text().prop_map(Item::User),
        3 => text().prop_map(Item::Agent),
        2 => prop::collection::vec(tool(), 0..5).prop_map(move |uses| Item::Tools { uses, started: now, took: None }),
        1 => text().prop_map(Item::Blocked),
        1 => prop::sample::select(vec!["stopped", "two\nlines", ""]).prop_map(|s| Item::Info(s.into())),
        1 => text().prop_map(Item::Error),
        1 => ask().prop_map(|a| Item::Question(Box::new(a))),
    ];
    (it, took)
}

/// The width of ` › ` and of the indent before each row of a message of the user.
const INDENT: u16 = 3;

/// The places of the chips by the colors of the theme: each chip takes as many cells in the chip
/// colors as its label with a space on each side, whatever rows the wrap gives it. Only a chip
/// whose colors start a row with no space may lack the space before its label: the wrap left that
/// space at the end of a full row before, in the colors of the text (CLAUDE-70).
fn places_by_colors(lines: &[Line<'static>], t: &Theme, contents: &[String]) -> MessageChips {
    let is_chip = |s: &Span| {
        s.style.fg == Some(t.bg) && (s.style.bg == Some(t.acc2) || s.style.bg == Some(t.add))
    };
    let mut left: Vec<(usize, bool, &String)> = contents
        .iter()
        .map(|c| (chips::label_of(c).width() + 1, true, c))
        .collect();
    left.reverse();
    let mut out = MessageChips::new();
    for (row, l) in lines.iter().enumerate() {
        let mut x = 0u16;
        for s in &l.spans {
            let w = s.content.width() as u16;
            if let Some((cells, fresh, c)) = left.last_mut().filter(|_| is_chip(s)) {
                out.push((row, x, w, c.to_string()));
                let pad = s.content.starts_with(' ') || x != INDENT;
                *cells += usize::from(mem::take(fresh) && pad);
                *cells = cells.saturating_sub(w as usize);
                left.pop_if(|(cells, _, _)| *cells == 0);
            }
            x += w;
        }
    }
    out
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(support::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // MODEL-7, VIEW-4, VIEW-6: for an item of each kind, at a narrow and a wide width, the rows of
    // one layout with no theme are, in the colors of each theme, the rows of the item in that
    // theme, cell by cell with the styles; with its shell blocks, its steps and its chips. The
    // time of a run of tools is no part of the layout: the row keeps a place for it.
    #[test]
    fn the_rows_of_an_item_with_no_theme_are_its_rows_in_each_theme((it, took) in item(), widths in (8usize..30, 30usize..120)) {
        for w in [widths.0, widths.1] {
            let inked = item_inked(&it, w);
            prop_assert_eq!(inked.rows.iter().filter(|r| r.clock.is_some()).count(), usize::from(matches!(it, Item::Tools { .. })));
            let rows: Vec<_> = inked.rows.iter().cloned().map(|r| r.with_clock(&shown_time(took))).collect();
            for t in &THEMES {
                assert_cells(&rows, &ink::lines(&rows, t), t, "an item");
            }
        }
    }

    // MODEL-7, CLAUDE-63, CLAUDE-70: the chips of a message of the user are where the laying
    // marked them, at the places where the colors of each theme show them.
    #[test]
    fn the_chips_are_where_their_colors_are(s in text(), w in 8usize..100) {
        let (rows, chips) = user_inked(s.as_str(), w);
        let contents: Vec<String> = chips::chip_ranges(&s).into_iter().map(|(a, b)| s.chars().skip(a + 1).take(b - a - 2).collect()).collect();
        for t in &THEMES {
            prop_assert_eq!(&chips, &places_by_colors(&ink::lines(&rows, t), t, &contents));
        }
    }

    // MODEL-7: a message of the agent in the chat is its markdown on the page: the rows of the
    // render in a theme whose panel is the page, but for the play button of a shell block
    // (TERM-8).
    #[test]
    fn a_message_of_the_agent_is_markdown_on_the_page(s in text(), w in 12usize..100) {
        let (rows, blocks) = agent_inked(&s, w);
        for t in &THEMES {
            let (got, want) = (ink::lines(&rows, t), agent_lines(&s, t, w));
            prop_assert_eq!(got.len(), want.len());
            let plain = (0..got.len()).filter(|i| !blocks.iter().any(|b| b.0 == *i));
            // The code of the view is painted on its rows: the same cells, cut into other spans.
            let cells = testing::styled_chars;
            for i in plain {
                prop_assert_eq!(cells(&got[i..=i]), cells(&want[i..=i]));
            }
            prop_assert!(blocks.iter().all(|b| got[b.0].spans.last().is_some_and(|s| s.content == PLAY && s.style == Style::new().fg(t.add).add_modifier(Modifier::BOLD))));
        }
    }
}

/// A message of the user as the view draws it, in the colors of `t`.
fn user_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    ink::lines(&user_inked(s, w).0, t)
}

// CLAUDE-24: the messages of the user and of the agent look different: the user's on a block of
// their own color, the agent's on the panel; inline code stands out from the panel.
#[test]
fn user_and_agent_messages_look_different() {
    let t = THEMES[0];
    let user = user_lines("say hi", &t, 30);
    assert!(
        user.iter()
            .all(|l| l.style.bg == Some(t.sel) && l.width() == 30),
        "{user:?}"
    );
    // The rows of the agent as the program lays and colors them (review W51X-4).
    let agent = ink::lines(&agent_inked("see `README.md` now", 30).0, &t);
    assert!(agent.iter().all(|l| l.style.bg != Some(t.sel)));
    let code = agent
        .iter()
        .flat_map(|l| l.spans.iter())
        .find(|s| s.content.contains("README"))
        .expect("the code span");
    assert_ne!(
        code.style.bg,
        Some(t.panel),
        "inline code on the panel color would not show"
    );
}

// CLAUDE-24, CLAUDE-29: a chip in a message of the user keeps its own color on the block of the
// message, and on the cursor line of the transcript.
#[test]
fn a_chip_in_a_user_message_keeps_its_color() {
    let t = THEMES[0];
    let user = user_lines("why ⟦IF a legal⟧ and ⟦↩ what⟧ now", &t, 40);
    let bg_of = |lines: &[Line<'static>], word: &str| {
        lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .find(|s| s.content.contains(word))
            .and_then(|s| s.style.bg)
    };
    assert_eq!(bg_of(&user, "legal"), Some(t.acc2), "{user:?}");
    assert_eq!(bg_of(&user, "what"), Some(t.add), "a chip of the chat");
    assert_eq!(bg_of(&user, "why"), Some(t.sel), "the text of the message");
    let cursor: Vec<Line<'static>> = user
        .into_iter()
        .map(|l| tint_keep(l, cursor_line(&t), 40))
        .collect();
    assert_eq!(bg_of(&cursor, "legal"), Some(t.acc2), "the cursor line");
    assert_eq!(bg_of(&cursor, "why"), Some(cursor_line(&t)));
}

// CLAUDE-30: a line that the user adds in the chat input stays a line of its own in the transcript.
#[test]
fn a_user_message_keeps_its_lines() {
    let t = THEMES[0];
    let rows: Vec<String> = user_lines("one\ntwo\n\nthree", &t, 30)
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.trim_end()).collect();
    assert_eq!(rows, [" › one", "   two", "", "   three"], "{rows:?}");
}
