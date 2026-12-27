//! The rows after the items of a thread, which the group lays from the facts of the root (MODEL-7):
//! the places of the spinners and of the key that the draw fills (VIEW-8, KEYMAP-11, SESSIONS-20).
use crate::core::agent::conversation::transcript::Shown;
use crate::core::agent::conversation::transcript::lay::after_rows;
use crate::core::agent::{Agent, Msg, Start};
use crate::core::shared::At;
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::session;
use crate::core::shared::session::TermNews;
use crate::core::shared::session::{Fact, State};
use crate::core::shared::theme::THEMES;
use crate::core::shared::theme::Theme;
use crate::core::times;
use crate::text::ink::{Place, Row};
use ratatui::text::Line;
use std::time::{Duration, Instant};

const KEY: &str = "notes/a.md";

/// The facts of the root: the key of the session is `ctrl-o`, the agent is `claude-code-acp`.
fn facts() -> AfterFacts {
    AfterFacts {
        empty: vec!["Ask about this note.".into(), String::new()],
        cli: "the command line".into(),
        slot: 0,
        handoff_key: Some("ctrl-o".into()),
        agent: "claude-code-acp".into(),
        last_edit: None,
    }
}

/// The group of a run that started at `at`.
fn group(at: Instant) -> Agent {
    Agent::of(Start {
        name_model: None,
        naming_off: false,
        root: "/r".into(),
        at,
        env: Default::default(),
        shell_env: Default::default(),
        programs: Default::default(),
    })
}

/// The group of a run that started at `at`, with a Claude Code session in the state `state`.
fn with_session(at: Instant, state: State) -> Agent {
    let mut g = group(at);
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
    g.update(Msg::from(TermNews::Terms(Box::new(news))), times::at(at));
    g
}

/// The rows after the items of the chat pane that the group laid from `facts`.
/// The rows after the items of the thread `key` of the group `g`, `w` wide, as the group lays them
/// from the facts of the root, in the colors of `t` with their places filled at `now`: those of the
/// chat pane (`pane`), else those of the session view that waits (MODEL-7, VIEW-8, KEYMAP-11).
fn laid_after(
    g: &Agent,
    (key, w, pane): (&str, usize, bool),
    facts: &AfterFacts,
    (t, now): (&Theme, At),
) -> Vec<Line<'static>> {
    let known = g.known(facts.slot);
    let (rows, names) = after_rows(g.threads().get(key), facts, (w, now.instant, pane), known);
    Shown::lines(&rows, Some(now))
        .named(&names)
        .window(0..rows.len(), |row| row.line(t))
        .lines
}

fn pane_rows(g: &mut Agent, facts: AfterFacts, at: Instant) -> Vec<Row> {
    let known = g.known(facts.slot);
    after_rows(g.threads().get(KEY), &facts, (90, at, true), known).0
}

/// The row of the Claude Code session after the items.
fn session_row_of(rows: &[Row]) -> Row {
    rows.iter()
        .find(|r| r.text.starts_with("the command line"))
        .cloned()
        .expect("the row of the session")
}

// VIEW-8, SESSIONS-20 (review W54X-3): the spinner of a Claude Code session that works turns since
// zendo started: its row holds the place of a spinner from that time.
#[test]
fn the_spinner_of_the_session_turns_since_zendo_started() {
    let born = times::now().instant;
    let mut g = with_session(born, State::Works);
    let row = session_row_of(&pane_rows(&mut g, facts(), born));
    assert!(
        row.places.iter().any(|(_, p)| *p == Place::Spin(born)),
        "{} {:?}",
        row.text,
        row.places
    );
}

// VIEW-8 (review W54X-3): while the agent starts, its spinner turns since the last key in the text;
// the session view that waits shows no such row (HANDOFF-1).
#[test]
fn the_spinner_of_the_start_of_the_agent_turns_since_the_last_edit() {
    let at = times::now().instant;
    let mut g = group(at);
    let start = Msg::start_agent(
        "npx claude-code-acp".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    g.update(start, times::at(at));
    let edit = at + Duration::from_secs(7);
    let facts = AfterFacts {
        last_edit: Some(edit),
        ..facts()
    };
    let rows = pane_rows(&mut g, facts.clone(), at);
    let row = rows.last().expect("a row after the items");
    assert!(row.text.starts_with("starting "), "{}", row.text);
    assert_eq!(
        row.places.iter().map(|(_, p)| *p).collect::<Vec<_>>(),
        [Place::Spin(edit)]
    );
    let t = &THEMES[0];
    let tail = laid_after(&g, (KEY, 90, false), &facts, (t, times::at(at)));
    assert!(
        tail.iter().all(|l| !l.to_string().starts_with("starting ")),
        "{tail:?}"
    );
}

// SESSIONS-20, KEYMAP-11 (review W54X-2): the row of the session names the key that shows it only
// when the keymap has a key for `handoff`, and the draw fills the name of that key.
#[test]
fn the_row_of_the_session_names_no_key_that_the_keymap_lacks() {
    let at = times::now().instant;
    let mut g = with_session(at, State::Idle);
    let row = session_row_of(&pane_rows(&mut g, facts(), at));
    assert!(
        row.places.iter().any(|(_, p)| *p == Place::Key("handoff")),
        "the default keymap has a key"
    );
    let t = &THEMES[0];
    let lines = laid_after(&g, (KEY, 90, true), &facts(), (t, times::at(at)));
    assert!(
        lines
            .iter()
            .any(|l| l.to_string() == "the command line is idle · ctrl-o shows it"),
        "{lines:?}"
    );
    let lacks = AfterFacts {
        handoff_key: None,
        ..facts()
    };
    let row = session_row_of(&pane_rows(&mut g, lacks, at));
    assert_eq!(
        (row.text.as_str(), row.places.len()),
        ("the command line is idle", 0)
    );
}

// MODEL-7, ACT-2: with no item and no turn, the rows after the items are what the chat says, from
// the facts of the root; in the chat pane, a link that is down says why, and the session view that
// waits does not.
#[test]
fn the_rows_after_the_items_come_from_the_facts_of_the_root() {
    let at = times::now().instant;
    let mut g = group(at);
    let rows = pane_rows(&mut g, facts(), at);
    let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["Ask about this note.", ""]);
    g.update(Msg::agent_down("no agent".into()), times::at(at));
    let rows = pane_rows(&mut g, facts(), at);
    let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    assert!(
        texts[2..]
            .iter()
            .any(|r| r.starts_with("no agent. Run `zendo doctor`")),
        "{texts:?}"
    );
    let t = &THEMES[0];
    let tail = laid_after(&g, (KEY, 90, false), &facts(), (t, times::at(at)));
    let tail: Vec<String> = tail.iter().map(|l| l.to_string()).collect();
    assert_eq!(tail, ["Ask about this note.", ""]);
}
