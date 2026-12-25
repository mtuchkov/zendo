//! The stack of the overlays alone, and the model with two overlays open.
use super::{App, Overlay, Overlays};
use crate::core::app::new::tests;
use crate::core::app::{At, Commands, Msg, find, fit, float, input, step, wake};
use crate::core::screen::rekey::KeyTarget;
use crate::core::screen::{rekey, tips};
use crate::core::shared::read_place;
use crate::core::times;
use crate::core::ui;
use crate::keys;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, Pane};
use crate::text::decor::Decor;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::time::Duration;
use zendo_test_support::testing::screen::test_terminal;

#[test]
fn the_stack_keeps_the_order_of_opening() {
    // OVERLAY-1, OVERLAY-3, OVERLAY-5: the order comes from the opening, not from the kind.
    let mut stack = Overlays::default();
    stack.follow(&[(Overlay::KeyFloat, false), (Overlay::Tips, true)]);
    stack.follow(&[(Overlay::KeyFloat, true), (Overlay::Tips, true)]);
    assert_eq!(
        stack.bottom_up().collect::<Vec<_>>(),
        [Overlay::Tips, Overlay::KeyFloat]
    );
    assert_eq!(stack.top(), Some(Overlay::KeyFloat));
    stack.follow(&[(Overlay::KeyFloat, false), (Overlay::Tips, true)]);
    assert_eq!(
        stack.top(),
        Some(Overlay::Tips),
        "the one under it is active again"
    );
    stack.follow(&[(Overlay::KeyFloat, false), (Overlay::Tips, false)]);
    assert_eq!(stack.top(), None);
}

/// A model of 120 × 30 with the tips open first, then the window of the change of a key of the
/// read view.
fn tips_then_key_float() -> (App, At) {
    key_float(true)
}

/// A model of 120 × 30 with the window of the change of a key of the read view, over the tips
/// when `tips`.
fn key_float(tips: bool) -> (App, At) {
    let at = times::now();
    let mut app = App {
        keys: keys::Keymap::defaults(),
        ..tests::app()
    };
    step::update(
        &mut app,
        Msg::Resize {
            width: 120,
            height: 30,
        },
        at,
    );
    app.tips.update(tips::Msg::Loaded(tips));
    app.tips.update(tips::Msg::MusicWaits(false));
    step::update(&mut app, Msg::Tick, at);
    let key = keys::KeySeq::parse("j").expect("a key");
    let target = KeyTarget {
        pane: Pane::Read,
        action: "down",
        key,
    };
    // Two clicks on the key open the window (REKEY-1).
    let active = fit::active(&app);
    for _ in 0..2 {
        step::update(
            &mut app,
            Msg::Rekey(rekey::Msg::Click { target, active }),
            at,
        );
    }
    step::update(&mut app, Msg::Tick, at);
    (app, at)
}

fn press(app: &mut App, code: KeyCode, at: At) {
    step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), at);
}

/// The cells of the screen of `app`.
fn cells(app: &App, at: At) -> Buffer {
    let mut terminal = test_terminal(120, 30);
    terminal
        .draw(|f| {
            drop(ui::draw(
                f,
                app,
                at,
                read_place::Pass::Screen,
                Decor::none(),
            ))
        })
        .expect("a draw");
    terminal.backend().buffer().clone()
}

