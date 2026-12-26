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
    assert!(c.chip_view().is_none(), "one click");
    c.window(Msg::ClickMessage { content }, at);
    assert!(c.chip_view().is_some(), "a double-click opens the window");
    c.window(Msg::Close, at);
    assert!(c.chip_view().is_none());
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
    let v = c.chip_view().expect("the window is open");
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

// CLAUDE-50, COMP-3 (step S6): the chip window decides its scroll keys with the rows of its page
// and its width, which the root tells: a row, a page, the top and the bottom; another key does
// nothing.
#[test]
fn the_chip_window_decides_its_scroll_keys() {
    use crate::keys::ChipAct;
    let (mut c, at) = (Composer::default(), testing::now());
    let lines = (0..50).map(|i| format!("line {i}")).collect();
    c.window(
        Msg::Show {
            label: "out".into(),
            lines,
        },
        at,
    );
    let mut key = |act| {
        let key = Msg::Key {
            act,
            page: 10,
            width: 40,
        };
        c.window(key, at);
        c.chip_view().map(|v| v.scroll)
    };
    assert_eq!(key(Some(ChipAct::Down)), Some(1));
    assert_eq!(key(Some(ChipAct::PageDown)), Some(11));
    assert_eq!(key(Some(ChipAct::PageUp)), Some(1));
    assert_eq!(key(Some(ChipAct::Up)), Some(0));
    assert_eq!(key(Some(ChipAct::Bottom)), Some(49));
    assert_eq!(key(None), Some(49), "another key");
    assert_eq!(key(Some(ChipAct::Top)), Some(0));
    let mut scroll = |rows| {
        c.window(Msg::ScrollRows { rows, width: 40 }, at);
        c.chip_view().map(|v| v.scroll)
    };
    assert_eq!(scroll(3), Some(3), "the wheel");
}
