//! The rows of the items of a chat thread with no theme (MODEL-7): the layout of a message, of a
//! run of tools and of a question reads no theme and no clock. The view gives the rows their
//! colors and the time of a run.
use super::Thread;
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::session::State;
use crate::core::shared::{Item, Items};
use crate::text::decor::{Code, Lit};
use crate::text::ink::{Hue, Ink, Piece, Row, piece, width_of};
use crate::text::memo;
use crate::text::{markdown, shell};
use chips::{chip_inks, chip_places, message_pieces};
use std::borrow::Cow;
use std::time::Instant;

/// The shell blocks of a thread: their first row, the row after them, their command.
pub(in crate::core) type Blocks = Vec<(usize, usize, String)>;
/// The chips of the messages of the user: the row, the first column, the width, and the text in
/// the marks of the chip (CLAUDE-63).
pub(in crate::core) type MessageChips = Vec<(usize, u16, u16, String)>;

/// The play button of a shell block: green, at the right end of its first row (TERM-8).
pub(in crate::core) const PLAY: &str = "▶";

/// The rows of one item with no theme, and the places in them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemInks {
    pub rows: Vec<Row>,
    /// The shell blocks: their first row, the row after them, their command.
    pub blocks: Blocks,
    /// The rows of the steps of a run of tools, and the step of each.
    pub steps: Vec<(usize, Option<usize>)>,
    /// The chips of a message of the user: the row, the first column, the width, the text.
    pub chips: MessageChips,
    /// The code of the fences of a message of the agent, which the view paints from the cache of
    /// the view (DOC-3, ASYNC-4).
    pub code: Code,
}

impl ItemInks {
    /// The row `k` of the item, `row`, with the kinds of its code in `lit`, when it has some.
    pub fn painted<'r>(&self, lit: Option<&Lit>, k: usize, row: Cow<'r, Row>) -> Cow<'r, Row> {
        lit.and_then(|lit| self.code.paint(lit, k, &row))
            .map_or(row, Cow::Owned)
    }
}

/// The identity of the item `i` of the items `items` of a thread for the last kinds of its code
/// (VIEW-7): the number of the list of its thread and its place there, which an item that goes before
/// the first one does not change.
pub fn chat_doc(items: Option<&Items>, i: usize) -> u64 {
    let (number, fronts) = items.map_or((0, 0), |items| (items.number(), items.fronts()));
    memo::stamp(("chat", number, i as i64 - fronts as i64))
}

/// The rows of an item at the width `w`. The row of a run of tools keeps a place for its time.
pub(in crate::core) fn item_inked(it: &Item, w: usize) -> ItemInks {
    let dim = Ink::of(Hue::Dim);
    let rows = |rows| ItemInks {
        rows,
        ..Default::default()
    };
    match it {
        Item::User(s) | Item::Steered(s) => {
            let mark = if matches!(it, Item::Steered(_)) {
                STEERED
            } else {
                USER
            };
            let (rows, chips) = user_inked_with(question_of(s), w, mark);
            ItemInks {
                rows,
                chips,
                ..Default::default()
            }
        }
        Item::Agent(s) => {
            let (rows, blocks, code) = agent_laid(s, w);
            ItemInks {
                rows,
                blocks,
                code,
                ..Default::default()
            }
        }
        Item::Tools { uses, .. } => {
            let (rows, steps) = steps::tool_rows(uses, w);
            ItemInks {
                rows,
                steps,
                ..Default::default()
            }
        }
        Item::Blocked(s) => rows(markdown::wrap_rows(
            vec![piece(format!("blocked a shell command: {s}"), dim)],
            w,
            "",
            "",
        )),
        Item::Info(s) => rows(vec![Row::whole(s, dim.italic())]),
        Item::Error(s) => rows(markdown::wrap_rows(
            vec![piece(s.clone(), Ink::of(Hue::Del))],
            w,
            "",
            "",
        )),
        Item::Question(a) => rows(questions::rows(a, w)),
    }
}

/// The question in a message that zendo sent: a replayed message has the context before it.
pub(in crate::core) fn question_of(s: &str) -> &str {
    s.rsplit_once("\nQuestion: ")
        .map(|(_, q)| q)
        .or_else(|| s.strip_prefix("Question: "))
        .unwrap_or(s)
}

/// A message of the user: a block of the selection color, with `›` in the accent color; and the
/// places of its chips: each `⟦…⟧` shows as a chip with a label from its text (CLAUDE-62,
/// CLAUDE-64).
/// The mark of a message of the user, and of one that steered a turn (INTER-6): the view draws it,
/// and a copy leaves it out.
pub(in crate::core::agent) const USER: &str = " › ";
pub(in crate::core::agent) const STEERED: &str = " ↪ ";

/// The rows of a message of the user `s` at the width `w`, and its chips, for a test.
#[cfg(test)]
pub(in crate::core::agent) fn user_inked(s: &str, w: usize) -> (Vec<Row>, MessageChips) {
    user_inked_with(s, w, USER)
}

/// The rows of a message of the user `s` at the width `w`, with the mark `mark` before the first
/// row, and its chips.
fn user_inked_with(s: &str, w: usize, mark: &str) -> (Vec<Row>, MessageChips) {
    let (pieces, contents) = message_pieces(s, Ink::of(Hue::Fg), chip_inks());
    let (mut wrapped, conts) = markdown::wrap_marked(pieces, w.saturating_sub(1), mark, "   ");
    if let Some(first) = wrapped.first_mut().and_then(|row| row.first_mut()) {
        first.1.ink = Ink::of(Hue::Acc).bold();
    }
    // Each row keeps how it continues the row above it: a copy joins them (PANES-70).
    let rows: Vec<Row> = wrapped
        .into_iter()
        .zip(conts)
        .map(|(row, cont)| Row {
            cont,
            ..tinted(row, Hue::Sel, w)
        })
        .collect();
    let places = chip_places(&rows, &contents);
    (rows, places)
}

