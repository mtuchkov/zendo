//! The out-messages of the agent group and of the jobs that the root does.
use super::{
    agent_msg, heard, keep_session, put_back, say_answered, say_numbered, say_withdrawn, to_agent,
};
use crate::core::agent as core_agent;
use crate::core::agent::Out as AgentOut;
use crate::core::app::{
    App, Cmd, Commands, Outgoing, SESSIONS, SafeCmd, Task, agent, at_keys, attention, background,
    board, chat, cli, cmd, conflict, files, forks, info, new, side_info, steps, terminal, work,
};
use crate::core::shared::agent::JobsOut;

/// The first prompt of Claude Code after a stop of the turn that the session view waited for
/// (HANDOFF-5): the agent pillar tells that the turn stopped, and the root starts Claude Code with
/// it.
const CONTINUE: &str = "The last turn was stopped. Continue it.";

/// The root does the out-messages of the agent group.
pub(in crate::core) fn agent_said(app: &mut App, cmds: &mut Commands, outs: Vec<AgentOut>) {
    for out in outs {
        match out {
            AgentOut::Flash(text) => info::flash(app, info::names(app).fill(&text)),
            // `shown::agent` keeps the record and gives it to no caller, so it never comes here (D-R1-2).
            AgentOut::Shown(_) => {}
            AgentOut::Reload => files::reload(app, cmds),
            out @ AgentOut::OpenStepFile { .. } => steps::step_file_said(app, cmds, out),
            // The threads, their sessions and the drafts of the inputs.
            out @ (AgentOut::DraftsDue
            | AgentOut::Drafts(_)
            | AgentOut::KeepSession(_)
            | AgentOut::Dispatch { .. }
            | AgentOut::Queued { .. }
            | AgentOut::Unsent { .. }
            | AgentOut::OpenSession(_)
            | AgentOut::TurnEnded { .. }
            | AgentOut::Numbered { .. }
            | AgentOut::Answered { .. }
            | AgentOut::Withdrawn { .. }) => threads_said(app, cmds, out),
            // The terminals and the sessions of the CLI.
            out @ (AgentOut::StartCli { .. }
            | AgentOut::CliAnswered(_)
            | AgentOut::OpenTerminal(_)
            | AgentOut::ThenPut { .. }
            | AgentOut::ThenFull(_)
            | AgentOut::CliMessage(..)
            | AgentOut::CliEnded(_)
            | AgentOut::CliFinished(_)
            | AgentOut::CliFailed { .. }) => terms_said(app, cmds, out),
            // The answers about the forks of the side chats.
            out @ (AgentOut::SideNumber { .. }
            | AgentOut::SideDirty { .. }
            | AgentOut::SideOutside { .. }
            | AgentOut::SideFailed { .. }) => forks_said(app, cmds, out),
            // The names, the titles, the jobs and the light model.
            out @ (AgentOut::Names(_)
            | AgentOut::Titles(_)
            | AgentOut::Jobs(_)
            | AgentOut::Hints(_)
            | AgentOut::Light { .. }
            | AgentOut::Named { .. }
            | AgentOut::Titled { .. }) => answers_said(app, cmds, out),
            out @ (AgentOut::BoardWon { .. }
            | AgentOut::BoardHeld(_)
            | AgentOut::BoardWatched { .. }
            | AgentOut::BoardAsk { .. }
            | AgentOut::BoardContext(_)
            | AgentOut::BoardCmd(_)) => board::board_said(app, cmds, out),
            // The open of the chat panel opens it; a key that the transcript did not use is read by
            // the caller of the key (`key_transcript`).
            AgentOut::OpenPanel => chat::open_panel(app, cmds),
            AgentOut::KeyUnused => {}
            AgentOut::ShowSession(n) => chat::switch_session(app, cmds, n),
            // The quit, the open of the terminal of a fork and the mouse read them where they ask.
            AgentOut::QuitReady(_) | AgentOut::QuitStops(_) | AgentOut::ForkSlot(_) => {}
            AgentOut::MouseTaken { .. } | AgentOut::Wheel { .. } | AgentOut::Told(_) => {}
            // The callers of the side chats (`side_chat::sides_msg`) and of the chat input
            // (`chat::input`, `chat_input_msg`) read these.
            AgentOut::SideOpened { .. }
            | AgentOut::SideTells(_)
            | AgentOut::SidePending(_)
            | AgentOut::SideBoundary(_)
            | AgentOut::SideRefork(_)
            | AgentOut::SideAgain
            | AgentOut::SidesGo(_)
            | AgentOut::SideRefused(_)
            | AgentOut::Chat(_) => {}
            AgentOut::ChipFlash(text) | AgentOut::TermFlash(text) => info::flash(app, text),
            AgentOut::FilesListed { session, files } => {
                at_keys::files_listed(app, cmds, session, files)
            }
            AgentOut::Dropped { text, files } => chat::dropped(app, cmds, &text, files),
            // The background processes and the log of the agent.
            AgentOut::Processes(said) => background::said(app, cmds, said),
            // The commands of the group for the runtime.
            out @ (AgentOut::LinkAsk(_)
            | AgentOut::TermsAsk(_)
            | AgentOut::Ask(_)
            | AgentOut::ChipCancel { .. }) => asks_said(cmds, out),
            AgentOut::Heard(h) => heard(app, cmds, h),
        }
    }
}

