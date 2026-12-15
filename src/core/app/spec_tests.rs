//! The task of note to spec (docs/zendo/note-to-spec.md).
use super::{Pass, free_session, session_key, spec_question, spec_task};
use crate::agent;
use crate::core::app::cmd::Cmd;
use crate::core::app::new::tests;
use crate::core::app::{chat, events, info, step};
use crate::core::shared::Item;
use crate::core::{agent as core_agent, link, transcript};
use std::slice;

// SPEC-2, SPEC-4: the task names the note and the project structure, asks to update or to write a
// specification for each topic, asks for the plan before the edits, and keeps the note unchanged.
#[test]
fn the_spec_task_asks_for_a_plan_first() {
    let task = spec_task("docs/notes/2026-11-17-tea.md");
    assert!(
        task.contains("docs/notes/2026-11-17-tea.md") && !task.contains("{{"),
        "{task}"
    );
    assert!(
        task.contains("project-structure.toml") && task.contains("AGENTS.md"),
        "{task}"
    );
    assert!(
        task.contains("update the specification that covers the topic")
            && task.contains("write a new specification"),
        "{task}"
    );
    let plan = task.find("Answer first").unwrap();
    assert!(
        plan < task.find("Then make the edits").unwrap(),
        "the plan before the edits"
    );
    assert!(
        task.contains("Do not change the note") && task.contains("status: draft"),
        "{task}"
    );
    assert!(spec_question("docs/notes/a.md").contains("docs/notes/a.md"));
}

// SPEC-9: a session that got a question is not free, also when its turn ended and it has no session
// ID; a session with only a line of the system is free.
#[test]
fn a_session_with_a_question_is_not_free() {
    let mut app = tests::app();
    let now = app.now.instant;
    assert_eq!(free_session(&app), Some(0));
    transcript::update(
        app.agent.threads_mut(),
        transcript::Msg::Item {
            key: session_key(0),
            item: Item::Info("a line".into()),
            now,
        },
    );
    assert_eq!(free_session(&app), Some(0), "no question yet");
    transcript::update(
        app.agent.threads_mut(),
        transcript::Msg::Item {
            key: session_key(0),
            item: Item::User("a question".into()),
            now,
        },
    );
    transcript::update(
        app.agent.threads_mut(),
        transcript::Msg::Item {
            key: session_key(0),
            item: Item::Agent("an answer".into()),
            now,
        },
    );
    assert_eq!(free_session(&app), Some(1), "session 0 got a question");
}

// COMMAND-7 (S72-13): a question about a file names it in the notes that it reads, also when a
// follow-up question does not attach it again.
#[test]
fn a_question_about_a_file_names_it_in_its_reads() {
    let mut app = tests::app();
    let doc = app.cfg.root.join("docs/notes/a.md");
    for question in ["first", "second"] {
        let scope = info::scope(&app, Pass::Front);
        let ((), cmds) = step::run(&mut app, |app, cmds| {
            chat::ask_about(app, cmds, question.into(), scope, doc.clone())
        });
        let reads = cmds.iter().find_map(|c| {
            if let Cmd::AgentGroup(core_agent::Cmd::Link(link::Cmd::Agent(agent::Cmd::Prompt {
                reads,
                ..
            }))) = c
            {
                Some(reads.clone())
            } else {
                None
            }
        });
        assert_eq!(
            reads.as_deref(),
            Some(slice::from_ref(&doc)),
            "{question}: {cmds:?}"
        );
        let key = info::key(&app);
        step::run(&mut app, |app, cmds| {
            events::on_agent(
                app,
                cmds,
                agent::Event::TurnEnd {
                    key,
                    stop: "end_turn".into(),
                },
            )
        });
    }
}
