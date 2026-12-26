//! The steps of a turn under the cursor of the transcript, which the group finds and opens
//! (INTER-2, INTER-9, INTER-10; step S6, item 5).
use super::super::{Conversation, Msg, Out};
use crate::core::agent::conversation::transcript;
use crate::core::agent::conversation::transcript::{ViewMsg, ViewOut};
use crate::core::shared::StepOutput;
use crate::core::shared::agent::{ToolInfo, ToolState};
use crate::core::shared::{Item, ToolUse};
use crate::core::times;

/// A group whose thread `a` has a run of one step on the file `notes/a.md` at line 3, with two
/// lines of output, laid in a view 60 wide and 20 high, with the cursor on the line of the run.
fn with_step() -> Conversation {
    let (mut g, now) = (Conversation::default(), times::now());
    let step = ToolUse {
        id: "t1".into(),
        title: "Read notes/a.md".into(),
        kind: "read".into(),
        state: ToolState::Done,
        info: ToolInfo {
            place: Some("notes/a.md".into()),
            line: Some(3),
            output: vec!["one".into(), "two".into()],
            ..ToolInfo::default()
        },
        ..ToolUse::default()
    };
    let item = Item::Tools {
        uses: vec![step],
        started: now.instant,
        took: None,
    };
    let key = "a".to_string();
    g.update(
        Msg::Transcript(transcript::Msg::Item {
            key: key.clone(),
            item,
        }),
        now,
    );
    g.update(Msg::transcript_fit(key.clone(), 60), now);
    g.update(Msg::view_fit(key, (60, 20), false, now), now);
    g.update(Msg::view_place(0, 0), now);
    g
}

/// What the view tells of a toggle of the step under the cursor of the thread `a`: the item and
/// the step that it opens or closes; none off a run (INTER-2).
fn toggled(g: &mut Conversation) -> Option<(usize, Option<usize>)> {
    match &g.view.update(ViewMsg::ToggleStep("a".into()), &g.threads)[..] {
        [ViewOut::Step { item, step, .. }] => Some((*item, *step)),
        _ => None,
    }
}

/// What the view tells of a click under the cursor of the thread `a`: the file of the step, its
/// line and its output, when the cursor is on the file in its row (INTER-9, INTER-15).
fn file_clicked(g: &mut Conversation) -> Option<(String, Option<u32>, Option<StepOutput>)> {
    match g
        .view
        .update(ViewMsg::ClickStep("a".into()), &g.threads)
        .pop()
    {
        Some(ViewOut::OpenStepFile {
            place,
            line,
            output,
        }) => Some((place, line, output)),
        _ => None,
    }
}

/// The same with the run open, and the cursor on the row of its step.
fn on_step() -> (Conversation, usize) {
    let (mut g, now) = (with_step(), times::now());
    g.update(Msg::toggle_step("a".into()), now);
    g.update(Msg::transcript_fit("a".into(), 60), now);
    g.update(Msg::view_fit("a".into(), (60, 20), false, now), now);
    let row = (0..20)
        .find(|&row| {
            g.update(Msg::view_place(row, 0), now);
            toggled(&mut g) == Some((0, Some(0)))
        })
        .expect("a row of the step");
    (g, row)
}

/// The step is open.
fn open(g: &Conversation) -> bool {
    match g.threads().get("a").and_then(|t| t.items.get(0)) {
        Some(Item::Tools { uses, .. }) => uses[0].open,
        _ => false,
    }
}

// INTER-2: `o` on the line of a run opens its steps, and `o` again closes them; the group finds the
// step under the cursor of the transcript, and the root only asks.
#[test]
fn the_group_opens_and_closes_the_step_under_the_cursor() {
    let mut g = with_step();
    assert_eq!(toggled(&mut g), Some((0, None)), "the line of the run");
    assert!(!open(&g));
    g.update(Msg::toggle_step("a".into()), times::now());
    assert!(open(&g), "the step opens");
    g.update(Msg::toggle_step("a".into()), times::now());
    assert!(!open(&g), "the step closes");
}

// INTER-9: the file of the step under the cursor, its line and the output that it kept, when the
// cursor is on the file in its row.
#[test]
fn the_group_tells_the_file_of_the_step_under_the_cursor() {
    let (mut g, row) = on_step();
    assert_eq!(
        file_clicked(&mut g),
        None,
        "the cursor is at the start of the row"
    );
    let col = (0..60).find(|&col| {
        g.update(Msg::view_place(row, col), times::now());
        file_clicked(&mut g).is_some()
    });
    assert!(
        col.is_some_and(|c| c > 0),
        "the file is in the row after the title: {col:?}"
    );
    let (place, line, output) = file_clicked(&mut g).expect("the file of the step");
    assert_eq!((place.as_str(), line), ("notes/a.md", Some(3)));
    let output = output.expect("the output that the step kept");
    assert_eq!(
        (output.title, output.lines),
        ("Read notes/a.md".into(), vec!["one".into(), "two".into()])
    );
}

