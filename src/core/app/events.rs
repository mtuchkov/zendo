//! The messages and the out-messages of the agent group in the root, and what the group heard from
//! the agent that the root does.
use super::{App, CONTINUE, Cmd, Commands, Event, Item, Outgoing, SESSIONS, SafeCmd, ViewOut, agent};
use crate::core::agent::{Heard, Out as AgentOut};
use crate::core::transcript::Msg as TMsg;
use crate::core::{agent as core_agent, board_link, docs, editor, hold as core_hold, jobs, link, side_chats};
use crate::core::app::{ComposerMsg, Task, attention, chat, chat_keys, cli, cmd, files, files_apply, forks, hold as app_hold, info, questions, side_chat, side_info, steps, work};

/// A message of the agent group: the root does what the group cannot do alone (COMP-3).
pub fn agent_msg(app: &mut App, cmds: &mut Commands, msg: core_agent::Msg) {
    agent_step(app, cmds, msg);
}

/// A command for the agent: the link of the group sends it while the agent runs (ADR 0008).
pub(crate) fn to_agent(app: &mut App, cmds: &mut Commands, cmd: agent::Cmd) {
    agent_msg(app, cmds, core_agent::Msg::Link(link::Msg::Send(cmd)));
}

/// A question in the throwaway session `key`, with nothing beside its text: the link sets its name
/// model first, while the agent runs (NAMES-12, NAMES-16).
pub(crate) fn ask_throwaway(app: &mut App, cmds: &mut Commands, key: String, text: String) {
    agent_msg(app, cmds, core_agent::Msg::Link(link::Msg::Throwaway { key, text, attach: Vec::new() }));
}

/// Ask the light model `question` with `prompt`: the link asks it while a light model answers,
/// else it gives the prompt back, for a throwaway session (NAMES-15, NAMES-16).
pub(crate) fn ask_light(app: &mut App, cmds: &mut Commands, question: link::Question, prompt: String) -> Option<String> {
    let ask = link::Msg::AskApi { question, prompt, image: None };
    let outs = agent_update(app, cmds, core_agent::Msg::Link(ask));
    let (unasked, rest): (Vec<_>, Vec<_>) = outs.into_iter().partition(|o| matches!(o, AgentOut::Unasked { .. }));
    agent_said(app, cmds, rest);
    unasked.into_iter().find_map(|o| if let AgentOut::Unasked { prompt, .. } = o { Some(prompt) } else { None })
}

/// A message of the agent group, and whether a question for a name or a title went: the ticks of
/// the names and the titles ask one at a time.
pub(crate) fn agent_step(app: &mut App, cmds: &mut Commands, msg: core_agent::Msg) -> bool {
    let outs = agent_update(app, cmds, msg);
    agent_said(app, cmds, outs)
}

/// A message of the agent group: the commands of the link and of the terminals go into their
/// parts of the step, after the asks of the library, and the commands of the other children of
/// the group into the step, with the cancel of an old open of a chip in its order before the new
/// open; the other outs come back to the caller.
pub(crate) fn agent_update(app: &mut App, cmds: &mut Commands, msg: core_agent::Msg) -> Vec<AgentOut> {
    let outs = app.agent.update(msg, app.now);
    let mut rest = Vec::new();
    for out in outs {
        match out {
            AgentOut::LinkAsk(cmd) => cmds.link.push(Cmd::Agent(cmd)),
            AgentOut::TermsAsk(cmd) => cmds.terms.push(Cmd::Agent(cmd)),
            AgentOut::Ask(cmd) => cmds.push(Cmd::Agent(cmd)),
            AgentOut::ChipCancel { session, ticket } => cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::Chip(session), ticket))),
            other => rest.push(other),
        }
    }
    rest
}

