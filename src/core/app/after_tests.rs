//! The rows after the items of the thread of the chat with no theme: the places of the spinners
//! and of the key that the draw fills (VIEW-8, KEYMAP-11, SESSIONS-20).
use super::{App, Pass, Row, thread_after, transcript_after};
use crate::core::app::new::tests;
use crate::core::app::{At, Msg, events, files_apply, step};
use crate::core::{agent, docs, editor, link, terms_io};
use crate::keys::{KeyConfig, Pane};
use crate::session::{Fact, State};
use crate::testing;
use crate::text::ink::Place;
use crate::{keys, session};
use std::time::Duration;

/// The app of a test with a Claude Code session in the state `state`.
fn with_session(state: State) -> App {
    let mut app = tests::app();
    let fact = Fact {
        state,
        pid: Some(1),
        busy: false,
        pending: None,
        result: None,
    };
    let news = session::News {
        facts: vec![Some(fact)],
        ..Default::default()
    };
    let now = app.now.instant;
    app.agent.update(
        agent::Msg::from(terms_io::News::Terms(Box::new(news))),
        testing::at(now),
    );
    app
}

/// The row of the Claude Code session after the items.
fn session_row_of(app: &App) -> Row {
    thread_after(app, Pass::Front, 90)
        .into_iter()
        .find(|r| r.text.starts_with("the command line"))
        .expect("the row of the session")
}

// VIEW-8, SESSIONS-20 (review W54X-3): the spinner of a Claude Code session that works turns since
// zendo started: its row holds the place of a spinner from that time.
#[test]
fn the_spinner_of_the_session_turns_since_zendo_started() {
    let app = with_session(State::Works);
    let born = app.agent.cli().born().expect("the start of zendo");
    let row = session_row_of(&app);
    assert!(
        row.places.iter().any(|(_, p)| *p == Place::Spin(born)),
        "{} {:?}",
        row.text,
        row.places
    );
}

// VIEW-8 (review W54X-3): while the agent starts, its spinner turns since the last key in the text.
#[test]
fn the_spinner_of_the_start_of_the_agent_turns_since_the_last_edit() {
    let mut app = tests::app();
    let edit = app.now.instant + Duration::from_secs(7);
    let start = link::Msg::Start {
        command: "npx claude-code-acp".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    step::run(&mut app, |a, c| {
        events::agent_msg(a, c, agent::Msg::Link(start))
    });
    // The edit comes in a step at its time: the editor takes the time of the step (MSG-3).
    let at = At {
        instant: edit,
        ..app.now
    };
    step::update(&mut app, Msg::Tick, at);
    let touch = docs::Msg::Editor(editor::Msg::Touch);
    step::run(&mut app, |a, c| files_apply::docs_msg(a, c, touch));
    let rows = transcript_after(&app, Pass::Front, 90);
    let row = rows.last().expect("a row after the items");
    assert!(row.text.starts_with("starting "), "{}", row.text);
    assert_eq!(
        row.places.iter().map(|(_, p)| *p).collect::<Vec<_>>(),
        [Place::Spin(edit)]
    );
}

// SESSIONS-20, KEYMAP-11 (review W54X-2): the row of the session names the key that shows it only
// when the keymap has a key for `handoff`.
#[test]
fn the_row_of_the_session_names_no_key_that_the_keymap_lacks() {
    let mut app = with_session(State::Idle);
    assert!(
        session_row_of(&app)
            .places
            .iter()
            .any(|(_, p)| *p == Place::Key("handoff")),
        "the default keymap has a key"
    );
    let cfg: KeyConfig = toml::from_str("[chat]\nhandoff = []\n").expect("toml");
    app.keys = keys::Keymap::new(None, &cfg).0;
    assert_eq!(
        app.keys.key(Pane::Chat, "handoff"),
        None,
        "no key for handoff"
    );
    let row = session_row_of(&app);
    assert_eq!(
        (row.text.as_str(), row.places.len()),
        ("the command line is idle", 0)
    );
}
