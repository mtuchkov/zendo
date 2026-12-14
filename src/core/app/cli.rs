//! The Claude Code sessions of the agent sessions (docs/zendo/sessions.md): open them, the input of
//! the session view, the end of a session, and the question on quit.
use super::{App, Chip, Cmd, Commands, Item, KeyCode, KeyEvent, PathBuf, SESSIONS, agent, chips, count, session_key};
use crate::keys::Pane;
use crate::session::{QUIT_AGAIN, keys};

/// `ctrl-o`: show the Claude Code session of the active agent session; start it first if it
/// does not run. While the chat answers, the session view waits for the end of the turn
/// (SESSIONS-7, HANDOFF-1).
pub(crate) fn open_cli(app: &mut App, cmds: &mut Commands) {
    if crate::core::app::info::cli_off(app) {
        return;
    }
    if crate::core::app::info::handoff_cli(app).is_none() {
        return crate::core::app::info::flash(app, format!("{} has no command line with a resume", crate::core::app::info::agent_label(app)));
    }
    let key = crate::core::app::info::key(app);
    // A fork goes on in a terminal of its own (FORK-20).
    let n = match crate::core::side_chats::fork_id(&key) {
        Some(zid) => match fork_slot(app, cmds, zid) {
            Some(n) => n,
            None => return crate::core::app::info::flash(app, "too many forks run in terminals: end one first"),
        },
        None => active(app),
    };
    if app.agent.cli().running(n) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(Some(n))));
        return;
    }
    if app.agent.threads().get(&key).is_some_and(|t| t.busy.is_some()) {
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(crate::core::hold::Msg::Start { n, at: app.now.instant }));
    }
    start_cli(app, cmds, n, None);
}

/// Start the Claude Code session of agent session `n` and show it; `prompt`: its first prompt
/// (HANDOFF-5).
pub(crate) fn start_cli(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>) {
    if crate::core::app::info::cli_off(app) {
        return;
    }
    let Some(cmd) = crate::core::app::info::handoff_cli(app) else { return };
    if thread_of(app, n).is_none() {
        return crate::core::app::info::flash(app, "no thread yet: ask something first");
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
pub(crate) fn open_now(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>, cmd: crate::session::Command) {
    let Some(id) = thread_of(app, n) else { return };
    // The model counts the session as running at once; a start that fails comes back as a
    // message (`term_failed`).
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Open { n, command: cmd, id, prompt: prompt.map(str::to_string), root: app.cfg.root.clone() }));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(Some(n))));
}

/// The program of slot `n` did not start: the model shows no terminal for it.
pub(crate) fn term_failed(app: &mut App, cmds: &mut Commands, n: usize, error: &str) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Failed(n)));
    let what = if crate::session::agent(n) { crate::core::app::info::handoff_cli(app).map_or_else(|| crate::core::app::info::names(app).cli, |cmd| cmd.program) } else { "the shell".to_string() };
    crate::core::app::info::flash(app, format!("could not start {what}: {error}"));
}

/// A key in the session view: leave, another session, or a key for Claude Code (SESSIONS-9 to
/// SESSIONS-11).
pub(crate) fn key_cli(app: &mut App, cmds: &mut Commands, n: usize, k: KeyEvent) {
    if app.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
        crate::core::app::count::did(app, cmds, Pane::Session, "leave");
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Leave(n)));
    }
    use crate::keys::GlobalAct;
    let global = app.keys.get::<crate::keys::GlobalAct>(&k).filter(|a| *a != GlobalAct::TerminalRun && count::session_action(*a));
    crate::core::app::count::did_some(app, cmds, Pane::Global, global.map(GlobalAct::name));
    if let Some(a @ (GlobalAct::NextSession | GlobalAct::PrevSession)) = global {
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::StepFull { forward: a == GlobalAct::NextSession }));
    }
    if global == Some(GlobalAct::Terminal) {
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Next));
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
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Full(m)));
        return crate::core::app::chat::switch_session(app, cmds, m);
    }
    let app_cursor = app.agent.cli().with_screen(n, |s| s.application_cursor()).unwrap_or(false);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Write { n, bytes: keys::encode(&k, app_cursor) }));
}

/// Paste in the session view.
pub(crate) fn paste_cli(app: &mut App, cmds: &mut Commands, n: usize, s: &str) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Paste { n, text: s.to_string(), soft: false, submit: false }));
}

/// The states, and the sessions that ended: zendo goes back, and opens the agent session again,
/// so the chat shows what happened in Claude Code (SESSIONS-12, SESSIONS-13).
pub(crate) fn cli_tick(app: &mut App, cmds: &mut Commands) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Tick));
}

