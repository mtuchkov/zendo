//! What the connection and the hold tell, routed in the group (COMP-3, COMP-7): an
//! out-message for a sibling goes back into the group as its message, the rest goes up to the
//! root. `Agent::image_said` stays in `mod.rs`: here its use of `images::IMAGE_PROMPT` would add
//! the pair `said::fn → images::fn` to `graph_core_cross_edges`, with no new dependency.
use super::{Agent, Cmd, Msg, Out, ProcessesOut, asks, background_work, connection, hold, images};
use crate::core::shared::{At, agent};

/// What the connection tells: a command goes up as a command of the group, the search for the
/// light models and the lines of the log with the commands of the root (COMP-6); the answer for
/// the name of a pasted image goes to the image names (CLAUDE-37); a question that no light model
/// took goes to a throwaway session (NAMES-16); the failure of the log goes to the status bar after
/// the words that show (COMMAND-8).
pub(super) fn connection_said(group: &mut Agent, o: connection::Out, at: At, out: &mut Vec<Out>) {
    use connection::Out as C;
    match o {
        C::Flash(text) => out.push(Out::Flash(text)),
        C::Launch(launch) => out.push(Out::LinkAsk(Cmd::Launch(launch))),
        C::Send(cmd) => out.push(Out::LinkAsk(Cmd::Send(cmd))),
        C::Ask(light) => out.push(Out::LinkAsk(Cmd::Light(light))),
        C::Find(light) => out.push(Out::Ask(Cmd::Light(light))),
        C::Log(lines) => out.push(Out::Ask(Cmd::Log(lines))),
        C::Hints(api) => out.push(Out::Hints(api)),
        C::Light { api, checking } => out.push(Out::Light { api, checking }),
        C::Unasked { question, prompt } => asks::unasked(group, question, prompt, at, out),
        C::Named { n, id, answer } => out.push(Out::Named { n, id, answer }),
        C::Titled {
            opened,
            old,
            answer,
        } => out.push(Out::Titled {
            opened,
            old,
            answer,
        }),
        C::ImageAnswer { path, answer } => {
            group.route(Msg::Images(images::Msg::Answer { path, answer }), at, out)
        }
        // The jobs start a recap only while the agent is up (WORK-9).
        C::Up(up) => group.route(Msg::Work(background_work::Msg::agent_up(up)), at, out),
        C::Tell(text) => out.push(Out::Processes(ProcessesOut::Tell(text))),
    }
}

pub(super) fn hold_said(group: &mut Agent, outs: Vec<hold::Out>, at: At, out: &mut Vec<Out>) {
    use crate::core::agent::hold::Out as H;
    use crate::core::agent::transcript::Msg as T;
    let mut late = false;
    for o in outs {
        match o {
            H::Cancel(n) => group.route(
                Msg::send(agent::Cmd::Cancel {
                    key: group.key_of_slot(n),
                }),
                at,
                out,
            ),
            H::Late(n) => {
                group.route(
                    Msg::Transcript(T::Late {
                        key: group.key_of_slot(n),
                    }),
                    at,
                    out,
                );
                late = true;
            }
            // The queued questions go to the chat input first (HANDOFF-11).
            H::Start { n, stopped } => {
                group.route(Msg::Transcript(T::TakeQueue(group.key_of_slot(n))), at, out);
                out.push(Out::StartCli { n, stopped });
            }
        }
    }
    // After the start of Claude Code: this message stays (HANDOFF-6).
    if late {
        out.push(Out::Flash(
            "the turn did not stop within 5 s: {cli} started anyway".into(),
        ));
    }
}
