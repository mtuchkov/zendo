use super::{Event, Shared, Start};
use agent_client_protocol::v1::schema::{ContentBlock, SystemPromptMode};
use std::path::Path;
use tokio::sync::mpsc::unbounded_channel;

fn start(text: Option<&str>, takes: bool) -> Start<'_> {
    Start {
        cwd: Path::new("/repo"),
        text,
        takes,
    }
}

// CLAUDE-9: the start instructions go as the system prompt of the session, added to the
// instructions of the agent (`append`), as one text block.
#[test]
fn the_start_instructions_go_as_a_system_prompt_to_append() {
    let prompt = start(Some("end with KIWI"), true).system_prompt();
    let prompt = prompt.expect("a system prompt");
    assert_eq!(prompt.mode, SystemPromptMode::Append);
    assert_eq!(prompt.content, vec![ContentBlock::from("end with KIWI")]);
}

// CLAUDE-9, CLAUDE-84: no text gives no system prompt, and an agent that takes none gets none.
#[test]
fn no_text_or_an_agent_that_takes_none_gets_no_system_prompt() {
    assert!(start(None, true).system_prompt().is_none(), "no text");
    assert!(
        start(Some("rules"), false).system_prompt().is_none(),
        "no capability"
    );
}

// CLAUDE-84: a session that started without the text that zendo gave tells its thread; one with
// the text, or with no text to give, tells nothing.
#[test]
fn a_session_without_the_text_that_zendo_gave_tells_its_thread() {
    let (tx, mut rx) = unbounded_channel();
    let shared = Shared::new(tx);
    start(Some("rules"), false).started(&shared, "(chat)");
    start(Some("rules"), true).started(&shared, "(chat 2)");
    start(None, false).started(&shared, "(chat 3)");
    let told = rx.try_recv();
    assert!(
        matches!(&told, Ok(Event::NoInstructions { key }) if key == "(chat)"),
        "{told:?}"
    );
    assert!(
        rx.try_recv().is_err(),
        "only the session without the text tells"
    );
}
