//! The view of the terminals: the screen of a program as its snapshot has it (COMP-4, VIEW-1).
use crate::core::agent::terms_io::{Msg, News, Terminals, update};
use crate::core::shared::session::Snap;
use crate::text::terminal::shell;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use std::time::Instant;

/// The terminals whose shell of terminal 0 got `printed` on a screen of 3 rows and 10 columns.
fn printed(printed: &[u8]) -> Terminals {
    let now = Instant::now();
    let mut t = Terminals::default();
    update(
        &mut t,
        Msg::OpenShell {
            i: 0,
            root: "/repo".into(),
        },
        now,
    );
    let mut parser = vt100::Parser::new(3.try_into().unwrap(), 10.try_into().unwrap(), 0);
    parser.process(printed);
    let snaps = vec![(shell(0), Snap::of(parser.screen()))];
    update(&mut t, Msg::News(News::Screens(snaps)), now);
    t
}

// SESSIONS-7, TERM-37, VIEW-1, COMP-4: the view draws the screen of the program into its area,
// with the colors and the marks of each cell, and gives the place of the cursor while the program
// shows it in the area.
#[test]
fn the_view_draws_the_screen_of_a_program() {
    let t = printed(b"ok \x1b[1;31mred\x1b[0m\r\nnext");
    let mut term = Terminal::new(TestBackend::new(12, 4)).unwrap();
    let mut cursor = None;
    let area = Rect::new(1, 1, 10, 3);
    term.draw(|f| cursor = t.draw(f, shell(0), area)).unwrap();
    let buf = term.backend().buffer();
    let row = |y: u16| (1..11).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert_eq!(
        (row(1), row(2)),
        ("ok red    ".to_string(), "next      ".to_string())
    );
    let red = &buf[(4, 1)];
    assert_eq!(
        (red.fg, red.modifier.contains(Modifier::BOLD)),
        (Color::Indexed(1), true)
    );
    assert_eq!(cursor, Some((5, 2)), "the cursor after `next`");
    let hidden = printed(b"\x1b[?25l");
    term.draw(|f| cursor = hidden.draw(f, shell(0), area))
        .unwrap();
    assert_eq!(cursor, None, "the program hides its cursor");
    term.draw(|f| cursor = t.draw(f, 0, area)).unwrap();
    assert_eq!(cursor, None, "a slot without a program draws nothing");
}