// INTER-9, INTER-15 (review of pass 3, F2): a click on the file of the step under the cursor gives
// the root the file, its line and the output of the step to open; a click elsewhere on the step
// opens or closes it, and gives nothing.
#[test]
fn a_click_on_the_file_of_a_step_gives_it_to_the_root() {
    let (mut g, row) = on_step();
    let out = g.update(Msg::click_step("a".into()), times::now());
    assert!(out.is_empty(), "{out:?}");
    assert!(!open(&g), "a click off the file closes the step");
    let (mut g, row) = (on_step().0, row);
    let col = (0..60)
        .find(|&col| {
            g.update(Msg::view_place(row, col), times::now());
            file_clicked(&mut g).is_some()
        })
        .expect("the file in the row of the step");
    g.update(Msg::view_place(row, col), times::now());
    let out = g.update(Msg::click_step("a".into()), times::now());
    let [
        Out::OpenStepFile {
            place,
            line,
            output,
        },
    ] = out.as_slice()
    else {
        panic!("{out:?}");
    };
    assert_eq!((place.as_str(), *line), ("notes/a.md", Some(3)));
    let lines = output.as_ref().map(|o| o.lines.clone());
    assert_eq!(lines, Some(vec!["one".to_string(), "two".to_string()]));
    assert!(open(&g), "the step stays open");
}

// INTER-2, PANES-56 (review of pass 3, F5): while the transcript has the keys its rows are frozen;
// a step that opens freezes them again, so that the next fit shows the rows of the step.
#[test]
fn a_step_that_opens_freezes_the_rows_again() {
    let (mut g, now) = (with_step(), times::now());
    g.update(Msg::view_focus(true), now);
    g.update(Msg::view_before_fit(true), now);
    g.update(Msg::view_fit("a".into(), (60, 20), true, now), now);
    let before = g.view.rows(&g.threads).len();
    g.update(Msg::toggle_step("a".into()), now);
    g.update(Msg::view_before_fit(true), now);
    g.update(Msg::transcript_fit("a".into(), 60), now);
    g.update(Msg::view_fit("a".into(), (60, 20), true, now), now);
    assert!(
        g.view.rows(&g.threads).len() > before,
        "the frozen rows show the open step"
    );
}

// INTER-10: the chip of the step under the cursor: its title, its input and the end of its output.
#[test]
fn the_group_gives_the_chip_of_the_step_under_the_cursor() {
    let (g, _) = on_step();
    let (title, context) = g.step_chip("a").expect("the chip of the step");
    assert_eq!(title, "Read notes/a.md");
    assert_eq!(
        context,
        "A step of the agent in this chat: Read notes/a.md\n> one\n> two\n"
    );
}

// INTER-2, INTER-9, COMP-4 (review of pass 3, F3): the view decides a click on a step with its rows
// and the threads that it reads: on the file of the step it gives the file, its line and its
// output; elsewhere the step to open or close. The group only routes what it tells.
#[test]
fn the_view_decides_a_click_on_a_step() {
    use crate::core::agent::conversation::transcript::{ViewMsg, ViewOut};
    let mut g = with_step();
    let outs = g.view.update(ViewMsg::ToggleStep("a".into()), &g.threads);
    let run = ViewOut::Step {
        key: "a".into(),
        item: 0,
        step: None,
    };
    assert_eq!(outs, [run], "the line of the run");
    let (mut g, row) = on_step();
    let outs = g.view.update(ViewMsg::ClickStep("a".into()), &g.threads);
    let step = ViewOut::Step {
        key: "a".into(),
        item: 0,
        step: Some(0),
    };
    assert_eq!(outs, [step], "off the file: the step");
    let col = (0..60)
        .find(|&col| {
            g.update(Msg::view_place(row, col), times::now());
            file_clicked(&mut g).is_some()
        })
        .expect("the file in the row of the step");
    g.update(Msg::view_place(row, col), times::now());
    let outs = g.view.update(ViewMsg::ClickStep("a".into()), &g.threads);
    assert!(
        matches!(&outs[..], [ViewOut::OpenStepFile { place, line: Some(3), output: Some(_) }] if place == "notes/a.md"),
        "on the file: {outs:?}"
    );
}
