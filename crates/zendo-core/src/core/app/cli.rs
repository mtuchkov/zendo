//! The Claude Code sessions of the agent sessions (docs/zendo/sessions.md): open them, the input of
//! the session view, the end of a session, and the question on quit.
use super::{
    App, Chip, Cmd, Commands, Item, KeyCode, KeyEvent, PathBuf, SESSIONS, agent, chips, count,
    session_key,
};
use crate::core::agent as core_agent;
use crate::core::agent::{hold, terms_io, transcript};
use crate::core::app::leaving_group;
use crate::core::app::{ViewMsg, chat, composer, events, find, info, leaving, side_info, work};
use crate::core::shared::agent::{fork_id, is_side};
use crate::core::shared::session;
use crate::keys as crate_keys;
use crate::keys::{Pane, SessionAct};

/// `ctrl-o`: show the Claude Code session of the active agent session; start it first if it
/// does not run. While the chat answers, the session view waits for the end of the turn
/// (SESSIONS-7, HANDOFF-1).
pub(in crate::core) fn open_cli(app: &mut App, cmds: &mut Commands) {
    if info::cli_off(app) {
        return;
    }
    if info::handoff_cli(app).is_none() {
        return info::flash(
            app,
            format!(
                "{} has no command line with a resume",
                info::agent_label(app)
            ),
        );
    }
    let key = info::key(app);
    // A fork goes on in a terminal of its own (FORK-20).
    let n = match fork_id(&key) {
        Some(zid) => match fork_slot(app, cmds, zid) {
            Some(n) => n,
            None => return info::flash(app, "too many forks run in terminals: end one first"),
        },
        None => active(app),
    };
    if app.agent.slot_runs(n) {
        events::agent_msg(
            app,
            cmds,
            core_agent::Msg::Terms(terms_io::Msg::View(Some(n))),
        );
        return;
    }
    if app
        .agent
        .threads()
        .get(&key)
        .is_some_and(|t| t.busy.is_some())
    {
        return events::agent_msg(
            app,
            cmds,
            core_agent::Msg::Hold(hold::Msg::Start {
                n,
                at: app.now.instant,
            }),
        );
    }
    start_cli(app, cmds, n, None);
}

/// Start the Claude Code session of agent session `n` and show it; `prompt`: its first prompt
/// (HANDOFF-5).
pub(in crate::core) fn start_cli(
    app: &mut App,
    cmds: &mut Commands,
    n: usize,
    prompt: Option<&str>,
) {
    if info::cli_off(app) {
        return;
    }
    let Some(cmd) = info::handoff_cli(app) else {
        return;
    };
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
    app.agent
        .threads()
        .get(&key)
        .and_then(|t| t.session.clone())
        .or_else(|| app.state.session(&app.cfg.threads_key(), &key))
}

/// A key in the session view: leave, another session, or a key for Claude Code (SESSIONS-9 to
/// SESSIONS-11).
pub(in crate::core) fn key_cli(app: &mut App, cmds: &mut Commands, n: usize, k: KeyEvent) {
    if app.keys.get::<SessionAct>(&k) == Some(SessionAct::Leave) {
        count::did(app, cmds, Pane::Session, "leave");
        return events::agent_msg(app, cmds, core_agent::Msg::Terms(terms_io::Msg::Leave(n)));
    }
    use crate::keys::GlobalAct;
    let global = app
        .keys
        .get::<crate_keys::GlobalAct>(&k)
        .filter(|a| *a != GlobalAct::TerminalRun && count::session_action(*a));
    count::did_some(app, cmds, Pane::Global, global.map(GlobalAct::name));
    if let Some(a @ (GlobalAct::NextSession | GlobalAct::PrevSession)) = global {
        return events::agent_msg(
            app,
            cmds,
            core_agent::Msg::Terms(terms_io::Msg::StepFull {
                forward: a == GlobalAct::NextSession,
            }),
        );
    }
    if global == Some(GlobalAct::Terminal) {
        return events::agent_msg(app, cmds, core_agent::Msg::Terms(terms_io::Msg::Next));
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
        events::agent_msg(app, cmds, core_agent::Msg::Terms(terms_io::Msg::Full(m)));
        return chat::switch_session(app, cmds, m);
    }
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Terms(terms_io::Msg::Key { n, key: k }),
    );
}

/// Paste in the session view.
pub(in crate::core) fn paste_cli(app: &mut App, cmds: &mut Commands, n: usize, s: &str) {
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Terms(terms_io::Msg::Paste {
            n,
            text: s.to_string(),
            soft: false,
            submit: false,
        }),
    );
}

