//! The acts that the root asks of the agent group, which the group decides with its own facts
//! (ADR 0048, rule 2; COMP-4): a model and a message, and its model and its out-messages.
use super::Wish;
use crate::core::agent::{Agent, Msg, Out, Told};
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

// FORK-20: the terminal of a fork is its own slot, else a free one, as the message of the slot of a
// fork gives it with the slot that the group holds for the end of a turn: none here.
#[test]
fn a_fork_gets_a_slot_of_its_terminal() {
    let (mut g, mut h) = (Agent::default(), Agent::default());
    let said = format!("{:?}", wish(&mut g, Wish::ForkSlot(3)));
    let slot = format!("{:?}", h.update(Msg::term_fork_slot(3, None), times::now()));
    assert!(said.contains("ForkSlot(Some("), "{said}");
    assert_eq!(said, slot);
}

// FORK-20, HANDOFF-1: with every slot of a fork taken by a fork whose terminal ended, a new fork
// takes such a slot, but never the slot that the group holds for the end of a turn.
#[test]
fn a_fork_never_takes_the_slot_that_waits_for_the_end_of_a_turn() {
    use crate::core::shared::SESSIONS;
    use crate::core::shared::session::FORK_SLOTS;
    let first = SESSIONS + TERMINALS;
    let mut g = Agent::default();
    (0..FORK_SLOTS).for_each(|zid| drop(wish(&mut g, Wish::ForkSlot(zid))));
    g.update(Msg::hold_start(first, times::now().instant), times::now());
    assert_eq!(
        g.hold().map(|h| h.n),
        Some(first),
        "the group holds the slot"
    );
    let slot = wish(&mut g, Wish::ForkSlot(99))
        .into_iter()
        .find_map(|o| match o {
            Out::ForkSlot(n) => Some(n),
            _ => None,
        });
    assert_eq!(
        slot,
        Some(Some(first + 1)),
        "the next slot whose fork ended"
    );
}

// INTER-10: with the cursor of the transcript on no step, `a` puts no chip of a step into the chat
// input, and the group tells no step.
#[test]
fn with_no_step_under_the_cursor_no_chip_goes() {
    let mut g = Agent::default();
    let outs = wish(
        &mut g,
        Wish::StepToChat {
            key: "s0".into(),
            slot: 0,
        },
    );
    assert!(outs.is_empty(), "{outs:?}");
    assert!(g.chip_labels(0).is_empty(), "no chip");
}

// FILES-29: while the agent has no time for it (here: no agent runs), the recap of a worktree does
// not start, and the group tells it, so that the next check asks again.
#[test]
fn the_recap_of_a_worktree_waits_for_the_agent() {
    let mut g = Agent::default();
    assert!(!g.takes_worktree_recap());
    let recap = Wish::WorktreeRecap {
        key: "recap:.worktrees/1".into(),
        rel: ".worktrees/1".into(),
        hash: "h".into(),
        prompt: "p".into(),
    };
    let outs = wish(&mut g, recap);
    assert!(
        matches!(&outs[..], [Out::Told(Told::RecapBusy)]),
        "{outs:?}"
    );
}

// PANES-15, D-O7: the chat key hides a chat that shows and lets go of its pin, and the group tells
// the root; a chat that does not show the group leaves to the root to open, with the float and the
// look of the root.
#[test]
fn the_chat_key_hides_the_chat_or_asks_the_root_to_show_it() {
    let hidden = |outs: &[Out]| {
        outs.iter()
            .any(|o| matches!(o, Out::Told(Told::ChatHidden)))
    };
    let mut g = Agent::default();
    let outs = wish(&mut g, Wish::ToggleChat);
    assert!(outs.iter().any(|o| matches!(o, Out::OpenPanel)), "{outs:?}");
    assert!(!hidden(&outs) && !g.chat_shown(), "the root opens it");
    g.update(Msg::view_show(), times::now());
    g.update(Msg::view_pin("all".into()), times::now());
    assert!(g.chat_pinned().is_some(), "the chat is pinned");
    let outs = wish(&mut g, Wish::ToggleChat);
    assert!(hidden(&outs) && !outs.iter().any(|o| matches!(o, Out::OpenPanel)));
    assert!(!g.chat_shown());
    assert_eq!(g.chat_pinned(), None, "the hide lets go of the pin");
}
