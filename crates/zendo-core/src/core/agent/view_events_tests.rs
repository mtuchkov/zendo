//! The view of the chat pane through the events of the agent, as the group routes them (COMP-4):
//! before the thread takes an event, the view keeps the places of its cursor and hears of a
//! replay (VIEW-4, PANES-51, PANES-66).
use super::super::{Agent, Msg};
use crate::core::agent::conversation::transcript::Msg as TranscriptMsg;
use crate::core::agent::support;
use crate::core::shared::{At, Item};
use crate::core::times;

const H: usize = 20;
const KEY: &str = "a";

/// A group whose chat shows the thread `KEY` of 30 messages, fit at its end.
fn shown(at: At) -> Agent {
    let mut g = Agent::default();
    let items = (0..30).map(|i| Item::Agent(format!("answer {i}\n\nmore of answer {i}")));
    support::items(&mut g, KEY, items, at);
    fit(&mut g, at);
    g
}

/// The fit of the chat pane, as the root sends it: the view before the fit, a cycle of the thread
/// at the width of the pane, then the fit of the view.
fn fit(g: &mut Agent, at: At) {
    g.update(Msg::view_before_fit(false), at);
    g.update(Msg::transcript_fit(KEY.into(), 80), at);
    g.update(Msg::view_fit(KEY.into(), (80, H), false, at), at);
}

/// The text of the row of the cursor of the transcript.
fn cursor_text(g: &Agent) -> String {
    let (rows, _) = g.chat_window(H, true);
    rows.texts()[g.transcript_cursor().0].clone()
}

// PANES-66, VIEW-4: while the chat shows the end of the thread, the rows of a replay of its
// history show the end at the next fit, with no scroll: the group tells the view of the replay
// before the thread takes it.
#[test]
fn a_replay_through_the_group_shows_the_end_at_the_next_fit() {
    let at = times::now();
    let mut g = shown(at);
    for i in 0..40 {
        let replay = TranscriptMsg::Replay {
            key: KEY.into(),
            user: i % 2 == 0,
            text: format!("earlier {i}"),
        };
        g.update(support::to_thread(replay), at);
    }
    fit(&mut g, at);
    let (rows, start) = g.chat_window(H, false);
    assert_eq!(start, rows.len() - H, "the end at once");
}

// PANES-51, CLAUDE-6, VIEW-4: with the keys in the transcript, a resumed session, which goes
// before the first item and moves each row, leaves the cursor on its text: the group lets the
// view keep its places before the thread takes the event.
#[test]
fn the_cursor_keeps_its_text_through_an_event_routed_by_the_group() {
    let at = times::now();
    let mut g = shown(at);
    g.update(Msg::view_focus(true), at);
    for _ in 0..5 {
        g.update(Msg::view_key("up", H as isize, at.instant), at);
    }
    for _ in 0..H {
        if cursor_text(&g).contains("answer") {
            break;
        }
        g.update(Msg::view_key("up", H as isize, at.instant), at);
    }
    let before = cursor_text(&g);
    assert!(before.contains("answer"), "the cursor is on a row of text");
    let resumed = TranscriptMsg::Session {
        key: KEY.into(),
        id: "earlier".into(),
        resumed: true,
    };
    g.update(support::to_thread(resumed), at);
    fit(&mut g, at);
    assert_eq!(cursor_text(&g), before);
}
