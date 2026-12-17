//! The Claude Code sessions of the agent sessions (docs/zendo/sessions.md): open them, the input of
//! the session view, the end of a session, and the question on quit.
use super::{App, Chip, Cmd, Commands, Item, KeyCode, KeyEvent, PathBuf, SESSIONS, agent, chips, count, session_key};
use crate::keys::{Pane, SessionAct};
use crate::core::shared::session::{Message, QUIT_AGAIN};
use crate::core::shared::session::agent as agent_slot;
use crate::text::terminal;
use crate::core::shared::session;
use crate::keys as crate_keys;
use crate::core::{agent as core_agent, background as core_background, board_link, ending, hold, side_chats, terms_io, transcript};
use crate::core::app::{ViewMsg, attention, background as app_background, chat, composer, events, find, info, input, side_chat, side_info, work};
use crate::core::app::work::names;
use crate::core::terms_io::choice;

/// `ctrl-o`: show the Claude Code session of the active agent session; start it first if it
/// does not run. While the chat answers, the session view waits for the end of the turn
/// (SESSIONS-7, HANDOFF-1).
pub(crate) fn open_cli(app: &mut App, cmds: &mut Commands) {
    if info::cli_off(app) {
        return;
    }
    if info::handoff_cli(app).is_none() {
        return info::flash(app, format!("{} has no command line with a resume", info::agent_label(app)));
    }
    let key = info::key(app);
    // A fork goes on in a terminal of its own (FORK-20).
    let n = match side_chats::fork_id(&key) {
        Some(zid) => match fork_slot(app, cmds, zid) {
            Some(n) => n,
            None => return info::flash(app, "too many forks run in terminals: end one first"),
        },
        None => active(app),
    };
    if app.agent.cli().running(n) {
        events::agent_msg(app, cmds, core_agent::Msg::Terms(choice::Msg::View(Some(n))));
        return;
    }
    if app.agent.threads().get(&key).is_some_and(|t| t.busy.is_some()) {
        return events::agent_msg(app, cmds, core_agent::Msg::Hold(hold::Msg::Start { n, at: app.now.instant }));
    }
    start_cli(app, cmds, n, None);
}

/// Start the Claude Code session of agent session `n` and show it; `prompt`: its first prompt
/// (HANDOFF-5).
pub(crate) fn start_cli(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>) {
    if info::cli_off(app) {
        return;
    }
    let Some(cmd) = info::handoff_cli(app) else { return };
    if thread_of(app, n).is_none() {
        return info::flash(app, "no thread yet: ask something first");
    }
    // Codex starts when zendo knows whether its config trusts the hooks of zendo (CODEXCLI-6).
    if cmd.codex == Some(false) {
        return codex_hooks::waits(app, cmds, n, prompt);
    }
    open_now(app, cmds, n, prompt, cmd);
}

/// The session ID of the thread of slot `n`.
fn thread_of(app: &App, n: usize) -> Option<String> {
    let key = key_of_slot(app, n);
    app.agent.threads().get(&key).and_then(|t| t.session.clone()).or_else(|| app.state.session(&app.cfg.threads_key(), &key))
}

/// Start `cmd` in slot `n` on its thread, and show it.
pub(crate) fn open_now(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>, cmd: session::Command) {
    let Some(id) = thread_of(app, n) else { return };
    // The model counts the session as running at once; a start that fails comes back as a
    // message (`term_failed`).
    events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::Open { n, command: cmd, id, prompt: prompt.map(str::to_string), root: app.cfg.root.clone() }));
    events::agent_msg(app, cmds, core_agent::Msg::Terms(choice::Msg::View(Some(n))));
}

/// The program of slot `n` did not start: the terminals show none in its slot, and the status bar
/// says why (COMMAND-2, FAIL-1).
fn term_failed(app: &mut App, n: usize, error: &str) {
    let what = if agent_slot(n) { info::handoff_cli(app).map_or_else(|| info::names(app).cli, |cmd| cmd.program) } else { "the shell".to_string() };
    info::flash(app, format!("could not start {what}: {error}"));
}

