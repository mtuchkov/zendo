//! What the link, the hold and the jobs tell, routed in the group (COMP-3, COMP-7): an
//! out-message for a sibling goes back into the group as its message, the rest goes up to the
//! root. `Agent::image_said` stays in `mod.rs`: here its use of `images::IMAGE_PROMPT` would add
//! the pair `said::fn → images::fn` to `graph_core_cross_edges`, with no new dependency.
use super::{Agent, Cmd, Msg, Out, asks, hold, images, jobs, link};
use crate::core::shared::agent::api::Light;
use crate::core::shared::{At, agent};

/// The throwaway session of a job that the jobs gave back goes at the agent; the root routes
/// its answer.
pub(super) fn job_said(group: &mut Agent, o: jobs::Out, at: At, out: &mut Vec<Out>) {
    if let jobs::Out::Prompt { key, text } = o {
        let prompt = agent::Cmd::Prompt {
            key,
            known: None,
            text,
            attach: vec![],
            reads: vec![],
        };
        return group.route(Msg::Link(link::Msg::Send(prompt)), at, out);
    }
    if let jobs::Out::Ended { key } = &o {
        group.route(
            Msg::Link(link::Msg::Send(agent::Cmd::Forget { key: key.clone() })),
            at,
            out,
        );
    }
    out.push(Out::Jobs(o));
}

/// What the link tells: a command goes up as a command of the group, the search for the light
/// models with the commands of the root (COMP-6); the answer for the name of a pasted image goes
/// to the image names (CLAUDE-37); a question that no light model took goes to a throwaway
/// session (NAMES-16).
pub(super) fn link_said(group: &mut Agent, o: link::Out, at: At, out: &mut Vec<Out>) {
    match o {
        link::Out::Flash(text) => out.push(Out::Flash(text)),
        link::Out::Cmd(cmd) => out.push(Out::LinkAsk(Cmd::Link(cmd))),
        link::Out::Find(find) => out.push(Out::Ask(Cmd::Link(link::Cmd::Light(Light::Find(find))))),
        link::Out::Hints(api) => out.push(Out::Hints(api)),
        link::Out::Light { api, checking } => out.push(Out::Light { api, checking }),
        link::Out::Unasked { question, prompt } => asks::unasked(group, question, prompt, at, out),
        link::Out::Named { n, id, answer } => out.push(Out::Named { n, id, answer }),
        link::Out::Titled {
            opened,
            old,
            answer,
        } => out.push(Out::Titled {
            opened,
            old,
            answer,
        }),
        link::Out::ImageAnswer { path, answer } => {
            group.route(Msg::Images(images::Msg::Answer { path, answer }), at, out)
        }
        // The jobs start a recap only while the agent is up (WORK-9).
        link::Out::Up(up) => group.route(Msg::Jobs(jobs::Msg::AgentUp(up)), at, out),
    }
}

pub(super) fn hold_said(group: &mut Agent, outs: Vec<hold::Out>, at: At, out: &mut Vec<Out>) {
    use crate::core::agent::hold::Out as H;
    use crate::core::agent::transcript::Msg as T;
    let mut late = false;
    for o in outs {
        match o {
            H::Cancel(n) => group.route(
                Msg::Link(link::Msg::Send(agent::Cmd::Cancel {
                    key: group.key_of_slot(n),
                })),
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
