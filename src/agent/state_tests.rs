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

// CLAUDE-67: a panic while the state of the link is in use (its lock held) leaves the state as it
// was at the panic: what came before the panic and what the panicking step changed stay, and the
// next notification, request and command read and change the state as before.
#[test]
fn a_panic_while_the_state_is_in_use_leaves_the_link_working() {
    let (s, mut rx) = shared();
    let id = SessionId::new("s1");
    s.state().keys.insert("s1".into(), "k1".into());
    s.agent_commands(Vec::new());
    s.options(&id, &codex_options());
    while rx.try_recv().is_ok() {}
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut state = s.state();
        state.keys.insert("s2".into(), "k2".into());
        panic!("a panic while the state is in use");
    }));
    assert!(panicked.is_err() && s.state.is_poisoned(), "the panic held the lock and poisoned it");
    assert_eq!(s.key_of(&id), "k1", "the key from before the panic stays");
    assert_eq!(s.key_of(&SessionId::new("s2")), "k2", "the change of the step that panicked stays");
    assert!(matches!(s.intercept(&id, "/model gpt-5.5"), Some(Action::Set { .. })), "the settings from before the panic stay");
    s.agent_commands(Vec::new());
    assert!(matches!(rx.try_recv(), Ok(Event::Commands { .. })), "the commands go to the app");
    s.forget(&id);
}