/// A key in the session view: leave, another session, or a key for Claude Code (SESSIONS-9 to
/// SESSIONS-11).
pub(crate) fn key_cli(app: &mut App, cmds: &mut Commands, n: usize, k: KeyEvent) {
    if app.keys.get::<SessionAct>(&k) == Some(SessionAct::Leave) {
        count::did(app, cmds, Pane::Session, "leave");
        return events::agent_msg(app, cmds, core_agent::Msg::Terms(choice::Msg::Leave(n)));
    }
    use crate::keys::GlobalAct;
    let global = app.keys.get::<crate_keys::GlobalAct>(&k).filter(|a| *a != GlobalAct::TerminalRun && count::session_action(*a));
    count::did_some(app, cmds, Pane::Global, global.map(GlobalAct::name));
    if let Some(a @ (GlobalAct::NextSession | GlobalAct::PrevSession)) = global {
        return events::agent_msg(app, cmds, core_agent::Msg::Terms(choice::Msg::StepFull { forward: a == GlobalAct::NextSession }));
    }
    if global == Some(GlobalAct::Terminal) {
        return events::agent_msg(app, cmds, core_agent::Msg::Terms(choice::Msg::Next));
    }
    let session = match global {
        Some(GlobalAct::Session0) => Some(0),
        Some(GlobalAct::Session1) => Some(1),
        Some(GlobalAct::Session2) => Some(2),
        Some(GlobalAct::Session3) => Some(3),
        Some(GlobalAct::Session4) => Some(4),
        _ => None,
    };
    if let Some(m) = session {
        events::agent_msg(app, cmds, core_agent::Msg::Terms(choice::Msg::Full(m)));
        return chat::switch_session(app, cmds, m);
    }
    let app_cursor = app.agent.cli().with_screen(n, |s| s.application_cursor()).unwrap_or(false);
    events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::Write { n, bytes: terminal::key_bytes(&k, app_cursor) }));
}

/// Paste in the session view.
pub(crate) fn paste_cli(app: &mut App, cmds: &mut Commands, n: usize, s: &str) {
    events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::Paste { n, text: s.to_string(), soft: false, submit: false }));
}

/// `enter` in the chat of an agent session whose Claude Code session runs: the question goes to
/// Claude Code as typed, and Claude Code queues it while it works (SESSIONS-4). Each chip goes
/// at its place: a text as `⟦` its text `⟧`, a file as `@path`, the file of a red chip as its
/// label (CLAUDE-57, CLAUDE-59, CLAUDE-60).
pub(crate) fn send_to_cli(app: &mut App, cmds: &mut Commands) {
    let n = active(app);
    let message = super::chat::take_message(app, cmds, side_info::input_slot(app));
    let Some((q, chips)) = message else { return };
    let (root, absent) = (app.cfg.root.clone(), app.docs.library_view().absent.clone());
    let cli_chip = |c: &Chip| match (&c.context, &c.attach) {
        (Some(ctx), _) => format!("{}{ctx}{}", chips::OPEN, chips::CLOSE),
        (None, Some(a)) if !absent.contains(a.path()) => format!("@{}", a.path().strip_prefix(&root).unwrap_or(a.path()).display()),
        _ => c.label.clone(),
    };
    let text = chips::inline(&q, &chips, cli_chip).trim().to_string();
    let shown = chips::inline(&q, &chips, composer::shown_chip);
    if text.is_empty() {
        return;
    }
    // Without bracketed paste a new line would send the question: alt-enter is a new line.
    let sent = session::plain(&text);
    events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::Paste { n, text: text.clone(), soft: true, submit: true }));
    events::agent_msg(app, cmds, core_agent::Msg::Board(board_link::Msg::UserAsked));
    let key = info::key(app);
    events::agent_msg(app, cmds, core_agent::Msg::Transcript(transcript::Msg::ToCli { key, sent, shown, info: Some(format!("sent to {}; it queues the message while it works", info::names(app).cli)) }));
    events::agent_msg(app, cmds, core_agent::Msg::View(ViewMsg::ToEnd));
    chat::save_drafts(app, cmds);
}

