//! The names of the threads without an app (COMP-4): the conversation of an agent session for the
//! question of its name, and whether it has one to name.
use super::super::{Msg, Threads, update};
use crate::core::shared::agent::{NameMsg, NameOut, name_prompt, session_key};
use crate::core::times;

/// The threads where agent session 0 has a question and an answer, session 1 only a question, and
/// session 3 only an agent message.
fn threads() -> Threads {
    let mut th = Threads::default();
    let at = times::now();
    let mut say = |n: usize, user: bool, text: &str| {
        let (key, text) = (session_key(n), text.to_string());
        let msg = match user {
            true => Msg::User { key, text },
            false => Msg::Text { key, text },
        };
        update(&mut th, msg, at);
    };
    say(0, true, "what is a monad");
    say(0, false, "a monoid in the category of endofunctors");
    say(1, true, "a question with no answer");
    say(3, false, "an answer to no question");
    th
}

// NAMES-2, NAMES-15, COMP-8: the threads build the question for the name of an agent session from
// its conversation and the names that the other sessions took; a session with no thread gets none.
#[test]
fn the_question_for_a_name_names_the_conversation_of_its_session() {
    let th = threads();
    let taken = vec!["tea".to_string()];
    let asked = th.names(NameMsg::Question {
        n: 0,
        id: "c".into(),
        taken: taken.clone(),
    });
    let items = &th.get(&session_key(0)).expect("the thread").items;
    let Some(NameOut::Ask { n: 0, id, prompt }) = asked else {
        panic!("{asked:?}")
    };
    assert_eq!((id.as_str(), prompt), ("c", name_prompt(&taken, items)));
    let none = th.names(NameMsg::Question {
        n: 2,
        id: "e".into(),
        taken,
    });
    assert!(none.is_none(), "{none:?}");
}

// NAMES-1, NAMES-10, COMP-8: the threads tell which agent sessions with no name have a conversation
// to name, a question of the user and a complete agent message, with its size and the start of its
// turn; a session with only a question, only an answer, or no thread, is not due.
#[test]
fn a_session_is_due_for_a_name_when_its_conversation_has_a_question_and_an_answer() {
    let th = threads();
    let unnamed = [(0, "c"), (1, "d"), (2, "e"), (3, "f")];
    let unnamed = unnamed.map(|(n, id)| (n, id.to_string())).to_vec();
    let due = th.names(NameMsg::Due(unnamed));
    let items = &th.get(&session_key(0)).expect("the thread").items;
    let size = items.told(false).size;
    assert!(
        matches!(&due, Some(NameOut::Due(d)) if d[..] == [(0, "c".to_string(), size, None)]),
        "{due:?}"
    );
}