/// The pieces of a row on the background `hue`, across the whole width `w`; a piece with a
/// background of its own, such as a chip, keeps it.
fn tinted(mut pieces: Vec<Piece>, hue: Hue, w: usize) -> Row {
    pieces
        .iter_mut()
        .filter(|p| p.1.ink.bg == Hue::None)
        .for_each(|p| p.1.ink.bg = hue);
    let used = width_of(&pieces);
    if used < w {
        pieces.push(piece(" ".repeat(w - used), Ink::default().bg(hue)));
    }
    Row::of(pieces).filled(Ink::default().bg(hue))
}

/// The play button at the right end of `row`: the padding of a code block gives way to it.
fn put_play(row: &mut Row, w: usize) {
    let mut pieces = row.pieces();
    while width_of(&pieces) + 2 > w {
        let Some(last) = pieces.last_mut().filter(|last| last.0.ends_with(' ')) else {
            break;
        };
        last.0.pop();
    }
    let pad = w.saturating_sub(width_of(&pieces) + 2);
    let tone = pieces.last().map(|p| p.1).unwrap_or_default();
    pieces.push((" ".repeat(pad), tone));
    pieces.push(piece(PLAY, Ink::of(Hue::Add).bold()));
    *row = Row {
        fill: row.fill,
        clock: row.clock,
        cont: row.cont,
        ..Row::of(pieces)
    };
}

/// A message of the agent, as the view shows it after the answer of the highlight of its code.
#[cfg(test)]
pub(in crate::core::agent) use look_tests::agent_inked;

/// A message of the agent: markdown on the page of the chat, so that inline code and code blocks
/// take the color of the note and stand out from the panel; with a play button on each shell
/// block, the rows of the blocks, and the code of its fences. The rows have no colors of code: the
/// view paints them from the cache of the view, which a command fills away from the loop (DOC-3,
/// ASYNC-4, BUDGET-1).
pub(in crate::core) fn agent_laid(s: &str, w: usize) -> (Vec<Row>, Blocks, Code) {
    let src = s.trim_end();
    let lines = markdown::plain(src);
    let r = markdown::inked_light(&lines, w);
    let code = Code::of(&lines, &r);
    let mut rows: Vec<Row> = r.lines.into_iter().map(Row::on_page).collect();
    let n = rows.len();
    let row = |i: usize| r.rows.get(i).copied().unwrap_or(n);
    let mut blocks = Blocks::new();
    for b in shell::blocks(src) {
        let (first, end) = (row(b.fence), row(b.close).max(row(b.fence) + 1));
        if let Some(l) = rows.get_mut(first) {
            put_play(l, w);
        }
        blocks.push((first, end.min(n), b.command));
    }
    (rows, blocks, code)
}

/// The count of the rows of an item with no layout of them, when it has such a count: a message
/// of the agent.
pub(in crate::core) fn count_rows(it: &Item, w: usize) -> Option<usize> {
    let Item::Agent(s) = it else { return None };
    Some(markdown::count_rows(&markdown::plain(s.trim_end()), w))
}

/// What the agent group knows for the rows after the items of a thread: why its link is down, that
/// the agent starts, and the state of the Claude Code session with the time when zendo started.
pub(in crate::core) type Known = (Option<String>, bool, Option<State>, Option<Instant>);

/// The rows after the items of the thread `th` at the width `w`, from the facts of the root and
/// from what the group knows: the status of the turn and the queue, or, with no item and no turn,
/// what the chat says; the state of the Claude Code session; and in the chat pane (`pane`), why the
/// link is down or that the agent starts. With them, the names of the keys of their places
/// (MODEL-7, KEYMAP-11, SESSIONS-20).
pub(in crate::core) fn after_rows(
    th: Option<&Thread>,
    facts: &AfterFacts,
    (w, now, pane): (usize, Instant, bool),
    (down, starts, state, born): Known,
) -> (Vec<Row>, Vec<(&'static str, String)>) {
    let mut rows: Vec<Row> = match th.filter(|th| !th.items.is_empty() || th.busy.is_some()) {
        Some(th) => after::status(th, w, now)
            .into_iter()
            .chain(after::queue(th, w))
            .collect(),
        None => after::said(&facts.empty, w),
    };
    let key = facts.handoff_key.as_ref().map(|_| "handoff");
    rows.extend(state.map(|state| after::session(&facts.cli, state, born, key)));
    match down {
        Some(why) if pane => rows.extend(after::down(&why, w)),
        None if pane && starts => rows.push(after::starting(&facts.agent, facts.last_edit)),
        _ => {}
    }
    let names = facts.handoff_key.clone().filter(|_| state.is_some());
    (
        rows,
        names.map(|name| ("handoff", name)).into_iter().collect(),
    )
}

#[path = "lay_after.rs"]
pub(in crate::core::agent) mod after;
#[path = "lay_chips.rs"]
pub(in crate::core::agent) mod chips;
#[path = "lay_questions.rs"]
pub(in crate::core::agent) mod questions;
#[path = "lay_steps.rs"]
pub(in crate::core::agent) mod steps;

#[cfg(test)]
#[path = "lay_look_tests.rs"]
pub(in crate::core::agent) mod look_tests;
