//! The constructors of the commands of the docs group and of the agent group (COMP-5).
use crate::core::app::Cmd;
use crate::core::shared::agent::ChatAsk as ChatCmd;
use crate::core::shared::agent::ForkCmd;
use crate::core::shared::editor_io;
use crate::core::shared::find_io;
use crate::core::shared::session::TermCmd;
use crate::core::{agent, docs};

// COMP-5: the root wraps the command of a child of the docs group, or the command of the group,
// into its command for the group.
#[test]
fn the_command_of_the_docs_group_is_a_command_of_the_root() {
    assert!(matches!(
        Cmd::docs(editor_io::Cmd::Spare { bytes: 4 }),
        Cmd::Docs(docs::Cmd::Editor(editor_io::Cmd::Spare { bytes: 4 }))
    ));
    let titles = docs::Cmd::Find(find_io::Cmd::Titles { paths: Vec::new() });
    assert!(matches!(
        Cmd::docs(titles),
        Cmd::Docs(docs::Cmd::Find(find_io::Cmd::Titles { .. }))
    ));
}

// COMP-5: the root wraps the command of a child of the agent group, or the command of the group,
// into its command for the group.
#[test]
fn the_command_of_the_agent_group_is_a_command_of_the_root() {
    let text = "a.md".to_string();
    assert!(matches!(
        Cmd::agent(ChatCmd::DroppedFiles { text }),
        Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::DroppedFiles { .. }))
    ));
    let dirty = ForkCmd::Dirty {
        dirs: Vec::new(),
        ticket: 5,
    };
    assert!(matches!(
        Cmd::agent(agent::Cmd::Forks(dirty)),
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Dirty { ticket: 5, .. }))
    ));
    assert!(matches!(
        Cmd::agent(TermCmd::StopAll),
        Cmd::Agent(agent::Cmd::Term(TermCmd::StopAll))
    ));
}
