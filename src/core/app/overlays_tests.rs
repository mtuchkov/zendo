//! The stack of the overlays alone, and the model with two overlays open.
use super::*;
use crate::core::app::{At, Msg};
use crossterm_event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::crossterm::event as crossterm_event;

#[test]
fn the_stack_keeps_the_order_of_opening() {
    // OVERLAY-1, OVERLAY-3, OVERLAY-5: the order comes from the opening, not from the kind.
    let mut stack = Overlays::default();
    stack.follow(&[(Overlay::KeyFloat, false), (Overlay::Tips, true)]);
    stack.follow(&[(Overlay::KeyFloat, true), (Overlay::Tips, true)]);
    assert_eq!(stack.bottom_up().collect::<Vec<_>>(), [Overlay::Tips, Overlay::KeyFloat]);
    assert_eq!(stack.top(), Some(Overlay::KeyFloat));
    stack.follow(&[(Overlay::KeyFloat, false), (Overlay::Tips, true)]);
    assert_eq!(stack.top(), Some(Overlay::Tips), "the one under it is active again");
    stack.follow(&[(Overlay::KeyFloat, false), (Overlay::Tips, false)]);
    assert_eq!(stack.top(), None);
}

/// A model of 120 × 30 with the tips open first, then the window of the change of a key of the
/// read view.
fn tips_then_key_float() -> (App, At) {
    let at = crate::runtime::clock::now();
    let mut app = App { keys: crate::keys::Keymap::defaults(), ..crate::core::app::new::tests::app() };
    crate::core::app::step::update(&mut app, Msg::Resize { width: 120, height: 30 }, at);
    app.tips.update(crate::core::tips::Msg::Loaded(true));
    app.tips.update(crate::core::tips::Msg::MusicWaits(false));
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    let key = crate::keys::Key::parse("j").expect("a key");
    crate::core::app::rekey::open_key_float(&mut app, crate::core::app::rekey::KeyTarget { pane: crate::keys::Pane::Read, action: "down", key });
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    (app, at)
}

fn press(app: &mut App, code: KeyCode, at: At) {
    crate::core::app::step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), at);
}

/// The screen of `app` as text.
fn screen(app: &App, at: At) -> String {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).expect("a terminal");
    terminal.draw(|f| drop(crate::core::ui::draw(f, app, at, crate::core::editor::Pass::Screen, crate::text::decor::Decor::none()))).expect("a draw");
    terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn the_top_overlay_gets_the_keys_and_is_drawn_on_top() {
    // OVERLAY-1, OVERLAY-2: `enter` is a key of both: the tips close with it, and the window
    // takes it as the new key. Only the window on top takes it, and it is drawn over the tips.
    let (mut app, at) = tips_then_key_float();
    assert_eq!(app.overlays.bottom_up().collect::<Vec<_>>(), [Overlay::Tips, Overlay::KeyFloat]);
    press(&mut app, KeyCode::Enter, at);
    assert!(app.tips.open(), "the tips under the window did not take the key");
    assert!(screen(&app, at).contains("change a key"), "the window is on top of the tips");
}

#[test]
fn a_closed_overlay_gives_the_keys_back() {
    // OVERLAY-3: the window closes, and the tips have the keys; the tips close, and the panel
    // under them has the keys again.
    let (mut app, at) = tips_then_key_float();
    press(&mut app, KeyCode::Esc, at);
    assert!(app.rekey.float().is_none() && app.tips.open(), "the window closed, the tips stay");
    assert_eq!(app.overlays.top(), Some(Overlay::Tips));
    press(&mut app, KeyCode::Enter, at);
    assert!(!app.tips.open() && app.overlays.top().is_none(), "enter went to the tips and closed them");
}

#[test]
fn the_float_is_an_overlay_of_the_stack() {
    // OVERLAY-1, OVERLAY-2, OVERLAY-5, FLOAT-14: the float opens over the find panel and takes the
    // keys; the help opens over the float; the order comes from the stack.
    let at = crate::runtime::clock::now();
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::step::update(&mut app, Msg::Resize { width: 120, height: 30 }, at);
    crate::core::app::find::open_find(&mut app, &mut cmds);
    crate::core::app::float::open_float(&mut app, &mut cmds);
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    assert_eq!(app.overlays.bottom_up().collect::<Vec<_>>(), [Overlay::Find, Overlay::Float]);
    crate::core::app::step::update(&mut app, Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)), at);
    assert!(app.docs.writer().editor().text().contains('x'), "the float on top took the key");
    crate::core::app::input::open_help(&mut app, crate::keys::Pane::Write);
    assert!(app.overlays.over(Overlay::Help, Overlay::Float) && !app.overlays.over(Overlay::Find, Overlay::Float));
    press(&mut app, KeyCode::Esc, at);
    assert_eq!(app.overlays.top(), Some(Overlay::Float), "a key closed the help over the float");
    // The model of the test has no keymap: the float closes as `done` closes it.
    crate::core::app::float::close_float(&mut app, &mut cmds);
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    assert_eq!(app.overlays.bottom_up().collect::<Vec<_>>(), [Overlay::Find], "the float closed, the find panel is under it");
}
