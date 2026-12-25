//! The view of the chat transcript follows new output by a scroll to the end, not by a jump
//! (docs/zendo/panes/transcript-follow.md).
use crate::common;
use common::{app, draw, follow_out, repo};
use std::fs;
use std::time::{Duration, Instant};
use zendo::core::agent;
use zendo::core::agent::TranscriptMsg;
use zendo::core::app::query;
use zendo::core::app::wake::{next_wake, timers};
use zendo::core::app::{Focus, Item, Msg, ViewMsg, info};
use zendo::runtime::platform::{Driver as App, clock};
use zendo::text::select::Region;

/// The rows of the transcript on the screen, as the numbers of their lines.
fn lines(a: &mut App) -> Vec<usize> {
    let screen = draw(a, 140, 30);
    let b = a
        .screen()
        .regions()
        .iter()
        .find(|(r, _)| *r == Region::Panel)
        .map(|(_, r)| *r)
        .expect("the transcript is on the screen");
    screen[b.y as usize..b.bottom() as usize]
        .iter()
        .filter_map(|r| {
            r.split("line ")
                .nth(1)?
                .split_whitespace()
                .next()?
                .parse()
                .ok()
        })
        .collect()
}

fn follow(a: &App) -> Option<Instant> {
    timers(a)
        .into_iter()
        .find(|(name, _)| *name == "follow")
        .expect("the timer of the scroll")
        .1
}

// PANES-60, PANES-65, VIEW-11: a long answer below a view at the end keeps the rows of the view;
// the model asks for a wake for each row, and the wakes scroll the view to the end in steps, with no
// other message.
#[test]
fn a_long_answer_scrolls_to_the_end_at_its_wakes() {
    let root = repo("transcript-follow-wakes", &[("docs/notes/n.md", "# N\n")]);
    let mut a = app(&root);
    a.agent_msg(agent::Msg::View(ViewMsg::Show));
    a.focus_on(Focus::Note);
    let k = info::key(&a);
    let item = |text: String| TranscriptMsg::Item {
        key: k.clone(),
        item: Item::Agent(text),
    };
    a.transcript(item(
        (0..20)
            .map(|i| format!("line {i} of the question\n\n"))
            .collect(),
    ));
    follow_out(&mut a);
    let before = lines(&mut a);
    assert!(before.contains(&19), "the view is at the end: {before:?}");
    a.transcript(item(
        (20..120)
            .map(|i| format!("line {i} of the answer\n\n"))
            .collect(),
    ));
    assert_eq!(lines(&mut a), before, "the first frame keeps the rows");
    assert!(follow(&a).is_some(), "the scroll waits for its wake");
    let mut tops = vec![before[0]];
    for _ in 0..400 {
        let Some(due) = follow(&a) else { break };
        let wake = next_wake(&a).expect("a wake while the view scrolls");
        assert!(
            wake <= due,
            "the wake comes with the next row at the latest"
        );
        let now = query::now(&a).instant;
        a.send_at(
            Msg::Tick,
            clock::at(due.max(now + Duration::from_millis(20))),
        );
        tops.push(lines(&mut a)[0]);
    }
    assert_eq!(follow(&a), None, "the scroll is over");
    assert!(
        lines(&mut a).contains(&119),
        "the end shows: {:?}",
        lines(&mut a)
    );
    assert!(
        tops.windows(2).all(|p| p[1] >= p[0]),
        "the view goes only toward the end: {tops:?}"
    );
    assert!(
        tops.windows(2).filter(|p| p[1] > p[0]).count() > 10,
        "in many steps: {tops:?}"
    );
    let _ = fs::remove_dir_all(&root);
}
