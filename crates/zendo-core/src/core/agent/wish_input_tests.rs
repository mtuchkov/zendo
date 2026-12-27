//! The acts on a chat input that the root asks of the agent group, which the group decides with
//! its own facts (ADR 0048, rule 2; COMP-4): a model and a message, and its model and its
//! out-messages.
use super::{AnswerKey, InputWish, SpecTask};
use crate::core::agent::conversation::transcript;
use crate::core::agent::{Agent, Msg, Out, Told, Wish, support};
use crate::core::app;
use crate::core::shared::agent::{self as shared_agent, Attachment};
use crate::core::shared::input_out::InputOut;
use crate::core::times;
use std::path::PathBuf;

fn wish(g: &mut Agent, wish: InputWish) -> Vec<Out> {
    g.update(Msg::Wish(Wish::Input(wish)), times::now())
}

fn label(outs: &[Out]) -> Option<&str> {
    outs.iter().find_map(|o| match o {
        Out::Chat(InputOut::Label(l)) => Some(l.as_str()),
        _ => None,
    })
}

fn flash(outs: &[Out]) -> Option<&str> {
    outs.iter().find_map(|o| match o {
        Out::Flash(text) => Some(text.as_str()),
        _ => None,
    })
}

fn took(outs: &[Out]) -> bool {
    outs.iter()
        .any(|o| matches!(o, Out::Told(Told::QuestionTook)))
}

// CLAUDE-17, CLAUDE-37: a pasted image takes the lowest number that no chip of its input has,
// and the group tells the label of the chip.
#[test]
fn a_pasted_image_takes_the_lowest_free_number_of_its_input() {
    let mut g = Agent::default();
    let paste = |slot| InputWish::PasteImage {
        slot,
        path: PathBuf::from("/tmp/b.png"),
    };
    let first = wish(&mut g, paste(0));
    assert!(label(&first).is_some_and(|l| l.contains("Image #1")));
    let second = wish(&mut g, paste(0));
    assert!(label(&second).is_some_and(|l| l.contains("Image #2")));
    // Another input has its own numbers.
    let other = wish(&mut g, paste(1));
    assert!(label(&other).is_some_and(|l| l.contains("Image #1")));
}

// CLAUDE-37, CLAUDE-39: an image that waits for the question of an agent that takes no images goes
// as a file link, and the group says so in the words of the root; with no image it says nothing.
#[test]
fn the_group_tells_that_images_go_as_links() {
    let mut g = Agent::default();
    let links = |slot| InputWish::ImagesAsLinks {
        slot,
        words: "no images here".into(),
    };
    assert_eq!(flash(&wish(&mut g, links(0))), None, "no image waits");
    let image = Attachment::Image(PathBuf::from("/tmp/a.png"));
    g.update(Msg::input_give_attach(0, vec![image]), times::now());
    assert_eq!(flash(&wish(&mut g, links(0))), Some("no images here"));
    assert_eq!(flash(&wish(&mut g, links(1))), None, "another input");
}

/// A question of the agent with `many` choices, in the thread of session 0.
fn asked(g: &mut Agent, many: bool) {
    let q = shared_agent::Question {
        field: "f".into(),
        text: "which".into(),
        choices: vec![("1".into(), "one".into()), ("2".into(), "two".into())],
        many,
        other: None,
    };
    let item = app::Item::Question(Box::new(app::Ask::new(7, vec![q])));
    g.update(
        support::to_thread(transcript::Msg::Item {
            key: app::session_key(0),
            item,
        }),
        times::now(),
    );
}

fn key(act: AnswerKey) -> InputWish {
    InputWish::QuestionKey {
        key: app::session_key(0),
        slot: 0,
        act,
    }
}

// ACT-5: the keys of a question go to it only while the thread asks one: up and down move its
// cursor while the input is empty; with text in the input they stay with the input.
#[test]
fn the_keys_of_a_question_go_to_it_while_the_thread_asks() {
    let mut g = Agent::default();
    assert!(!took(&wish(&mut g, key(AnswerKey::Down))), "no question");
    asked(&mut g, false);
    assert!(took(&wish(&mut g, key(AnswerKey::Down))));
    g.update(Msg::input_type(0, "own".into()), times::now());
    assert!(
        !took(&wish(&mut g, key(AnswerKey::Up))),
        "the input has text"
    );
}

// ACT-5: the toggle key picks a choice only of a question with many answers, in an empty input.
#[test]
fn the_toggle_key_picks_only_in_a_question_with_many_answers() {
    let mut g = Agent::default();
    asked(&mut g, false);
    assert!(!took(&wish(&mut g, key(AnswerKey::Toggle))));
    let mut h = Agent::default();
    asked(&mut h, true);
    assert!(took(&wish(&mut h, key(AnswerKey::Toggle))));
}

// ACT-5, ACT-11: send answers the question with the text of the input, which leaves the input.
#[test]
fn send_answers_the_question_with_the_text_of_the_input() {
    let mut g = Agent::default();
    asked(&mut g, false);
    g.update(Msg::input_type(0, " mine ".into()), times::now());
    assert!(took(&wish(&mut g, key(AnswerKey::Send))));
    assert!(g.input_empty(0), "the text left the input");
    assert!(
        g.threads()
            .get(&app::session_key(0))
            .is_some_and(|t| t.asking().is_none())
    );
}

fn task(blocks: Option<(usize, String, String)>) -> InputWish {
    InputWish::SpecTask(Box::new(SpecTask {
        slot: 0,
        path: PathBuf::from("/n/a.md"),
        question: "Turn a.md into specifications".into(),
        chip: "note to spec".into(),
        task: "the task".into(),
        blocks,
        there: "it is there".into(),
        put: "it waits".into(),
    }))
}

