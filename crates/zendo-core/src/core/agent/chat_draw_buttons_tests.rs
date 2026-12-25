//! The play buttons of the shell blocks in the transcript and the asks of the highlight of the code
//! of the window of the chat (review of pass 4, F4): each through the frame or the step of the root.
use super::probe::chat_app;
use crate::core::app::new::tests::agent_in;
use crate::core::app::{App, At, Cmd, Commands, Item, Msg, Pointed, Target, Under, decor_ask};
use crate::core::app::{info, step};
use crate::core::docs::editor;
use crate::core::ui;
use crate::keys::{KeyModifiers, MouseButton, MouseEventKind};
use crate::text::decor::{Decor, Highlight};
use ratatui::layout::{Position, Rect};
use zendo_test_support::testing::screen::test_terminal;

/// The chat app with the messages `texts` of the agent in the thread of the chat, laid by a step.
fn with_messages(texts: impl IntoIterator<Item = String>) -> (App, At) {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let th = agent_in(&mut app).threads.entry_in_test(&key);
    texts
        .into_iter()
        .for_each(|text| th.push(Item::Agent(text), at.instant));
    step::update(&mut app, Msg::Tick, at);
    (app, at)
}

/// The hit map of a frame of `app`: the elements for the mouse, the last one on top.
fn hits(app: &App, at: At) -> Vec<(Rect, Target)> {
    // The size of the chat app (`chat_app`).
    let mut terminal = test_terminal(160, 48);
    let mut hits = Vec::new();
    terminal
        .draw(|f| hits = ui::draw(f, app, at, editor::Pass::Screen, Decor::none()).hits())
        .expect("a draw");
    hits
}

/// A click at the place of `area` through the hit map `hits`: the commands that it gives.
fn click(app: &mut App, at: At, hits: &[(Rect, Target)], area: Rect) -> Vec<Cmd> {
    let point = Position::new(area.x, area.y);
    let under: Vec<Under> = hits
        .iter()
        .rev()
        .filter(|(area, _)| area.contains(point))
        .map(|(area, target)| Under {
            target: target.clone(),
            x: point.x - area.x,
            y: point.y - area.y,
            width: area.width,
            height: area.height,
        })
        .collect();
    [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ]
    .into_iter()
    .flat_map(|kind| {
        let pointed = Pointed {
            kind,
            mods: KeyModifiers::NONE,
            under: under.clone(),
            moved: (0, 0),
        };
        step::update(app, Msg::Pointer(pointed), at)
    })
    .collect()
}

// TERM-8, TERM-11, VIEW-1: a shell block of a message of the agent shows a play button in the
// frame, and a click on it puts the command of the block into a terminal.
#[test]
fn a_click_on_the_play_button_of_a_shell_block_puts_its_command() {
    let (mut app, at) = with_messages(["Run this:\n\n```sh\nls -la\n```\n".to_string()]);
    let hits = hits(&app, at);
    let play = hits.iter().find_map(|(area, target)| match target {
        Target::Play(command) => Some((*area, command.clone())),
        _ => None,
    });
    let (area, command) = play.expect("the play button of the block is in the frame");
    assert_eq!(command, "ls -la");
    let cmds = click(&mut app, at, &hits, area);
    let put = format!("{cmds:?}");
    assert!(
        cmds.iter().any(|c| matches!(c, Cmd::Agent(_))) && put.contains("ls -la"),
        "the command goes to a terminal: {put}"
    );
}

// DOC-3, ASYNC-4: the asks of the highlight name the code around the window of the chat, which
// shows the end of a long thread: the code in Rust of its last messages, not the code in Python of
// its first messages.
#[test]
fn the_asks_of_the_code_follow_the_window_of_the_chat() {
    let code = |i: usize| {
        let lang = if i < 60 { "python" } else { "rust" };
        format!("Step {i}:\n\n```{lang}\nstep_{i}()\n```\n")
    };
    let (app, _) = with_messages((0..120).map(code));
    let mut cmds = Commands::default();
    decor_ask::ask(&app, &mut cmds);
    let langs: Vec<String> = cmds
        .into_vec()
        .into_iter()
        .filter_map(|c| match c {
            Cmd::Highlight(frame) => match *frame {
                Highlight::Frame(asks) => Some(asks),
                Highlight::Run(..) => None,
            },
            _ => None,
        })
        .flatten()
        .map(|ask| ask.lang)
        .collect();
    assert!(!langs.is_empty(), "the window asks for its code");
    assert!(
        langs.iter().all(|lang| lang == "rust"),
        "only the code at the end: {langs:?}"
    );
}