/// The root does the out-messages of the agent group; true when a question went (`agent_step`).
pub(crate) fn agent_said(app: &mut App, cmds: &mut Commands, outs: Vec<AgentOut>) -> bool {
    let mut asked = false;
    for out in outs {
        match out {
            AgentOut::Flash(text) => info::flash(app, info::names(app).fill(&text)),
            AgentOut::Reload => files::reload(app, cmds),
            AgentOut::DraftsDue => chat::save_drafts(app, cmds),
            AgentOut::Drafts(drafts) => {
                app.state.drafts = drafts;
                cmd::save_state(app, cmds);
            }
            AgentOut::StartCli { n, stopped } => cli::start_cli(app, cmds, n, stopped.then_some(CONTINUE)),
            AgentOut::KeepSession(key) => keep_session(app, cmds, &key),
            AgentOut::Dispatch { key, out } => chat::dispatch(app, cmds, key, out),
            // The input of the thread, also while another one is active (CLAUDE-47, ASIDE-12).
            AgentOut::Queued { key, parts } | AgentOut::Unsent { key, parts } => side_chat::input_of_key(app, cmds, &key, ComposerMsg::PutBack(parts.join("\n"))),
            AgentOut::OpenSession(key) => open_session(app, cmds, key),
            AgentOut::CliAnswered(key) => agent_msg(app, cmds, core_agent::Msg::Board(board_link::Msg::TurnEnded(side_info::id_of_key(&key).unwrap_or(SESSIONS)))),
            AgentOut::OpenStepFile { place, line } => steps::open_step_file(app, cmds, place, line, None),
            AgentOut::TurnEnded { key, stop, follows, next } => turn_ended(app, cmds, key, stop, follows, next),
            AgentOut::Board(out) => super::board::board_said(app, cmds, out),
            AgentOut::Names(out) => asked |= work::names_said(app, cmds, out),
            AgentOut::Titles(out) => asked |= work::titles_said(app, cmds, out),
            // The open of the chat panel opens it; the other out of the view is a key that the
            // transcript did not use: the caller of the key reads it (`key_transcript`).
            AgentOut::View(ViewOut::Open) => chat::open_panel(app, cmds),
            AgentOut::View(_) => {}
            AgentOut::OpenTerminal(i) => super::terminal::open_terminal(app, cmds, i),
            // After the open: the command goes into the terminal that runs now.
            AgentOut::ThenPut { i, command, run } => super::terminal::then_put(app, cmds, i, command, run),
            AgentOut::ShowSession(n) => chat::switch_session(app, cmds, n),
            AgentOut::ThenFull(n) => super::terminal::then_full(app, cmds, n),
            AgentOut::CliMessage(n, message) => cli::cli_message(app, cmds, n, message),
            AgentOut::CliEnded(n) => cli::cli_ended(app, cmds, n),
            AgentOut::CliFinished(n) => attention::turn_ended(app, cmds, n),
            AgentOut::CliFailed { n, error } => cli::term_failed(app, n, &error),
            // The quit, the open of the terminal of a fork and the mouse read them where they ask.
            AgentOut::QuitReady(_) | AgentOut::QuitStops(_) | AgentOut::ForkSlot(_) => {}
            AgentOut::MouseTaken { .. } | AgentOut::Wheel { .. } => {}
            AgentOut::Jobs(out) => asked |= jobs_said(app, cmds, out),
            AgentOut::SideNumber { n, ticket } => super::forks::number_answered(app, cmds, n, ticket),
            AgentOut::SideDirty { dirty, ticket } => super::forks::dirty_answered(app, cmds, dirty, ticket),
            AgentOut::SideOutside { key, request, title, choices } => super::forks::outside_asked(app, cmds, key, request, title, choices),
            AgentOut::SideFailed { ticket } => super::forks::question_failed(app, cmds, ticket),
            // The callers of the side chats read these (`side_chat::sides_msg`).
            AgentOut::SideOpened { .. } | AgentOut::SideTells(_) | AgentOut::SidePending(_) | AgentOut::SideBoundary(_) | AgentOut::SideRefork(_) | AgentOut::SideAgain => {}
            // The callers of the chat input read its outs (`chat::input`, `chat_input_msg`).
            AgentOut::Chat(_) => {}
            AgentOut::ChipFlash(text) | AgentOut::TermFlash(text) => info::flash(app, text),
            AgentOut::FilesListed { session, files } => super::at_keys::files_listed(app, cmds, session, files),
            AgentOut::Dropped { text, files } => chat::dropped(app, cmds, &text, files),
            AgentOut::LinkAsk(cmd) => cmds.link.push(Cmd::Agent(cmd)),
            AgentOut::TermsAsk(cmd) => cmds.terms.push(Cmd::Agent(cmd)),
            AgentOut::Ask(cmd) => cmds.push(Cmd::Agent(cmd)),
            AgentOut::ChipCancel { session, ticket } => cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::Chip(session), ticket))),
            // The light model of the key hints goes to the change of a key (REKEY-6); the answers
            // of the light model for a name and a title go where the answers of a throwaway session
            // go (NAMES-10, FLOAT-19).
            AgentOut::Hints(api) => super::new::hints_found(app, cmds, api),
            // Cannot be reached: only `ask_light` asks the light model from the root, and it takes
            // the question that the link did not ask; the group keeps that of an image.
            AgentOut::Unasked { .. } => {}
            // The backups keep the light model that explains lost changes (WRITE-20).
            AgentOut::Light { api, checking } => super::conflict::light(app, cmds, api, checking),
            AgentOut::Named { n, id, answer } => work::named(app, cmds, n, id, &answer),
            AgentOut::Titled { opened, old, answer } => work::title_answered(app, cmds, opened, old, &answer),
            AgentOut::Heard(h) => heard(app, cmds, h),
        }
    }
    asked
}

