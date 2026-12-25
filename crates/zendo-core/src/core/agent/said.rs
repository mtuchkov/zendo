//! What the connection and the hold tell, routed in the group (COMP-3, COMP-7): an
//! out-message for a sibling goes back into the group as its message, the rest goes up to the
//! root. `Agent::image_said` stays in `mod.rs`: here its use of `images::IMAGE_PROMPT` would add
//! the pair `said::fn → images::fn` to `graph_core_cross_edges`, with no new dependency.
use super::{Agent, Cmd, Msg, Out, ProcessesOut, asks, background_work, connection, conversation};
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
            let answer = conversation::Msg::image_answer(path, answer);
            group.route(Msg::Conversation(answer), at, out)
        }
        // The jobs start a recap only while the agent is up (WORK-9).
        C::Up(up) => group.route(Msg::Work(background_work::Msg::agent_up(up)), at, out),
        C::Tell(text) => out.push(Out::Processes(ProcessesOut::Tell(text))),
    }
}

/// What the conversation tells: a command for the agent goes to the link, an answer of the user
/// to the board or to the agent, the session view that waits gets the thread of its slot from the
/// terminals, a question for the name of an image goes to the connection, and the rest goes on to
/// the root (COMP-3, COMP-7).
pub(super) fn conversation_said(g: &mut Agent, o: conversation::Out, at: At, out: &mut Vec<Out>) {
    use conversation::Out as C;
    match o {
        C::Send(cmd) => g.route(Msg::send(cmd), at, out),
        C::Reply { request, picks } => g.replied(request, picks, at, out),
        C::Held(key) => {
            out.push(Out::Reload);
            // The slot of a fork is the one that its terminal has (FORK-20).
            let n = g.slot_of_key(&key);
            g.route(Msg::hold_turn_ended(n), at, out);
        }
        C::HoldCancel(n) => {
            let key = g.key_of_slot(n);
            g.route(Msg::send(agent::Cmd::Cancel { key }), at, out);
        }
        C::HoldLate(n) => {
            let late = conversation::Msg::thread_late(g.key_of_slot(n));
            g.route(Msg::Conversation(late), at, out);
        }
        // The queued questions go to the chat input first (HANDOFF-11).
        C::HoldStart { n, stopped } => {
            g.route(Msg::thread_take_queue(g.key_of_slot(n)), at, out);
            out.push(Out::StartCli { n, stopped });
        }
        // With the naming off, nothing names an image (PROFILE-14).
        C::ImageAskApi { .. } if g.connection.naming_off() => {}
        C::ImageAskApi { path, prompt } => {
            let question = agent::api::Asked::Image(path.clone());
            let ask = connection::Msg::ask_light(question, prompt, Some(path));
            g.route(Msg::Connection(ask), at, out);
        }
        C::ImageAsk { key, path, prompt } => {
            let attach = vec![agent::Attachment::Image(path)];
            let ask = connection::Msg::throwaway(key, prompt, attach);
            g.route(Msg::Connection(ask), at, out);
        }
        // The news of a thread whose late turn the chat ended is for the group alone.
        C::Late => {}
        o => out.extend(up_said(o)),
    }
}

/// What the conversation tells that goes on to the root.
fn up_said(o: conversation::Out) -> Option<Out> {
    use conversation::Out as C;
    Some(match o {
        C::ChatAsk(cmd) => Out::Ask(Cmd::ChatInput(cmd)),
        C::Flash(text) => Out::Flash(text),
        C::KeepSession(key) => Out::KeepSession(key),
        C::Reload => Out::Reload,
        C::Dispatch { key, out } => Out::Dispatch { key, out },
        C::Numbered { key, n } => Out::Numbered { key, n },
        C::Answered { key, n } => Out::Answered { key, n },
        C::Withdrawn { key, ns } => Out::Withdrawn { key, ns },
        C::Queued { key, parts } => Out::Queued { key, parts },
        C::Unsent { key, parts } => Out::Unsent { key, parts },
        C::OpenSession(key) => Out::OpenSession(key),
        C::CliAnswered(key) => Out::CliAnswered(key),
        C::OpenStepFile {
            place,
            line,
            output,
        } => Out::OpenStepFile {
            place,
            line,
            output,
        },
        C::TurnEnded {
            key,
            stop,
            follows,
            next,
        } => Out::TurnEnded {
            key,
            stop,
            follows,
            next,
        },
        C::OpenPanel => Out::OpenPanel,
        C::KeyUnused => Out::KeyUnused,
        C::Chat(said) => Out::Chat(said),
        C::ChipFlash(text) => Out::ChipFlash(text),
        C::ChipCancel { session, ticket } => Out::ChipCancel { session, ticket },
        C::FilesListed { session, files } => Out::FilesListed { session, files },
        C::Dropped { text, files } => Out::Dropped { text, files },
        C::DraftsDue => Out::DraftsDue,
        C::Drafts(drafts) => Out::Drafts(drafts),
        C::Send(_)
        | C::Reply { .. }
        | C::Held(_)
        | C::HoldCancel(_)
        | C::HoldLate(_)
        | C::HoldStart { .. }
        | C::ImageAskApi { .. }
        | C::ImageAsk { .. }
        | C::Late => return None,
    })
}