/// The commands of the agent group (`Out::is_command`): each goes into its part of the step (ADR
/// 0008).
pub(super) fn asks_said(cmds: &mut Commands, out: AgentOut) {
    match out {
        AgentOut::LinkAsk(cmd) => cmds.link.push(Cmd::Agent(cmd)),
        AgentOut::TermsAsk(cmd) => cmds.terms.push(Cmd::Agent(cmd)),
        AgentOut::Ask(cmd) => cmds.push(Cmd::Agent(cmd)),
        AgentOut::ChipCancel { session, ticket } => {
            cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::Chip(session), ticket)))
        }
        // `agent_said` and `agent_update` give only the commands of `Out::is_command`: another one
        // here is a defect of their routing, not an out to drop (COMP-3).
        other => debug_assert!(
            false,
            "`asks_said` got an out that is no command: {other:?}"
        ),
    }
}

/// The out-messages of the agent group about the threads, their sessions and the drafts of the
/// inputs.
fn threads_said(app: &mut App, cmds: &mut Commands, out: AgentOut) {
    match out {
        AgentOut::DraftsDue => chat::save_drafts(app, cmds),
        AgentOut::Drafts(drafts) => {
            app.state.drafts = drafts;
            cmd::save_state(app, cmds);
        }
        AgentOut::KeepSession(key) => keep_session(app, cmds, &key),
        AgentOut::Dispatch { key, out } => chat::dispatch(app, cmds, key, out),
        // The input of the thread, also while another one is active (CLAUDE-47, ASIDE-12).
        AgentOut::Queued { key, parts } | AgentOut::Unsent { key, parts } => {
            put_back(app, cmds, &key, parts.join("\n"))
        }
        AgentOut::OpenSession(key) => open_session(app, cmds, key),
        AgentOut::TurnEnded {
            key,
            stop,
            follows,
            next,
        } => turn_ended(app, cmds, key, stop, follows, next),
        AgentOut::Numbered { key, n } => say_numbered(app, cmds, key, n),
        AgentOut::Answered { key, n } => say_answered(app, cmds, key, n),
        AgentOut::Withdrawn { key, ns } => say_withdrawn(app, cmds, key, ns),
        // `agent_said` gives only the outs above: another one here is a defect of its routing, not
        // an out to drop (COMP-3).
        other => debug_assert!(
            false,
            "`agent_said` gave `threads_said` another out: {other:?}"
        ),
    }
}

/// The out-messages of the agent group about the terminals and the sessions of the CLI.
fn terms_said(app: &mut App, cmds: &mut Commands, out: AgentOut) {
    match out {
        AgentOut::StartCli { n, stopped } => {
            cli::start_cli(app, cmds, n, stopped.then_some(CONTINUE))
        }
        AgentOut::CliAnswered(key) => agent_msg(
            app,
            cmds,
            core_agent::Msg::turn_ended(side_info::id_of_key(&key).unwrap_or(SESSIONS)),
        ),
        AgentOut::OpenTerminal(i) => terminal::open_terminal(app, cmds, i),
        // After the open: the command goes into the terminal that runs now.
        AgentOut::ThenPut { i, command, run } => terminal::then_put(app, cmds, i, command, run),
        AgentOut::ThenFull(n) => terminal::then_full(app, cmds, n),
        AgentOut::CliMessage(n, message) => cli::cli_message(app, cmds, n, message),
        AgentOut::CliEnded(n) => cli::cli_ended(app, cmds, n),
        AgentOut::CliFinished(n) => attention::turn_ended(app, cmds, n),
        AgentOut::CliFailed { n, error } => cli::term_failed(app, n, &error),
        // `agent_said` gives only the outs above: another one here is a defect of its routing, not
        // an out to drop (COMP-3).
        other => debug_assert!(
            false,
            "`agent_said` gave `terms_said` another out: {other:?}"
        ),
    }
}

