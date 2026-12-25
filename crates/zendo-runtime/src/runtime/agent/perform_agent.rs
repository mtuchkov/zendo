//! The commands of the agent pillar that `perform` takes: each goes to the one function of its
//! effect, whose type holds only the answers of that effect (ADR 0043), here for the stop of a
//! process group and the lines of the start (BG-3, BG-9, TRUST-10, COMMAND-8).
use crate::core::agent;
use crate::core::shared::agent::ChatAsk;
use crate::procs;
use crate::runtime::agent::perform_forks;
use crate::runtime::docs::perform_docs::{chip_opened, files_dropped, files_listed, read_recap};
use crate::runtime::machine::perform_settings::light;
use crate::runtime::platform::perform::{Context, log_failure, log_line};
use std::path::Path;
use std::process;

/// A command of a child of the agent group, for the one function of its owner, whose type holds
/// only the answers of that child (COMP-6, ADR 0043): a question about the forks, a command of the
/// chat inputs, of the link or of the jobs, the stop of a background group, or the lines of the
/// log of the start. Each answer is wrapped once, with `From`, into the message of the group.
pub(in crate::runtime) fn perform(ask: agent::Cmd, context: &Context) -> Vec<agent::Msg> {
    match ask {
        // The journal worker of the services takes each command of the board (ADR 0021).
        agent::Cmd::Board(_) => Vec::new(),
        // The services take each command of the terminals.
        agent::Cmd::Term(_) => Vec::new(),
        agent::Cmd::Forks(ask) => {
            vec![perform_forks::perform(ask, &context.root).into()]
        }
        agent::Cmd::ChatInput(ask) => vec![chat_read(ask, context)],
        agent::Cmd::ReadRecap { candidates, auto } => {
            vec![read_recap(&candidates, auto, context).into()]
        }
        agent::Cmd::Stop { pgid, force, label } => stop(&context.root, pgid, force, &label)
            .into_iter()
            .map(agent::Msg::from)
            .collect(),
        agent::Cmd::Light(ask) => vec![agent::Msg::from(light(&ask))],
        agent::Cmd::Log(lines) => logged(&context.root, &lines)
            .into_iter()
            .map(agent::Msg::from)
            .collect(),
        // The services take the start of the agent and the commands for it.
        agent::Cmd::Launch(_) | agent::Cmd::Send(_) => Vec::new(),
    }
}

/// A read of the chat inputs: each kind answers with its own type, wrapped once (ADR 0043).
fn chat_read(ask: ChatAsk, context: &Context) -> agent::Msg {
    match ask {
        ChatAsk::ListFiles { session } => files_listed(session, context).into(),
        ChatAsk::OpenChip {
            session,
            ticket,
            label,
            path,
            image,
        } => chip_opened((session, ticket, label), (&path, image), context).into(),
        ChatAsk::DroppedFiles { text } => files_dropped(text).into(),
    }
}

/// A command of the background processes. A stop sends the signal to the group `pgid` and writes
/// it into `.zendo/agent.log`; a group that `procs::may_stop` refuses gets no signal, and the
/// background processes hear it (BG-3, BG-9): the answer is the answer of a process only (ADR
/// 0043).
pub(in crate::runtime) fn stop(
    root: &Path,
    pgid: u32,
    force: bool,
    label: &str,
) -> Vec<agent::Stop> {
    let sent = procs::stop(pgid, force);
    let (sig, what) = (
        if force { "KILL" } else { "TERM" },
        if sent { "sent" } else { "refused" },
    );
    let logged = log_line(
        root,
        &format!(
            "zendo: {what} SIG{sig} to the group {pgid} ({label}), zendo {}",
            process::id()
        ),
    );
    let refused = (!sent).then(|| agent::Stop::refused(pgid, label.to_string()));
    let failed = logged
        .err()
        .map(|error| agent::Stop::log_failed(log_failure(root, &error)));
    refused.into_iter().chain(failed).collect()
}

/// The lines of the log of the start in the log of `root`: only a failure answers, in the message
/// of the lines of the log only (COMMAND-8, ADR 0043).
pub(in crate::runtime) fn logged(root: &Path, lines: &[String]) -> Option<agent::LogLines> {
    let failed = lines.iter().try_for_each(|line| log_line(root, line)).err();
    failed.map(|error| agent::LogLines::failed(log_failure(root, &error)))
}
