//! What the link and the log tell, as the outs of the connection (COMP-3): plain data, so that the
//! agent group names no type of a child of the connection.
use super::Out;
use super::agent_log::{Cmd as LogCmd, Out as LogOut};
use super::link::{Cmd as LinkCmd, Out as LinkOut};
use crate::core::shared::agent::api::Light;

/// What the link tells: a command goes up in its order, the search for the light models with the
/// commands of the root (COMP-6), the rest as plain data.
pub(super) fn link_said(o: LinkOut) -> Out {
    match o {
        LinkOut::Flash(text) => Out::Flash(text),
        LinkOut::Cmd(LinkCmd::StartAgent(launch)) => Out::Launch(launch),
        LinkOut::Cmd(LinkCmd::Agent(cmd)) => Out::Send(cmd),
        LinkOut::Cmd(LinkCmd::Light(light)) => Out::Ask(light),
        LinkOut::Find(find) => Out::Find(Light::Find(find)),
        LinkOut::Hints(api) => Out::Hints(api),
        LinkOut::Light { api, checking } => Out::Light { api, checking },
        LinkOut::Named { n, id, answer } => Out::Named { n, id, answer },
        LinkOut::Titled {
            opened,
            old,
            answer,
        } => Out::Titled {
            opened,
            old,
            answer,
        },
        LinkOut::ImageAnswer { path, answer } => Out::ImageAnswer { path, answer },
        LinkOut::Up(up) => Out::Up(up),
        LinkOut::Forks(forks) => Out::Forks(forks),
        LinkOut::Steering(kind) => Out::Steering(kind),
        LinkOut::Unasked { question, prompt } => Out::Unasked { question, prompt },
    }
}

/// What the log of the agent tells: the lines to add, and the words of its failure (COMMAND-8).
pub(super) fn log_said(o: LogOut) -> Out {
    match o {
        LogOut::Do(LogCmd::Append(lines)) => Out::Log(lines),
        LogOut::Tell(text) => Out::Tell(text),
    }
}
