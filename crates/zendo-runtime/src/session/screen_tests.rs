//! The text that a program printed, with the lines that scrolled off its screen.
use super::printed;
use std::num::NonZeroU16;

// AGENTS.md, Tests, "A test shall not depend on time": a wait of a test does not race the scroll
// of a terminal. The first line of a program, longer than a row, scrolled off a screen of three
// rows into the lines that the terminal keeps (the scrollback of TERM-45): the printed text still
// has it whole, and the view of the user stays where it was.
#[test]
fn the_printed_text_keeps_the_lines_that_scrolled_off() {
    let mut parser = vt100::Parser::new(
        NonZeroU16::new(3).expect("rows"),
        NonZeroU16::new(10).expect("columns"),
        100,
    );
    parser.process(b"mock cli: resume s1\r\n");
    (1..=20).for_each(|n| parser.process(format!("tick {n}\r\n").as_bytes()));
    parser.screen_mut().set_scrollback(2);
    assert!(
        !parser.screen().contents().contains("resume s1"),
        "the line scrolled off the screen"
    );
    let text = printed(parser.screen_mut());
    assert!(text.starts_with("mock cli: resume s1\ntick 1\n"), "{text}");
    assert!(text.ends_with("tick 20"), "{text}");
    assert_eq!(parser.screen().scrollback(), 2, "the view stays");
}