// SPEC-9, SPEC-10: with no free session the task goes first into the input of the chat that
// shows, and the group says so; a task that is in the input already stays once; a chat that did
// not open takes nothing.
#[test]
fn the_task_of_a_spec_goes_into_the_input_once() {
    let mut g = Agent::default();
    assert!(
        wish(&mut g, task(None)).is_empty(),
        "the chat does not show"
    );
    g.update(Msg::view_show(), times::now());
    assert_eq!(flash(&wish(&mut g, task(None))), Some("it waits"));
    assert!(g.input_text(0).starts_with("/new Turn a.md"));
    assert_eq!(flash(&wish(&mut g, task(None))), Some("it is there"));
}

// SESSIONS-4: a slot where Claude Code does not run lets the task go.
#[test]
fn the_task_of_a_spec_goes_while_claude_code_does_not_run() {
    let mut g = Agent::default();
    g.update(Msg::view_show(), times::now());
    let blocks = Some((0, app::session_key(0), "open in Claude Code".into()));
    let outs = wish(&mut g, task(blocks));
    assert!(!outs.iter().any(|o| matches!(o, Out::Told(Told::CliBlocks))));
    assert_eq!(flash(&outs), Some("it waits"));
}

/// The news of the runtime where the shell of each terminal of `commands` ran its command, whose
/// output is `ok`.
fn shell_results(commands: &[&str]) -> Msg {
    use crate::core::shared::session::output::Output;
    use crate::core::shared::session::{Fact, News, State, TermNews};
    use crate::text::terminal::shell;
    let mut facts = vec![None; shell(commands.len())];
    for (t, command) in commands.iter().enumerate() {
        let result = Output {
            command: (*command).into(),
            exit: Some(0),
            text: "ok".into(),
            dropped: 0,
            done: true,
        };
        facts[shell(t)] = Some(Fact {
            state: State::Waits,
            pid: None,
            busy: false,
            pending: None,
            result: Some(result),
        });
    }
    let news = News {
        facts,
        ..News::default()
    };
    Msg::from(TermNews::Terms(Box::new(news)))
}

fn terminal_result() -> InputWish {
    use crate::core::shared::SESSIONS;
    use crate::core::shared::session::TERMINALS;
    InputWish::TerminalResult {
        slot: 0,
        names: (0..SESSIONS + TERMINALS).map(|n| format!("t{n}")).collect(),
        none: "no result yet".into(),
    }
}

// TERM-24, TERM-33: the result of the last command of a terminal goes into the input under the
// name of the terminal; with no result the group says so and the input picks nothing.
#[test]
fn the_result_of_a_terminal_goes_into_the_input() {
    let mut g = Agent::default();
    let outs = wish(&mut g, terminal_result());
    assert_eq!(flash(&outs), Some("no result yet"));
    assert!(g.input_empty(0));
    g.update(Msg::term_open_shell(0, "/repo".into()), times::now());
    g.update(shell_results(&["make"]), times::now());
    let outs = wish(&mut g, terminal_result());
    assert_eq!(flash(&outs), None);
    let text = g.input_text(0);
    assert!(
        text.contains("Terminal t5: `make`") && text.contains("ok"),
        "{text}"
    );
}

// SESSIONS-4, SPEC-10: while Claude Code runs in the slot, no task goes into the input: the thread
// says so with the words of the root, and the group tells the root.
#[test]
fn the_task_of_a_spec_waits_while_claude_code_runs() {
    use crate::core::shared::session::{Fact, News, SLOTS, State, TermNews};
    let mut g = Agent::default();
    g.update(Msg::view_show(), times::now());
    let mut facts = vec![None; SLOTS];
    facts[0] = Some(Fact {
        state: State::Waits,
        pid: Some(7),
        busy: false,
        pending: None,
        result: None,
    });
    let news = News {
        facts,
        ..News::default()
    };
    g.update(Msg::from(TermNews::Terms(Box::new(news))), times::now());
    let blocks = Some((0, app::session_key(0), "open in Claude Code".into()));
    let outs = wish(&mut g, task(blocks));
    assert!(outs.iter().any(|o| matches!(o, Out::Told(Told::CliBlocks))));
    assert_eq!(flash(&outs), None);
    assert!(g.input_empty(0), "no task in the input");
    let thread = g.threads().get(&app::session_key(0)).expect("the thread");
    assert!(
        thread
            .items
            .iter()
            .any(|i| matches!(i, app::Item::Info(t) if t == "open in Claude Code"))
    );
}

// TERM-28, TERM-31: the key again takes the next terminal with a result, in place of the result
// that it put: the input holds one result at a time, and after the last terminal the first again.
#[test]
fn the_key_again_takes_the_next_terminal() {
    let mut g = Agent::default();
    for t in 0..2 {
        g.update(Msg::term_open_shell(t, "/repo".into()), times::now());
    }
    g.update(shell_results(&["make", "test"]), times::now());
    let mut names = Vec::new();
    for _ in 0..3 {
        wish(&mut g, terminal_result());
        let text = g.input_text(0);
        assert_eq!(text.matches("Terminal ").count(), 1, "one result: {text}");
        names.push(
            ["t5", "t6"]
                .into_iter()
                .find(|n| text.contains(n))
                .expect("a terminal"),
        );
    }
    assert_ne!(names[0], names[1], "the next terminal: {names:?}");
    assert_eq!(names[0], names[2], "the first again: {names:?}");
}
