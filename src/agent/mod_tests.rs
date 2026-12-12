use super::*;
use crate::testing::waits::WITHIN;
use state::tests::shared;

async fn end_of(link: impl Future<Output = Result<(), agent_client_protocol::Error>> + Send + 'static) -> Event {
    let (s, mut rx) = shared();
    watch(Arc::new(s), link);
    let event = tokio::time::timeout(WITHIN, rx.recv()).await.unwrap_or_else(|_| panic!("not within {WITHIN:?}: the event of the end of the link"));
    event.expect("the link ended with no event to the app")
}

async fn panics() -> Result<(), agent_client_protocol::Error> {
    panic!("a panic in the link")
}

// CLAUDE-4: when the link stops, the app gets the reason.
#[tokio::test]
async fn the_end_of_the_link_tells_the_app_that_the_agent_stopped() {
    let e = end_of(async { Ok(()) }).await;
    assert!(matches!(e, Event::Exited { ref text } if text == "agent stopped"), "{e:?}");
}

// CLAUDE-4: a panic in the link ends it as a stop does: the app gets `Exited` with the panic, and not
// a link that answers no command.
#[tokio::test]
async fn a_panic_in_the_link_tells_the_app_that_the_link_failed() {
    let e = end_of(panics()).await;
    assert!(matches!(e, Event::Exited { ref text } if text == "the agent link failed: a panic in the link"), "{e:?}");
}

async fn panics_with_text() -> Result<(), agent_client_protocol::Error> {
    std::panic::panic_any(format!("a panic with a text of {} words", 6))
}

// CLAUDE-4: the reason shows the message of the panic as it is, also a `String`.
#[tokio::test]
async fn the_reason_of_a_panic_is_its_message() {
    let e = end_of(panics_with_text()).await;
    assert!(matches!(e, Event::Exited { ref text } if text == "the agent link failed: a panic with a text of 6 words"), "{e:?}");
}
