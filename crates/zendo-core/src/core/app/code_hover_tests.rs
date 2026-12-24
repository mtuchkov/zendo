//! The hover in the app without a server: what closes it, and what a key does then.
use super::{
    App, Commands, Focus, KeyCode, KeyEvent, Name, Pointed, Region, Target, due_at, focus, follow,
    here, key, lay, moved, name_of, pressed, shown, wheel, word_at,
};
use crate::core::app::PointerMsg;
use crate::core::app::codenav::{Taken, code_msg};
use crate::core::app::new::tests;
use crate::core::app::overlays::Overlay;
use crate::core::app::target::Under;
use crate::core::app::{mouse, overlays};
use crate::core::codenav::Msg;
use crate::text::select::Selection;
use ratatui::crossterm::event::KeyEventKind;
use ratatui::crossterm::event::KeyModifiers;
use ratatui::crossterm::event::MouseButton;
use ratatui::crossterm::event::MouseEventKind;
use ratatui::layout::Rect;

fn ev(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// A mouse event of `kind` over `targets`, the first on top.
fn pointed(kind: MouseEventKind, targets: &[Target]) -> Pointed {
    let under = targets
        .iter()
        .map(|target| Under {
            target: target.clone(),
            x: 1,
            y: 1,
            width: 30,
            height: 8,
        })
        .collect();
    Pointed {
        kind,
        mods: KeyModifiers::NONE,
        under,
        moved: (0, 0),
    }
}

/// A message of the code group for the hover.
fn update(app: &mut App, msg: Msg) -> Taken {
    code_msg(app, &mut Commands::default(), msg)
}

/// The hover waits for something: a step would ask where the user is.
fn step_asks_where(app: &mut App) -> bool {
    update(app, Msg::hover_step()).locate
}

/// An app whose hover shows for the cursor, or for the pointer.
fn showing(pointer: bool) -> App {
    let mut app = tests::app();
    let at = here(&app);
    let name = name_of("Store", 0, 0, 0, 0).unwrap();
    update(&mut app, Msg::hover_asked(name, pointer, at.clone()));
    update(
        &mut app,
        Msg::hovered(lay::lay("pub struct Store", "rs", 40), at),
    );
    assert!(shown(&app).is_some());
    app
}

// NAV-14: a key closes the hover; `esc` does nothing else then, another key does its own work; the
// release of a key changes nothing.
#[test]
fn a_key_closes_the_hover_and_esc_does_nothing_else() {
    let mut cmds = Commands::default();
    let mut app = showing(false);
    let mut up = ev(KeyCode::Char('j'));
    up.kind = KeyEventKind::Release;
    assert!(
        !key(&mut app, &mut cmds, &up) && shown(&app).is_some(),
        "a release"
    );
    assert!(key(&mut app, &mut cmds, &ev(KeyCode::Esc)) && shown(&app).is_none());
    assert!(
        !key(&mut app, &mut cmds, &ev(KeyCode::Esc)),
        "with no hover `esc` does what it did"
    );
    let mut app = showing(false);
    assert!(!key(&mut app, &mut cmds, &ev(KeyCode::Char('j'))) && shown(&app).is_none());
}

// NAV-14: a press on the hover keeps it, to select its text; a press outside it closes it.
#[test]
fn a_press_outside_the_hover_closes_it() {
    let mut cmds = Commands::default();
    let mut app = showing(false);
    let down = MouseEventKind::Down(MouseButton::Left);
    pressed(
        &mut app,
        &mut cmds,
        &pointed(
            down,
            &[
                Target::Region(Region::Hover),
                Target::Hover,
                Target::Region(Region::Note),
            ],
        ),
    );
    assert!(shown(&app).is_some());
    pressed(
        &mut app,
        &mut cmds,
        &pointed(
            down,
            &[Target::Region(Region::Note), Target::Pane(Focus::Note)],
        ),
    );
    assert!(shown(&app).is_none());
}

// NAV-13, NAV-14: the wheel over the hover scrolls it within its rows; over the note pane it closes
// the hover, and the code scrolls.
#[test]
fn the_wheel_scrolls_the_hover_or_closes_it() {
    let mut cmds = Commands::default();
    let mut app = showing(false);
    let text: String = (0..20).map(|n| format!("line {n}\n\n")).collect();
    let at = here(&app);
    update(
        &mut app,
        Msg::hover_asked(name_of("Store", 0, 0, 0, 0).unwrap(), false, at.clone()),
    );
    update(&mut app, Msg::hovered(lay::lay(&text, "rs", 40), at));
    assert!(wheel(
        &mut app,
        &mut cmds,
        &pointed(MouseEventKind::ScrollDown, &[Target::Hover]),
        false,
        3
    ));
    assert_eq!(shown(&app).map(|h| h.scroll), Some(3));
    assert!(wheel(
        &mut app,
        &mut cmds,
        &pointed(MouseEventKind::ScrollDown, &[Target::Hover]),
        false,
        100
    ));
    let last = shown(&app).map_or(0, |h| h.rows.len()) - 6;
    assert_eq!(
        shown(&app).map(|h| h.scroll),
        Some(last),
        "the last row shows at the bottom of the 6 rows of the text"
    );
    assert!(!wheel(
        &mut app,
        &mut cmds,
        &pointed(
            MouseEventKind::ScrollUp,
            &[Target::Region(Region::Note), Target::Pane(Focus::Note)]
        ),
        true,
        1
    ));
    assert!(shown(&app).is_none());
}

// NAV-11, NAV-14: where no server serves the file, the hover does not apply: a move asks nothing,
// and the end of a step closes a hover, with a selection in it.
#[test]
fn without_a_server_the_hover_closes_and_a_move_asks_nothing() {
    let mut cmds = Commands::default();
    let mut app = tests::app();
    moved(
        &mut app,
        &mut cmds,
        &pointed(MouseEventKind::Moved, &[Target::Region(Region::Note)]),
    );
    assert!(!step_asks_where(&mut app) && due_at(&app).is_none());
    let mut app = showing(false);
    app.pointer.update(PointerMsg::Press(Some(Selection::start(
        Region::Hover,
        Rect::new(0, 0, 30, 8),
        1,
        1,
    ))));
    follow(&mut app, &mut cmds);
    assert!(shown(&app).is_none() && !step_asks_where(&mut app));
    assert!(
        app.pointer.view(Default::default()).sel.is_none(),
        "the selection went with the hover"
    );
}

// NAV-14: in another pane `esc` is a key of that pane, as the interrupt of the agent: it closes the
// hover and does its own work.
#[test]
fn esc_in_another_pane_closes_the_hover_and_acts() {
    let mut cmds = Commands::default();
    let mut app = showing(false);
    app.focus = Focus::Claude;
    assert!(
        !key(&mut app, &mut cmds, &ev(KeyCode::Esc)),
        "the key goes on to its pane"
    );
    assert!(shown(&app).is_none());
}

// NAV-14: a press on the border of the hover is a press on the hover: it keeps it, and it places
// no cursor and starts no selection in the code under it.
#[test]
fn a_press_on_the_border_of_the_hover_does_nothing_under_it() {
    let mut cmds = Commands::default();
    let mut app = showing(false);
    let down = pointed(
        MouseEventKind::Down(MouseButton::Left),
        &[
            Target::Hover,
            Target::Region(Region::Note),
            Target::Pane(Focus::Note),
        ],
    );
    mouse::mouse_in(&mut app, &mut cmds, down);
    assert!(shown(&app).is_some());
    assert!(
        app.pointer.view(Default::default()).sel.is_none(),
        "no selection in the code under the border"
    );
}

// NAV-14: a move of the pointer reaches the hover before anything takes the mouse: under an
// overlay, the move off the name closes the hover of the pointer.
#[test]
fn a_move_closes_the_hover_also_where_another_part_takes_the_mouse() {
    let mut cmds = Commands::default();
    let mut app = showing(true);
    app.overlays.update(overlays::Msg::Open(Overlay::Tips));
    mouse::mouse_in(
        &mut app,
        &mut cmds,
        pointed(MouseEventKind::Moved, &[Target::Region(Region::Note)]),
    );
    assert!(shown(&app).is_none());
}

// NAV-14: when the terminal window loses the focus, the hover goes and the pause is spent.
#[test]
fn the_hover_goes_when_the_window_loses_the_focus() {
    let mut cmds = Commands::default();
    let mut app = showing(true);
    focus(&mut app, &mut cmds, true);
    assert!(shown(&app).is_some());
    focus(&mut app, &mut cmds, false);
    assert!(shown(&app).is_none() && !step_asks_where(&mut app));
}

// NAV-13: a scroll of the hover ends a selection in it, whose cells show other text now.
#[test]
fn a_scroll_of_the_hover_ends_its_selection() {
    let mut cmds = Commands::default();
    let mut app = showing(false);
    let text: String = (0..20).map(|n| format!("line {n}\n\n")).collect();
    let at = here(&app);
    update(
        &mut app,
        Msg::hover_asked(name_of("Store", 0, 0, 0, 0).unwrap(), false, at.clone()),
    );
    update(&mut app, Msg::hovered(lay::lay(&text, "rs", 40), at));
    app.pointer.update(PointerMsg::Press(Some(Selection::start(
        Region::Hover,
        Rect::new(0, 0, 30, 8),
        1,
        1,
    ))));
    assert!(wheel(
        &mut app,
        &mut cmds,
        &pointed(MouseEventKind::ScrollDown, &[Target::Hover]),
        false,
        1
    ));
    assert!(app.pointer.view(Default::default()).sel.is_none());
}

// NAV-11: the name under a char is its run of letters, digits and `_`, or the one char that is no
// space: its chars in the line.
#[test]
fn the_word_under_a_char_is_its_run_of_letters_digits_and_underscores() {
    assert_eq!(word_at("    let _ = Store::new();", 14), Some((12, 17)));
    assert_eq!(
        word_at("    let _ = Store::new();", 12),
        Some((12, 17)),
        "the first char of the word"
    );
    assert_eq!(word_at("a_1+b", 1), Some((0, 3)), "letters, digits and `_`");
    assert_eq!(
        word_at("a + b", 2),
        Some((2, 3)),
        "an operator is a name of one char"
    );
    assert_eq!(word_at("a + b", 1), None, "a space is no name");
    assert_eq!(word_at("ab", 2), None, "past the end of the line");
}

// NAV-11: the name of the hover starts on the screen where its first char is.
#[test]
fn the_name_under_a_char_starts_where_its_first_char_is() {
    assert_eq!(
        name_of("    let _ = Store::new();", 4, 14, 7, 20),
        Some(Name {
            line: 4,
            from: 12,
            to: 17,
            row: 7,
            x: 18
        })
    );
    assert_eq!(
        name_of("a + b", 0, 2, 0, 2),
        Some(Name {
            line: 0,
            from: 2,
            to: 3,
            row: 0,
            x: 2
        }),
        "an operator is a name of one char"
    );
    assert_eq!(name_of("a + b", 0, 1, 0, 1), None, "a space is no name");
    assert_eq!(
        name_of("\u{4e2d}\u{6587}ab", 0, 1, 0, 2),
        Some(Name {
            line: 0,
            from: 0,
            to: 4,
            row: 0,
            x: 0
        }),
        "a wide char takes two cells"
    );
}

// NAV-14, BUDGET-1: with nothing to follow a step and a move ask for no place of the user; a hover
// that does not apply closes on a step and on a move, and the hover says what it asks for.
#[test]
fn a_step_and_a_move_with_nothing_to_follow_ask_for_no_place() {
    let mut cmds = Commands::default();
    let mut app = tests::app();
    follow(&mut app, &mut cmds);
    moved(&mut app, &mut cmds, &pointed(MouseEventKind::Moved, &[]));
    assert!(!step_asks_where(&mut app), "idle: nothing to follow");
    let mut app = showing(true);
    assert!(step_asks_where(&mut app), "a hover that shows asks");
    follow(&mut app, &mut cmds);
    assert!(
        shown(&app).is_none() && !step_asks_where(&mut app),
        "it does not apply: it closes"
    );
    let mut app = showing(true);
    moved(&mut app, &mut cmds, &pointed(MouseEventKind::Moved, &[]));
    assert!(shown(&app).is_none(), "a move where it does not apply");
}

// NAV-13, NAV-14: a move that drops the hover ends the selection in it at once, with no step
// between.
#[test]
fn a_move_that_drops_the_hover_ends_its_selection() {
    let mut cmds = Commands::default();
    let mut app = showing(true);
    app.pointer.update(PointerMsg::Press(Some(Selection::start(
        Region::Hover,
        Rect::new(0, 0, 30, 8),
        1,
        1,
    ))));
    moved(
        &mut app,
        &mut cmds,
        &pointed(MouseEventKind::Moved, &[Target::Region(Region::Note)]),
    );
    assert!(shown(&app).is_none());
    assert!(
        app.pointer.view(Default::default()).sel.is_none(),
        "the selection went with the hover"
    );
}