/// `enter` in the chat of an agent session whose Claude Code session runs: the question goes to
/// Claude Code as typed, and Claude Code queues it while it works (SESSIONS-4). Each chip goes
/// at its place: a text as `⟦` its text `⟧`, a file as `@path`, the file of a red chip as its
/// label (CLAUDE-57, CLAUDE-59, CLAUDE-60).
pub(crate) fn send_to_cli(app: &mut App, cmds: &mut Commands) {
    let n = active(app);
    let message = super::chat::input(app, cmds, crate::core::app::ComposerMsg::TakeMessage).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Message(q, chips) = o { Some((q, chips)) } else { None });
    let Some((q, chips)) = message else { return };
    let (root, absent) = (app.cfg.root.clone(), app.docs.library_view().absent.clone());
    let cli_chip = |c: &Chip| match (&c.context, &c.attach) {
        (Some(ctx), _) => format!("{}{ctx}{}", chips::OPEN, chips::CLOSE),
        (None, Some(a)) if !absent.contains(a.path()) => format!("@{}", a.path().strip_prefix(&root).unwrap_or(a.path()).display()),
        _ => c.label.clone(),
    };
    let text = chips::inline(&q, &chips, cli_chip).trim().to_string();
    let shown = chips::inline(&q, &chips, crate::core::app::composer::shown_chip);
    if text.is_empty() {
        return;
    }
    // Without bracketed paste a new line would send the question: alt-enter is a new line.
    let sent = crate::session::plain(&text);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Paste { n, text: text.clone(), soft: true, submit: true }));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::UserAsked));
    let (key, now) = (crate::core::app::info::key(app), app.now.instant);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::ToCli { key, sent, shown, info: Some(format!("sent to {}; it queues the message while it works", crate::core::app::info::names(app).cli)), now }));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::ToEnd));
    crate::core::app::chat::save_drafts(app, cmds);
}

/// Other questions of the chat of an agent session whose Claude Code session runs, such as a
/// split or a question about the delta, do not go (SESSIONS-4). True when it says so.
pub(crate) fn cli_blocks(app: &mut App, cmds: &mut Commands) -> bool {
    // A side chat asks its fork through the agent, also while the thread runs in a terminal (ASIDE-16).
    if !app.agent.cli().running(active(app)) || crate::core::side_chats::is_side(&crate::core::app::info::key(app)) {
        return false;
    }
    let shows = app.keys.key(Pane::Chat, "handoff").map(|k| format!(": {k} shows it")).unwrap_or_default();
    let (key, cli) = (crate::core::app::info::key(app), crate::core::app::info::names(app).cli);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item { key: key.to_string(), item: Item::Info(format!("this agent session is open in {cli}{shows}")), now: app.now.instant }));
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
    // The quit stays asked for until the service told the terminals as they are now. The
    // background processes get their signal after it, one time.
    let ready = |o: &crate::core::agent::Out| matches!(o, crate::core::agent::Out::TermIo(crate::core::terms_io::Out::QuitReady(true)));
    let fresh = app.quit && crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::CheckQuit)).iter().any(ready);
    if !fresh {
        return false;
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::QuitDecided));
    if !crate::core::app::background::background_msg(app, cmds, crate::core::background::Msg::Quit { ok: app.keys.key(crate::keys::Pane::Question, "ok") }) {
        return false;
    }
    if !app.agent.cli().any_running() {
        return quit_now(app, cmds);
    }
    if app.agent.cli().quit_asked().is_some_and(|t| app.now.since(t) < QUIT_AGAIN) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::StopAll));
        return quit_now(app, cmds);
    }
    app.quit = false;
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::QuitAsked(app.now.instant)));
    let n = app.agent.cli().count();
    let (s, run, them) = if n == 1 { ("", "runs", "it") } else { ("s", "run", "them") };
    crate::core::app::info::flash(app, format!("{n} {} session{s} or terminal command{s} {run}: quit again to stop {them}", crate::core::app::info::names(app).cli));
    false
}

/// The slot of the terminal of the thread that the chat shows: of the fork that shows, else of the
/// agent session (FORK-20). A fork without a terminal has no slot that runs.
pub(crate) fn active(app: &App) -> usize {
    match crate::core::side_chats::fork_id(&crate::core::app::info::key(app)) {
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
/// Code; a turn or a command ended (SESSIONS-12, SESSIONS-13, NAMES-4, ATTN-1).
pub(crate) fn io_said(app: &mut App, cmds: &mut Commands, out: crate::core::terms_io::Out) {
    use crate::core::terms_io::Out;
    match out {
        Out::Message(n, crate::session::Message::Session { id, clear }) if n < SESSIONS => {
            // `/clear` typed in Claude Code: the thread ends, and its side chats and forks with it
            // (FORK-22, ASIDE-24).
            if clear {
                crate::core::app::side_chat::close_children_of(app, cmds, n);
            }
            crate::core::app::work::names::claude_session_started(app, cmds, n, id, clear);
        }
        Out::Message(n, crate::session::Message::Session { id, .. }) => fork_cli_started(app, cmds, n, id),
        Out::Message(n, message) => {
            let msg = crate::core::transcript::Msg::Cli { key: key_of_slot(app, n), message, now: app.now.instant };
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(msg));
        }
        Out::Ended(n) if !crate::session::agent(n) => {}
        Out::Ended(n) => cli_ended(app, cmds, n),
        Out::Finished(n) => crate::core::app::attention::turn_ended(app, cmds, n),
        Out::Cmd(cmd) => cmds.terms.push(Cmd::Term(cmd)),
        // The quit and the open of the terminal of a fork read them where they ask.
        Out::QuitReady(_) | Out::ForkSlot(_) => {}
    }
}

/// zendo quits: the visit of the open document ends, and the state keeps the place in the last
/// document of the session (FILES-54). The text of write mode was saved by the quit, before the
/// exit waited for its write (S76-9). The runtime does these writes before the program ends
/// (WRITE-7).
fn quit_now(app: &mut App, cmds: &mut Commands) -> bool {
    crate::core::app::work::end_visit(app, cmds);
    crate::core::app::find::track_recent(app, cmds);
    crate::core::app::chat::save_drafts(app, cmds);
    crate::core::app::count::end_actions(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::Quit));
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