/// `enter` in the chat of an agent session whose Claude Code session runs: the question goes to
/// Claude Code as typed, and Claude Code queues it while it works (SESSIONS-4). Each chip goes
/// at its place: a text as `⟦` its text `⟧`, a file as `@path`, the file of a red chip as its
/// label (CLAUDE-57, CLAUDE-59, CLAUDE-60).
pub(in crate::core) fn send_to_cli(app: &mut App, cmds: &mut Commands) {
    let n = active(app);
    let message = super::chat::take_message(app, cmds, side_info::input_slot(app));
    let Some((q, chips)) = message else { return };
    let (root, absent) = (app.cfg.root.clone(), app.docs.library_view().absent.clone());
    let cli_chip = |c: &Chip| match (&c.context, &c.attach) {
        (Some(ctx), _) => format!("{}{ctx}{}", chips::OPEN, chips::CLOSE),
        (None, Some(a)) if !absent.contains(a.path()) => format!(
            "@{}",
            a.path().strip_prefix(&root).unwrap_or(a.path()).display()
        ),
        _ => c.label.clone(),
    };
    let text = chips::inline(&q, &chips, cli_chip).trim().to_string();
    let shown = chips::inline(&q, &chips, composer::shown_chip);
    if text.is_empty() {
        return;
    }
    // Without bracketed paste a new line would send the question: alt-enter is a new line.
    let sent = session::plain(&text);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Terms(terms_io::Msg::Paste {
            n,
            text: text.clone(),
            soft: true,
            submit: true,
        }),
    );
    events::agent_msg(app, cmds, core_agent::Msg::user_asked());
    let key = info::key(app);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::ToCli {
            key,
            sent,
            shown,
            info: Some(format!(
                "sent to {}; it queues the message while it works",
                info::names(app).cli
            )),
        }),
    );
    events::agent_msg(app, cmds, core_agent::Msg::View(ViewMsg::ToEnd));
    chat::save_drafts(app, cmds);
}

/// Other questions of the chat of an agent session whose Claude Code session runs, such as a
/// split or a question about the delta, do not go (SESSIONS-4). True when it says so.
pub(in crate::core) fn cli_blocks(app: &mut App, cmds: &mut Commands) -> bool {
    // A side chat asks its fork through the agent, also while the thread runs in a terminal (ASIDE-16).
    if !app.agent.slot_runs(active(app)) || is_side(&info::key(app)) {
        return false;
    }
    let shows = app
        .keys
        .key(Pane::Chat, "handoff")
        .map(|k| format!(": {k} shows it"))
        .unwrap_or_default();
    let (key, cli) = (info::key(app), info::names(app).cli);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::Item {
            key: key.to_string(),
            item: Item::Info(format!("this agent session is open in {cli}{shows}")),
        }),
    );
    true
}

/// No write of a document and no move of a note waits for its answer: the program can end. A move
/// held behind another goes to the runtime at the answer of the first (S76-36).
pub fn writes_done(app: &App) -> bool {
    app.docs.writes().none_runs() && !app.docs.moves_wait() && !app.docs.large_saving()
}

/// True when zendo can quit now. While Claude Code sessions run, the first quit asks, and a
/// second one within 5 s stops them (SESSIONS-6, SESSIONS-19).
pub fn settle_quit(app: &mut App, cmds: &mut Commands) -> bool {
    // The quit stays asked for until the service told the terminals as they are now, and decides
    // with the programs that run at that answer (TERM-18). The background processes get their
    // signal after it, one time.
    let Some(n) = app.quit.then(|| running_at_answer(app, cmds)).flatten() else {
        return false;
    };
    events::agent_msg(app, cmds, core_agent::Msg::Terms(terms_io::Msg::QuitOver));
    app.quit_asked = false;
    if !leaving::leaving_msg(
        app,
        cmds,
        leaving_group::Msg::quit_processes(app.keys.key(Pane::Question, "ok")),
    ) {
        return false;
    }
    if n == 0 {
        return quit_now(app, cmds);
    }
    // The terminals decide with the time of the step: a quit within 5 s of the question stops the
    // sessions.
    let outs = events::agent_update(app, cmds, core_agent::Msg::Terms(terms_io::Msg::QuitAgain));
    if outs
        .iter()
        .any(|o| matches!(o, core_agent::Out::QuitStops(true)))
    {
        return quit_now(app, cmds);
    }
    app.quit = false;
    let (s, run, them) = if n == 1 {
        ("", "runs", "it")
    } else {
        ("s", "run", "them")
    };
    info::flash(
        app,
        format!(
            "{n} {} session{s} or terminal command{s} {run}: quit again to stop {them}",
            info::names(app).cli
        ),
    );
    false
}

/// The Claude Code sessions and the terminal commands that run at the answer of the terminals to
/// the ask of the quit; none while the answer has not come.
fn running_at_answer(app: &mut App, cmds: &mut Commands) -> Option<usize> {
    app.quit_asked = true;
    let outs = events::agent_update(app, cmds, core_agent::Msg::Terms(terms_io::Msg::CheckQuit));
    outs.into_iter().find_map(|o| match o {
        core_agent::Out::QuitReady(n) => n,
        _ => None,
    })
}

/// After each step: a quit that a step called off while it waited for the answer of the
/// terminals leaves that answer to no quit, so the next quit asks them again (TERM-18, TICKET-1).
/// The root tells the terminals only when its quit asked them and has not decided.
pub(in crate::core) fn quit_off(app: &mut App, cmds: &mut Commands) {
    if !app.quit && app.quit_asked {
        app.quit_asked = false;
        events::agent_msg(app, cmds, core_agent::Msg::Terms(terms_io::Msg::QuitOff));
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
    events::agent_msg(app, cmds, core_agent::Msg::board_quit());
    true
}

#[path = "codex_hooks.rs"]
pub(in crate::core) mod codex_hooks;
#[path = "codex_keys.rs"]
pub(in crate::core) mod codex_keys;
#[path = "cli_forks.rs"]
mod forks;
pub(in crate::core) use forks::{active, cli_message, fork_slot_running, open_now, term_failed};
pub(in crate::core) use forks::{cli_ended, fork_slot, key_of_slot};

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
