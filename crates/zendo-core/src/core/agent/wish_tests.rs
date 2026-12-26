//! The acts that the root asks of the agent group, which the group decides with its own facts
//! (ADR 0048, rule 2; COMP-4): a model and a message, and its model and its out-messages.
use super::Wish;
use crate::core::agent::{Agent, Msg, Out, Told};
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::session::{Fact, News, State, TERMINALS, TermNews};
use crate::core::times;
use crate::text::terminal::shell;

fn wish(g: &mut Agent, wish: Wish) -> Vec<Out> {
    g.update(Msg::Wish(wish), times::now())
}

/// The news of the runtime where the slot `n` waits for the user, and each terminal in `busy`
/// runs a command.
fn news(n: usize, busy: &[usize]) -> News {
    let mut facts = vec![None; shell(TERMINALS)];
    let fact = |busy| Fact {
        state: State::Waits,
        pid: Some(7),
        busy,
        pending: None,
        result: None,
    };
    facts[n] = Some(fact(false));
    busy.iter()
        .for_each(|&t| facts[shell(t)] = Some(fact(true)));
    News {
        facts,
        ..News::default()
    }
}

/// The group with the rows `rows` after the items of the thread `a`.
fn with_rows(rows: &[&str]) -> Agent {
    let mut g = Agent::default();
    let facts = AfterFacts {
        empty: rows.iter().map(|r| r.to_string()).collect(),
        ..AfterFacts::default()
    };
    g.update(Msg::lay_after("a".into(), 1000, facts), times::now());
    g
}

// TERM-1, TERM-21: with no block under the cursor of a transcript in focus, `F5` shows the next
// terminal, as the message of the next terminal does.
#[test]
fn f5_without_a_block_shows_the_next_terminal() {
    let (mut g, mut h) = (Agent::default(), Agent::default());
    let key = Wish::TerminalKey {
        run: false,
        focused: false,
    };
    let said = format!("{:?}", wish(&mut g, key));
    let next = format!("{:?}", h.update(Msg::term_next(), times::now()));
    assert_eq!(said, next);
}

// FILES-105: a command goes into a free terminal; with every terminal busy the group tells the
// words of the status bar instead.
#[test]
fn a_command_waits_for_a_free_terminal() {
    let put = || Wish::PutCommand {
        command: "sysctl".into(),
        busy: "all busy".into(),
    };
    let flash = |outs: &[Out]| {
        outs.iter()
            .any(|o| matches!(o, Out::TermFlash(w) if w == "all busy"))
    };
    let mut g = Agent::default();
    assert!(!flash(&wish(&mut g, put())), "a free terminal");
    let busy: Vec<usize> = (0..TERMINALS).collect();
    g.update(
        Msg::from(TermNews::Terms(Box::new(news(1, &busy)))),
        times::now(),
    );
    assert_eq!(g.free_terminal(), None);
    assert!(flash(&wish(&mut g, put())), "every terminal is busy");
}

// PANES-50: the selection of the transcript is final: the group tells the text under its cursor.
#[test]
fn the_group_tells_the_selected_text() {
    let mut g = with_rows(&["hello", "world", "", "after"]);
    let outs = wish(&mut g, Wish::Select);
    let text = outs.into_iter().find_map(|o| match o {
        Out::Told(Told::Selected(text)) => Some(text),
        _ => None,
    });
    assert_eq!(text.as_deref(), Some("hello\nworld"));
}

// SESSIONS-4: while Claude Code runs in the slot, another question of its chat does not go, and
// the thread says so; a slot where it does not run lets it go.
#[test]
fn a_question_waits_while_claude_code_runs_in_the_slot() {
    let blocks = |slot| Wish::CliBlocks {
        slot,
        key: "s1".into(),
        words: "open in Claude Code".into(),
    };
    let told = |outs: &[Out]| outs.iter().any(|o| matches!(o, Out::Told(Told::CliBlocks)));
    let mut g = Agent::default();
    assert!(!told(&wish(&mut g, blocks(1))), "no Claude Code runs");
    g.update(
        Msg::from(TermNews::Terms(Box::new(news(1, &[])))),
        times::now(),
    );
    assert!(told(&wish(&mut g, blocks(1))), "Claude Code runs in slot 1");
}

// FLOAT-19, FLOAT-21: a closed float asks for its title quietly while zendo is offline: the titles
// then wait for no question.
#[test]
fn a_closed_float_asks_quietly_offline() {
    let at = chrono::DateTime::UNIX_EPOCH.with_timezone(&chrono::Local);
    let closed = |offline| Wish::TitleClosed {
        opened: at,
        path: "/r/n.md".into(),
        text: "body".into(),
        offline,
    };
    let waits = |offline| {
        let mut g = Agent::default();
        wish(&mut g, closed(offline));
        g.titles_wait()
    };
    let quiet = |quiet| {
        let mut g = Agent::default();
        let msg = Msg::title_closed(at, "/r/n.md".into(), "body".into(), quiet);
        g.update(msg, times::now());
        g.titles_wait()
    };
    assert_ne!(quiet(false), quiet(true), "a quiet close waits otherwise");
    assert_eq!(waits(false), quiet(false), "online");
    assert_eq!(waits(true), quiet(true), "offline");
}