/// The screen of `app` as text.
fn screen(app: &App, at: At) -> String {
    cells(app, at)
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

/// The area of the layer of `overlay` on the screen of `app`.
fn area_of(app: &App, overlay: Overlay) -> Rect {
    ui::layout(app, read_place::Pass::Screen)
        .layers
        .iter()
        .find(|layer| layer.overlay == overlay)
        .map(|layer| layer.area)
        .expect("the layer shows")
}

#[test]
fn the_top_overlay_gets_the_keys_and_is_drawn_on_top() {
    // OVERLAY-1, OVERLAY-2: `enter` is a key of both: the tips close with it, and the window
    // takes it as the new key. Only the window on top takes it, and it is drawn over the tips.
    let (mut app, at) = tips_then_key_float();
    assert_eq!(
        app.overlays.bottom_up().collect::<Vec<_>>(),
        [Overlay::Tips, Overlay::KeyFloat]
    );
    press(&mut app, KeyCode::Enter, at);
    assert!(
        app.tips.open(),
        "the tips under the window did not take the key"
    );
    assert!(
        screen(&app, at).contains("change a key"),
        "the window is on top of the tips"
    );
    // OVERLAY-2 (B4D-5): where the window covers the tips, each cell is the cell of the window, as
    // it is with no tips under it.
    let window = area_of(&app, Overlay::KeyFloat);
    let both = window.intersection(area_of(&app, Overlay::Tips));
    assert!(
        both.area() > 0,
        "the window covers a part of the tips: {window:?}"
    );
    let (mut alone, _) = key_float(false);
    press(&mut alone, KeyCode::Enter, at);
    let (over, under) = (cells(&app, at), cells(&alone, at));
    let differ: Vec<(u16, u16)> = both
        .positions()
        .filter(|p| over[(p.x, p.y)].symbol() != under[(p.x, p.y)].symbol())
        .map(|p| (p.x, p.y))
        .collect();
    assert!(
        differ.is_empty(),
        "the tips show through the window at {differ:?}"
    );
}

#[test]
fn a_closed_overlay_gives_the_keys_back() {
    // OVERLAY-3: the window closes, and the tips have the keys; the tips close, and the panel
    // under them has the keys again.
    let (mut app, at) = tips_then_key_float();
    press(&mut app, KeyCode::Esc, at);
    assert!(
        app.rekey.float().is_none() && app.tips.open(),
        "the window closed, the tips stay"
    );
    assert_eq!(app.overlays.top(), Some(Overlay::Tips));
    press(&mut app, KeyCode::Enter, at);
    assert!(
        !app.tips.open() && app.overlays.top().is_none(),
        "enter went to the tips and closed them"
    );
}

#[test]
fn the_float_is_an_overlay_of_the_stack() {
    // OVERLAY-1, OVERLAY-2, OVERLAY-5, FLOAT-14: the float opens over the find panel and takes the
    // keys; the help opens over the float; the order comes from the stack.
    let at = times::now();
    let mut app = tests::app();
    let mut cmds = Commands::default();
    step::update(
        &mut app,
        Msg::Resize {
            width: 120,
            height: 30,
        },
        at,
    );
    find::open_find(&mut app, &mut cmds);
    float::open_float(&mut app, &mut cmds);
    step::update(&mut app, Msg::Tick, at);
    assert_eq!(
        app.overlays.bottom_up().collect::<Vec<_>>(),
        [Overlay::Find, Overlay::Float]
    );
    step::update(
        &mut app,
        Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        at,
    );
    assert!(
        app.docs.writer().editor().text().contains('x'),
        "the float on top took the key"
    );
    input::open_help(&mut app, Pane::Write);
    assert!(
        app.overlays.over(Overlay::Help, Overlay::Float)
            && !app.overlays.over(Overlay::Find, Overlay::Float)
    );
    press(&mut app, KeyCode::Esc, at);
    assert_eq!(
        app.overlays.top(),
        Some(Overlay::Float),
        "a key closed the help over the float"
    );
    // The model of the test has no keymap: the float closes as `done` closes it.
    float::close_float(&mut app, &mut cmds);
    step::update(&mut app, Msg::Tick, at);
    assert_eq!(
        app.overlays.bottom_up().collect::<Vec<_>>(),
        [Overlay::Find],
        "the float closed, the find panel is under it"
    );
}

#[test]
fn the_loop_draws_frames_while_the_key_float_is_open() {
    // VIEW-9, REKEY-15: the float says after a while that no key came, with no message for it:
    // the loop draws frames while it is open, and none after it closed.
    let (mut app, at) = key_float(false);
    assert_eq!(wake::frame_wait(&app), Some(Duration::from_millis(250)));
    press(&mut app, KeyCode::Esc, at);
    assert_eq!(
        wake::frame_wait(&app),
        None,
        "no frames after the float closed"
    );
}