/// The out-messages of the agent group about the forks of the side chats.
fn forks_said(app: &mut App, cmds: &mut Commands, out: AgentOut) {
    match out {
        AgentOut::SideNumber { n, ticket } => forks::number_answered(app, cmds, n, ticket),
        AgentOut::SideDirty { dirty, ticket } => forks::dirty_answered(app, cmds, dirty, ticket),
        AgentOut::SideOutside {
            key,
            request,
            title,
            choices,
        } => forks::outside_asked(app, cmds, key, request, title, choices),
        AgentOut::SideFailed { ticket } => forks::question_failed(app, cmds, ticket),
        // `agent_said` gives only the outs above: another one here is a defect of its routing, not
        // an out to drop (COMP-3).
        other => debug_assert!(
            false,
            "`agent_said` gave `forks_said` another out: {other:?}"
        ),
    }
}

/// The out-messages of the agent group about the names, the titles, the jobs and the light
/// model.
fn answers_said(app: &mut App, cmds: &mut Commands, out: AgentOut) {
    match out {
        AgentOut::Names(out) => work::names_said(app, cmds, out),
        AgentOut::Titles(out) => work::titles_said(app, cmds, out),
        AgentOut::Jobs(out) => jobs_said(app, cmds, out),
        // The light model of the key hints goes to the change of a key (REKEY-6); the answers
        // of the light model for a name and a title go where the answers of a throwaway session
        // go (NAMES-10, FLOAT-19).
        AgentOut::Hints(api) => new::hints_found(app, cmds, api),
        // The backups keep the light model that explains lost changes (WRITE-20).
        AgentOut::Light { api, checking } => conflict::light(app, cmds, api, checking),
        AgentOut::Named { n, id, answer } => work::named(app, cmds, n, id, &answer),
        AgentOut::Titled {
            opened,
            old,
            answer,
        } => work::title_answered(app, cmds, opened, old, &answer),
        // `agent_said` gives only the outs above: another one here is a defect of its routing, not
        // an out to drop (COMP-3).
        other => debug_assert!(
            false,
            "`agent_said` gave `answers_said` another out: {other:?}"
        ),
    }
}

/// What the jobs tell the root.
pub(in crate::core::app) fn jobs_said(app: &mut App, cmds: &mut Commands, out: JobsOut) {
    use JobsOut as Out;
    match out {
        Out::MetaAnswered { rel } => work::meta_done(app, cmds, rel),
        Out::TitleAnswered {
            job,
            answer,
            failed,
        } => work::title_job_answered(app, cmds, job, &answer, failed),
        Out::NameAnswered { n, id, answer } => work::named(app, cmds, n, id, &answer),
        Out::RecapAsked => work::recap_asked(app, cmds),
        Out::RecapAuto => work::recap_auto(app, cmds),
        Out::RecapStart { input, auto } => work::start_recap(app, cmds, input, auto),
        Out::RecapKeep {
            rel,
            text,
            of_hash,
            of_text,
            auto,
        } => work::keep_recap(app, cmds, rel, text, of_hash, of_text, auto),
        Out::RecapFlash(text) => info::flash(app, info::names(app).fill(&text)),
        // A review or a file waits for the agent.
        Out::Waits => chat::ensure_agent(app, cmds),
        Out::ReviewNow => work::review_now(app, cmds),
        Out::ReviewHint => work::review_hint(app),
        Out::ReviewStart(rel) => work::start_review(app, cmds, rel),
        Out::MetaAsk(rel) => work::ask_meta(app, cmds, rel),
        Out::MetaWrite { rel, text, what } => work::meta_write(app, cmds, rel, text, what),
        Out::Flash(text) => info::flash(app, text),
    }
}

/// Ask the agent to open the session of the thread `key`, with the session that the repository
/// keeps for it and the start instructions as the file is now (CLAUDE-9).
fn open_session(app: &mut App, cmds: &mut Commands, key: String) {
    let known = app.state.session(&app.cfg.threads_key(), &key);
    let instructions = chat::instructions(app);
    let open = agent::Cmd::Open {
        key,
        known,
        instructions,
    };
    to_agent(app, cmds, open);
}

/// The turn of the thread `key` ended: the attention, the board and the files hear of it, and the
/// next message of the queue goes.
fn turn_ended(
    app: &mut App,
    cmds: &mut Commands,
    key: String,
    stop: String,
    follows: bool,
    next: Option<Outgoing>,
) {
    attention::chat_turn_ended(app, cmds, &key, &stop, follows);
    if let Some(n) = side_info::id_of_key(&key) {
        agent_msg(app, cmds, core_agent::Msg::turn_ended(n));
    }
    files::reload(app, cmds);
    if let Some(out) = next {
        chat::dispatch(app, cmds, key, out);
    }
}

#[cfg(test)]
#[path = "events_said_tests.rs"]
mod tests;