/// Other questions of the chat of an agent session whose Claude Code session runs, such as a
/// split or a question about the delta, do not go (SESSIONS-4). True when it says so.
pub(crate) fn cli_blocks(app: &mut App, cmds: &mut Commands) -> bool {
    // A side chat asks its fork through the agent, also while the thread runs in a terminal (ASIDE-16).
    if !app.agent.cli().running(active(app)) || side_chats::is_side(&info::key(app)) {
        return false;
    }
    let shows = app.keys.key(Pane::Chat, "handoff").map(|k| format!(": {k} shows it")).unwrap_or_default();
    let (key, cli) = (info::key(app), info::names(app).cli);
    events::agent_msg(app, cmds, core_agent::Msg::Transcript(transcript::Msg::Item { key: key.to_string(), item: Item::Info(format!("this agent session is open in {cli}{shows}")) }));
    true
}

/// No write of a document and no move of a note waits for its answer: the program can end. A move
/// held behind another goes to the runtime at the answer of the first (S76-36).
pub fn writes_done(app: &App) -> bool {
    app.docs.writes().none_runs() && !app.docs.moves_wait() && !app.docs.large().saving()
}

/// True when zendo can quit now. While Claude Code sessions run, the first quit asks, and a
/// second one within 5 s stops them (SESSIONS-6, SESSIONS-19).
pub fn settle_quit(app: &mut App, cmds: &mut Commands) -> bool {
    // The quit stays asked for until the service told the terminals as they are now, and decides
    // with the programs that run at that answer (TERM-18). The background processes get their
    // signal after it, one time.
    let Some(n) = app.quit.then(|| running_at_answer(app, cmds)).flatten() else { return false };
    events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::QuitOver));
    if !app_background::background_msg(app, cmds, core_background::Msg::Quit { ok: app.keys.key(Pane::Question, "ok") }) {
        return false;
    }
    if n == 0 {
        return quit_now(app, cmds);
    }
    if app.agent.cli().quit_asked().is_some_and(|t| app.now.since(t) < QUIT_AGAIN) {
        events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::StopAll));
        return quit_now(app, cmds);
    }
    app.quit = false;
    events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::QuitAsked));
    let (s, run, them) = if n == 1 { ("", "runs", "it") } else { ("s", "run", "them") };
    info::flash(app, format!("{n} {} session{s} or terminal command{s} {run}: quit again to stop {them}", info::names(app).cli));
    false
}

/// A message of the ending of the loop (WRITE-7, COMP-3): a way out quits as the quit key does,
/// unless a quit is asked already, and the quit of a test quits as the key does; the steps of the
/// quit run, and the ending keeps what they decided, which the loop reads through `query::quits`
/// (CORE-3); the end of a run ends the actions that wait (RESP-9).
pub(crate) fn ending_msg(app: &mut App, cmds: &mut Commands, msg: ending::Msg) {
    for out in app.ending.update(msg) {
        match out {
            ending::Out::Quit { again } if again || !app.quit => input::quit(app, cmds),
            ending::Out::Quit { .. } => {}
            ending::Out::EndActions => count::end_actions(app, cmds),
            ending::Out::Settle => {
                let ends = settle_quit(app, cmds);
                ending_msg(app, cmds, ending::Msg::Settled(ending::Decided(ends)));
            }
        }
    }
}