/// What the jobs tell the root. True when a review started or a file took its question.
pub(in crate::core::app) fn jobs_said(app: &mut App, cmds: &mut Commands, out: jobs::Out) -> bool {
    use crate::core::jobs::Out;
    match out {
        // The group told the agent to forget the throwaway session already.
        Out::Ended { .. } => {}
        Out::MetaAnswered(job) => work::meta_done(app, cmds, *job),
        Out::TitleAnswered(job) => work::title_job_answered(app, cmds, *job),
        Out::NameAnswered(job) => work::name_job_answered(app, cmds, *job),
        Out::RecapAsked => work::recap_asked(app, cmds),
        Out::RecapAuto => work::recap_auto(app, cmds),
        Out::RecapStart { input, auto } => work::start_recap(app, cmds, input, auto),
        Out::RecapKeep { rel, text, of_hash, of_text, auto } => work::keep_recap(app, cmds, rel, text, of_hash, of_text, auto),
        Out::RecapFlash(text) => info::flash(app, info::names(app).fill(&text)),
        // A review or a file waits for the agent.
        Out::Waits => chat::ensure_agent(app, cmds),
        Out::ReviewNow => work::review_now(app, cmds),
        Out::ReviewHint => work::review_hint(app),
        Out::ReviewStart(rel) => return work::start_review(app, cmds, rel),
        Out::MetaAsk(rel) => {
            work::ask_meta(app, cmds, rel);
            return true;
        }
        Out::MetaWrite { rel, text, what } => work::meta_write(app, cmds, rel, text, what),
        Out::Flash(text) => info::flash(app, text),
        // The runtime reads the file and git; the recap starts when the input comes.
        Out::Do(cmd) => cmds.push(Cmd::agent(cmd)),
    }
    false
}

/// Ask the agent to open the session of the thread `key`, with the session that the repository
/// keeps for it.
fn open_session(app: &mut App, cmds: &mut Commands, key: String) {
    let known = app.state.session(&app.cfg.threads_key(), &key);
    to_agent(app, cmds, agent::Cmd::Open { key, known });
}

/// The turn of the thread `key` ended: the attention, the board and the files hear of it, and the
/// next message of the queue goes.
fn turn_ended(app: &mut App, cmds: &mut Commands, key: String, stop: String, follows: bool, next: Option<Outgoing>) {
    attention::chat_turn_ended(app, cmds, &key, &stop, follows);
    if let Some(n) = side_info::id_of_key(&key) {
        agent_msg(app, cmds, core_agent::Msg::Board(board_link::Msg::TurnEnded(n)));
    }
    files::reload(app, cmds);
    if let Some(out) = next {
        chat::dispatch(app, cmds, key, out);
    }
}

/// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
fn keep_session(app: &mut App, cmds: &mut Commands, key: &str) {
    // A side chat is not kept (ASIDE-13).
    if side_chats::is_side(key) {
        return;
    }
    let Some(id) = app.agent.threads().get(key).and_then(|t| t.session.clone()) else { return };
    if app.state.session(&app.cfg.threads_key(), key).as_ref() != Some(&id) {
        app.state.set_session(&app.cfg.threads_key(), key, id);
        cmd::save_state(app, cmds);
    }
}

