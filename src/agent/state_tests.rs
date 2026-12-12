use super::*;
use agent_client_protocol::v1::schema::{SessionConfigOptionCategory, SessionConfigSelectOption};
use super::super::settings::Action;

/// The model option of the Codex adapter, of the category `model`.
pub(in crate::agent) fn codex_options() -> Vec<SessionConfigOption> {
    let models = vec![SessionConfigSelectOption::new("gpt-5.5", "GPT 5.5")];
    vec![SessionConfigOption::select("model", "Model", "gpt-5.5", models).category(SessionConfigOptionCategory::Model)]
}

/// A `Shared` and the receiver of its events.
pub(in crate::agent) fn shared() -> (Shared, UnboundedReceiver<Event>) {
    let (events, rx) = unbounded_channel();
    let s = Shared::new(events);
    (s, rx)
}

// Refs #193; no requirement covers it yet. A panic while the state of the link is in use (its lock
// held) does not break the later users of the link: the next notification, request and command
// read and change the state as before.
#[test]
fn a_panic_while_the_state_is_in_use_leaves_the_link_working() {
    let (s, mut rx) = shared();
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _state = s.state();
        panic!("a panic while the state is in use");
    }));
    assert!(panicked.is_err() && s.state.is_poisoned(), "the panic held the lock and poisoned it");
    let id = SessionId::new("s1");
    assert_eq!(s.key_of(&id), "s1", "a session with no key keeps its id");
    s.agent_commands(Vec::new());
    s.options(&id, &codex_options());
    assert!(matches!(s.intercept(&id, "/model gpt-5.5"), Some(Action::Set { .. })), "the settings of the session are read");
    s.forget(&id);
    assert!(matches!(rx.try_recv(), Ok(Event::Commands { .. })), "the commands go to the app");
}
