//! The chip window alone (COMP-4).
use super::{Composer, Msg, Opened, Out, chips};
use zendo_test_support::testing;

// COMP-4, CLAUDE-49, CLAUDE-51, CLAUDE-65: a double-click on a chip of a message that brought a
// text opens the window with it; one with only a label says that zendo does not know; `esc`
// closes it.
#[test]
fn the_chip_window_runs_alone() {
    let (mut c, at) = (Composer::default(), testing::now());
    let content = format!("{}text{}", chips::OPEN, chips::CLOSE);
    c.window(
        Msg::ClickMessage {
            content: content.clone(),
        },
        at,
    );
    assert!(c.view().is_none(), "one click");
    c.window(Msg::ClickMessage { content }, at);
    assert!(c.view().is_some(), "a double-click opens the window");
    c.window(Msg::Close, at);
    assert!(c.view().is_none());
}

// INTER-15, CLAUDE-49, TICKET-5: the window shows a text that is no chip, in the style of text
// from the chat; the answer of a chip file that was asked before does not replace it.
#[test]
fn the_window_shows_a_text_that_is_no_chip() {
    let (mut c, at) = (Composer::default(), testing::now());
    let content = "@/repo/a.md".to_string();
    c.window(
        Msg::ClickMessage {
            content: content.clone(),
        },
        at,
    );
    let outs = c.window(Msg::ClickMessage { content }, at);
    let Some(Out::Fetch { ticket, label, .. }) = outs.into_iter().next() else {
        panic!("the chip asks for its file")
    };
    c.window(
        Msg::Show {
            label: "› Read a.md".into(),
            lines: vec!["kept".into()],
        },
        at,
    );
    c.window(
        Msg::Opened {
            ticket,
            label,
            opened: Opened::Text("the file".into()),
        },
        at,
    );
    let v = c.view().expect("the window is open");
    assert_eq!(
        (v.label.as_str(), v.lines.clone(), v.style),
        ("› Read a.md", vec![("kept".to_string(), false)], 1)
    );
}

// TICKET-6, TICKET-7 (B4A-2): a text that the window shows cancels the open of a chip file that
// waits; so does the close of the window.
#[test]
fn the_window_cancels_the_open_of_a_chip_file_that_waits() {
    let (mut c, at) = (Composer::default(), testing::now());
    let content = "@/repo/a.md".to_string();
    c.window(
        Msg::ClickMessage {
            content: content.clone(),
        },
        at,
    );
    let outs = c.window(
        Msg::ClickMessage {
            content: content.clone(),
        },
        at,
    );
    let Some(Out::Fetch { ticket: first, .. }) = outs.into_iter().next() else {
        panic!("the chip asks for its file")
    };
    let outs = c.window(
        Msg::Show {
            label: "› Read a.md".into(),
            lines: vec!["kept".into()],
        },
        at,
    );
    assert!(
        matches!(&outs[..], [Out::Cancel(t)] if *t == first),
        "{outs:?}"
    );
    c.window(
        Msg::ClickMessage {
            content: content.clone(),
        },
        at,
    );
    let outs = c.window(Msg::ClickMessage { content }, at);
    let Some(Out::Fetch { ticket: second, .. }) = outs.into_iter().last() else {
        panic!("the chip asks again")
    };
    assert!(
        matches!(&c.window(Msg::Close, at)[..], [Out::Cancel(t)] if *t == second),
        "the close cancels the open"
    );
}