/// The Claude Code sessions and the terminal commands that run at the answer of the terminals to
/// the ask of the quit; none while the answer has not come.
fn running_at_answer(app: &mut App, cmds: &mut Commands) -> Option<usize> {
    let outs = events::agent_update(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::CheckQuit));
    outs.into_iter().find_map(|o| match o {
        core_agent::Out::TermIo(terms_io::Said::QuitReady(n)) => n,
        _ => None,
    })
}

/// After each step: a quit that a step called off while it waited for the answer of the
/// terminals leaves that answer to no quit, so the next quit asks them again (TERM-18, TICKET-1).
pub(crate) fn quit_off(app: &mut App, cmds: &mut Commands) {
    if !app.quit && app.agent.cli().quit_waits() {
        events::agent_msg(app, cmds, core_agent::Msg::TermIo(terms_io::Msg::QuitOff));
    }
}

/// The slot of the terminal of the thread that the chat shows: of the fork that shows, else of the
/// agent session (FORK-20). A fork without a terminal has no slot that runs.
pub(crate) fn active(app: &App) -> usize {
    match side_chats::fork_id(&info::key(app)) {
        Some(zid) => fork_slot_running(app, zid).unwrap_or(usize::MAX),
        None => app.state.session.min(SESSIONS - 1),
    }
}

/// The slot of the terminal of the fork `zid` while it runs (FORK-20).
pub(crate) fn fork_slot_running(app: &App, zid: usize) -> Option<usize> {
    app.agent.cli().running_fork(zid)
}

/// What the terminals tell the root: a Claude session started; a Claude Code session ended, so
/// zendo goes back and opens the agent session again, so the chat shows what happened in Claude
/// Code; a turn or a command ended; a program did not start (SESSIONS-12, SESSIONS-13, NAMES-4,
/// ATTN-1, COMMAND-2).
pub(crate) fn io_said(app: &mut App, cmds: &mut Commands, said: terms_io::Said) {
    use crate::core::terms_io::Said;
    match said {
        Said::Message(n, Message::Session { id, clear }) if n < SESSIONS => {
            // `/clear` typed in Claude Code: the thread ends, and its side chats and forks with it
            // (FORK-22, ASIDE-24).
            if clear {
                side_chat::close_children_of(app, cmds, n);
            }
            names::claude_session_started(app, cmds, n, id, clear);
        }
        Said::Message(n, Message::Session { id, .. }) => fork_cli_started(app, cmds, n, id),
        Said::Message(n, message) => {
            let msg = transcript::Msg::Cli { key: key_of_slot(app, n), message };
            events::agent_msg(app, cmds, core_agent::Msg::Transcript(msg));
        }
        Said::Ended(n) if !agent_slot(n) => {}
        Said::Ended(n) => cli_ended(app, cmds, n),
        Said::Finished(n) => attention::turn_ended(app, cmds, n),
        Said::Failed { n, error } => term_failed(app, n, &error),
        // The quit and the open of the terminal of a fork read them where they ask.
        Said::QuitReady(_) | Said::ForkSlot(_) => {}
    }
}

/// zendo quits: the visit of the open document ends, and the state keeps the place in the last
/// document of the session (FILES-54). The text of write mode was saved by the quit, before the
/// exit waited for its write (S76-9). The runtime does these writes before the program ends
/// (WRITE-7).
fn quit_now(app: &mut App, cmds: &mut Commands) -> bool {
    work::end_visit(app, cmds);
    find::track_recent(app, cmds);
    chat::save_drafts(app, cmds);
    count::end_actions(app, cmds);
    events::agent_msg(app, cmds, core_agent::Msg::Board(board_link::Msg::Quit));
    true
}

#[path = "codex_hooks.rs"]
pub(crate) mod codex_hooks;
#[path = "codex_keys.rs"]
pub(crate) mod codex_keys;
#[path = "cli_forks.rs"]
mod forks;
pub(crate) use forks::{cli_ended, fork_cli_started, fork_slot, key_of_slot};

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
