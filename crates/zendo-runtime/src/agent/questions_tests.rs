use super::{
    Answer, CreateElicitationRequest, CreateElicitationResponse, ElicitationContentValue,
    ElicitationSchema, Event, Pick, Question, Shared, ask, content, questions_of,
};
use agent_client_protocol::Error;
use agent_client_protocol::v1::schema::{ElicitationFormMode, ElicitationSessionScope, SessionId};
use agent_client_protocol::v1::schema::{PromptResponse, StopReason};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// The form of the Claude adapter for one question and its own answer (AskUserQuestion).
fn form(json: serde_json::Value) -> ElicitationSchema {
    serde_json::from_value(json).unwrap()
}

// ACT-4: a single question takes its text from the message, its choices from `oneOf`, and its own
// answer from the free field beside it.
#[test]
fn a_form_is_questions_with_choices() {
    let s = form(serde_json::json!({
        "type": "object",
        "properties": {
            "question_0": {"type": "string", "title": "DB", "oneOf": [{"const": "pg", "title": "Postgres"}, {"const": "lite", "title": "SQLite"}]},
            "question_0_custom": {"type": "string", "title": "Other"}
        }
    }));
    let q = questions_of("Which database?", &s);
    assert_eq!(q.len(), 1);
    assert_eq!(
        (q[0].text.as_str(), q[0].many, q[0].other.as_deref()),
        ("Which database?", false, Some("question_0_custom"))
    );
    assert_eq!(
        q[0].choices,
        vec![
            ("pg".to_string(), "Postgres".to_string()),
            ("lite".into(), "SQLite".into())
        ]
    );
}

// ACT-4: with more questions, each takes its text from its description; an array is many choices.
#[test]
fn more_questions_and_many_choices() {
    let s = form(serde_json::json!({
        "type": "object",
        "properties": {
            "question_0": {"type": "string", "description": "Which?", "oneOf": [{"const": "a", "title": "A"}]},
            "question_1": {"type": "array", "description": "Which ones?", "items": {"anyOf": [{"const": "x", "title": "X"}, {"const": "y", "title": "Y"}]}}
        }
    }));
    let q = questions_of("Please answer the following questions.", &s);
    assert_eq!(
        q.iter()
            .map(|q| (q.text.as_str(), q.many))
            .collect::<Vec<_>>(),
        vec![("Which?", false), ("Which ones?", true)]
    );
}

// ACT-4: the picks of the user are the content of the form: one value, many values, own text.
#[test]
fn the_picks_are_the_content() {
    let qs = vec![
        Question {
            field: "question_0".into(),
            choices: vec![("pg".into(), "Postgres".into())],
            other: Some("question_0_custom".into()),
            ..Default::default()
        },
        Question {
            field: "question_1".into(),
            many: true,
            choices: vec![("x".into(), "X".into())],
            ..Default::default()
        },
    ];
    let picks = vec![
        Pick {
            values: vec![],
            own: "MySQL".into(),
        },
        Pick {
            values: vec!["x".into()],
            own: String::new(),
        },
    ];
    let c = content(&qs, &picks);
    assert_eq!(
        c.get("question_0_custom"),
        Some(&ElicitationContentValue::String("MySQL".into()))
    );
    assert_eq!(
        c.get("question_1"),
        Some(&ElicitationContentValue::StringArray(vec!["x".into()]))
    );
    assert_eq!(c.get("question_0"), None);
}

/// A form of one question with the choices `yes` and `no`, for the session `sid`.
fn form_of(sid: &str) -> CreateElicitationRequest {
    let schema = form(serde_json::json!({
        "type": "object",
        "properties": {
            "question_0": {"type": "string", "oneOf": [{"const": "yes", "title": "Yes"}, {"const": "no", "title": "No"}]}
        }
    }));
    let scope = ElicitationSessionScope::new(SessionId::new(sid));
    CreateElicitationRequest::new(ElicitationFormMode::new(scope, schema), "Shall I go on?")
}

/// A connection with the sessions `s1` of the thread `k1` and `s2` of `k2`; in each thread one
/// question of the agent and one permission request wait, and their answers go to `said`.
fn waiting_in_two_threads() -> (Shared, UnboundedReceiver<Event>, Arc<Mutex<Vec<String>>>) {
    let (events, mut rx) = unbounded_channel();
    let s = Shared::new(events);
    let said = Arc::new(Mutex::new(Vec::new()));
    for (n, (id, key)) in [("s1", "k1"), ("s2", "k2")].into_iter().enumerate() {
        s.keys.lock().unwrap().insert(id.into(), key.into());
        let to = said.clone();
        let respond = move |r: CreateElicitationResponse| {
            to.lock()
                .unwrap()
                .push(format!("{key} question: {:?}", r.action));
        };
        ask(&s, form_of(id), respond);
        let to = said.clone();
        let answer: Answer = Box::new(move |option| {
            to.lock()
                .unwrap()
                .push(format!("{key} permission: {option:?}"));
        });
        let request = 100 + n as u64;
        s.answers
            .lock()
            .unwrap()
            .insert(request, (key.into(), answer));
    }
    // The questions told the app; the test reads the events after them.
    while rx.try_recv().is_ok() {}
    (s, rx, said)
}

/// The thread keys of the questions and of the permission requests that still wait.
fn waiting(s: &Shared) -> (Vec<String>, Vec<String>) {
    let replies = s
        .replies
        .lock()
        .unwrap()
        .values()
        .map(|(k, _)| k.clone())
        .collect();
    let answers = s
        .answers
        .lock()
        .unwrap()
        .values()
        .map(|(k, _)| k.clone())
        .collect();
    (replies, answers)
}

// ACT-4, FORK-10: the end of the turn of a thread, also with an error, cancels each question and
// each permission request of the agent that waits in it, and drops them: a late answer of the user
// reaches the agent no more, and they do not pile up. What waits in another thread still waits.
#[test]
fn the_end_of_a_turn_cancels_what_waits_in_its_thread() {
    let (s, mut rx, said) = waiting_in_two_threads();
    s.end_turn("k1".into(), Ok(PromptResponse::new(StopReason::EndTurn)));
    assert_eq!(
        *said.lock().unwrap(),
        ["k1 question: Cancel", "k1 permission: None"],
        "cancelled for the agent"
    );
    assert_eq!(waiting(&s), (vec!["k2".into()], vec!["k2".into()]));
    assert!(matches!(rx.try_recv(), Ok(Event::TurnEnd { key, .. }) if key == "k1"));
    s.end_turn("k2".into(), Err(Error::internal_error()));
    assert_eq!(said.lock().unwrap().len(), 4, "{said:?}");
    assert_eq!(waiting(&s), (vec![], vec![]));
    assert!(matches!(rx.try_recv(), Ok(Event::Error { .. })));
    assert!(
        matches!(rx.try_recv(), Ok(Event::TurnEnd { key, stop }) if key == "k2" && stop == "error")
    );
}

// ACT-4: a cancel of the turn of a thread answers each permission request and each question of the
// agent that waits in it as cancelled, as ACP requires after `session/cancel`.
#[test]
fn a_cancel_answers_what_waits_in_its_thread() {
    let (s, _rx, said) = waiting_in_two_threads();
    s.drop_waiting("k2");
    assert_eq!(
        *said.lock().unwrap(),
        ["k2 question: Cancel", "k2 permission: None"]
    );
    assert_eq!(waiting(&s), (vec!["k1".into()], vec!["k1".into()]));
}