/// What the group heard from the agent: the root does it with the data of the root, the docs, the
/// profile, the state, the attention and the side chats (COMP-3).
fn heard(app: &mut App, cmds: &mut Commands, heard: Heard) {
    match heard {
        Heard::Session { key } => side_chat::side_forked(app, cmds, &key),
        Heard::Question { key, ask } => questions::on_question(app, cmds, key, ask),
        Heard::TurnEnd { key, stop } => turn_end(app, cmds, key, stop),
        Heard::Refused { key, text } => side_chat::side_refused(app, cmds, &key, text),
        Heard::Error { key, text } => on_error(app, cmds, key, text),
        Heard::Exited { text } => on_exited(app, cmds, text),
        Heard::NotSent { key, why } => question_not_sent(app, cmds, key, &why),
    }
}

/// The turn of the thread `key` ended with `stop`: the forks that waited for it go, the editor
/// ends what the agent said into it, and the thread ends its turn.
fn turn_end(app: &mut App, cmds: &mut Commands, key: String, stop: String) {
    forks::forks_after_turn(app, cmds, &key);
    if app.docs.writer().say().is_some_and(|s| s.key == key) {
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::EndSay));
    }
    let end = TMsg::TurnEnd { held: app_hold::holds(app, &key), key, stop };
    agent_msg(app, cmds, core_agent::Msg::Transcript(end));
}

/// An error of the agent, in its thread or in the thread of the session. Only an error of a tab
/// itself fails its fork (ASIDE-18).
fn on_error(app: &mut App, cmds: &mut Commands, key: Option<String>, text: String) {
    let tab = key.clone().filter(|k| side_chats::is_tab(k));
    let key = key.unwrap_or_else(|| side_info::thread_key(app));
    let item = Item::Error(error_text(app, text));
    agent_msg(app, cmds, core_agent::Msg::Transcript(TMsg::Item { key, item }));
    if let Some(tab) = tab {
        side_chat::side_failed(app, cmds, &tab);
    }
}

/// The question of the thread `key` did not go to the agent: the write of a note that it reads
/// failed for the reason `why`. The thread says so with the step for the user and ends its turn,
/// as after an error of the agent, and the question goes back into the input to be sent again
/// (COMMAND-7, FAIL-6; the default C7-1 until the user decides).
fn question_not_sent(app: &mut App, cmds: &mut Commands, key: String, why: &str) {
    // The questions of the queue read the note that is not saved: they go back into the input
    // after the question, and none goes at the end of the turn (S72-10).
    let queued = app.agent.threads().get(&key).is_some_and(|t| !t.queue.is_empty());
    let after = if queued { "; the questions after it went back into the input too" } else { "" };
    let text = format!("the question did not go, as the note was not saved ({why}): save the note, then send the question again{after}");
    agent_msg(app, cmds, core_agent::Msg::Event(Event::Error { key: Some(key.clone()), text }));
    let question = app.agent.threads().get(&key).and_then(|t| t.items.iter().rev().find_map(|i| if let Item::User(q) = i { Some(q.clone()) } else { None }));
    chat_keys::queue_to_input(app, cmds, &key);
    agent_msg(app, cmds, core_agent::Msg::Event(Event::TurnEnd { key: key.clone(), stop: "not sent".into() }));
    let session = side_info::slot_of_key(app, &key);
    if let Some(question) = question {
        agent_msg(app, cmds, core_agent::Msg::input(session, ComposerMsg::PutBack(question)));
    }
}

use crate::core::agent::session_of;

/// The error of the agent, with what the user can do about a missing login.
fn error_text(app: &App, text: String) -> String {
    match info::profile(app) {
        Some(p) if text.contains("Authentication required") => format!("{} is not logged in. Run `{}` once in a terminal and log in, then ask again.", p.name, p.cli),
        _ => text,
    }
}

fn on_exited(app: &mut App, cmds: &mut Commands, text: String) {
    agent_msg(app, cmds, core_agent::Msg::Jobs(jobs::Msg::Drop));
    agent_msg(app, cmds, core_agent::Msg::Transcript(TMsg::Exited));
    agent_msg(app, cmds, core_agent::Msg::Link(link::Msg::Down(text)));
    // The forks went with the agent: a side chat must not come back as a session that edits.
    side_chat::reopen_sides(app, cmds);
    let key = side_info::thread_key(app);
    if app_hold::holds(app, &key) {
        return agent_msg(app, cmds, core_agent::Msg::Hold(core_hold::Msg::TurnEnded(session_of(&key))));
    }
    chat_keys::queue_to_input(app, cmds, &key);
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
