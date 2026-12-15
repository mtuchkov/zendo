//! The constructors of the commands of the docs group and of the agent group (COMP-5).
use crate::agent::Cmd as AgentCmd;
use crate::core::app::Cmd;
use crate::core::terms_io::TermCmd;
use crate::core::{agent, chat_input, docs, editor, find, link, side_chats};

// COMP-5: the root wraps the command of a child of the docs group, or the command of the group,
// into its command for the group.
#[test]
fn the_command_of_the_docs_group_is_a_command_of_the_root() {
    assert!(matches!(
        Cmd::docs(editor::Cmd::Spare { bytes: 4 }),
        Cmd::Docs(docs::Cmd::Editor(editor::Cmd::Spare { bytes: 4 }))
    ));
    let titles = docs::Cmd::Find(find::Cmd::Titles { paths: Vec::new() });
    assert!(matches!(
        Cmd::docs(titles),
        Cmd::Docs(docs::Cmd::Find(find::Cmd::Titles { .. }))
    ));
}

// COMP-5: the root wraps the command of a child of the agent group, or the command of the group,
// into its command for the group.
#[test]
fn the_command_of_the_agent_group_is_a_command_of_the_root() {
    let text = "a.md".to_string();
    assert!(matches!(
        Cmd::agent(chat_input::Cmd::DroppedFiles { text }),
        Cmd::AgentGroup(agent::Cmd::ChatInput(chat_input::Cmd::DroppedFiles { .. }))
    ));
    let dirty = side_chats::Cmd::Dirty {
        dirs: Vec::new(),
        ticket: 5,
    };
    assert!(matches!(
        Cmd::agent(agent::Cmd::Forks(dirty)),
        Cmd::AgentGroup(agent::Cmd::Forks(side_chats::Cmd::Dirty { ticket: 5, .. }))
    ));
    assert!(matches!(
        Cmd::agent(TermCmd::StopAll),
        Cmd::AgentGroup(agent::Cmd::Term(TermCmd::StopAll))
    ));
    let forget = AgentCmd::Forget { key: "k".into() };
    assert!(matches!(
        Cmd::agent(link::Cmd::Agent(forget)),
        Cmd::AgentGroup(agent::Cmd::Link(link::Cmd::Agent(AgentCmd::Forget { .. })))
    ));
}
