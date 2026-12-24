//! The worktree views of the file tree in the app: a popup before a file action while the agent of the
//! session answers (FILES-37), and the recap of the worktree diff (FILES-28, FILES-29, FILES-36).
use super::{App, Commands, Instant, KeyEvent, PathBuf, RECAP_PREFIX, agent, session_key};
use crate::core::agent as core_agent;
use crate::core::agent::jobs;
use crate::core::agent::jobs::RecapJob;
use crate::core::app::{events, library};
use crate::core::shared::session;
use crate::keys::{Pane, QuestionAct};
use crate::text::fnv;

const PROMPT: &str = "Recap the changes of the worktree below, for me to read at a glance.\n\
    Rules: at most 5 short markdown bullets, no preamble, no heading. Do not use tools and do not edit files.\n\
    Say what the changes do as a whole and why they matter. No open questions.\n\n";

/// The agent of session `n` answers: in the chat, or in its Claude Code session.
fn session_works(app: &App, n: usize) -> bool {
    let chat = app
        .agent
        .threads()
        .get(&session_key(n))
        .is_some_and(|t| t.busy.is_some());
    chat || app.agent.slot_state(n) == Some(session::State::Works)
}

/// A file action from the tree. In a worktree view, while its agent answers, a popup asks first.
/// A new file or folder starts in the folder of the selection of the tree.
fn where_now(app: &App) -> (bool, String) {
    let tree = app.docs.tree_view();
    let works = tree.worktree_view && session_works(app, app.state.session);
    (works, tree.folder)
}

/// A new file or folder from the tree (FILES-17).
pub(in crate::core) fn new_file(app: &mut App, cmds: &mut Commands, folder: bool) {
    let here = where_now(app);
    library::new_file(app, cmds, folder, here);
}

/// `d`, `r` or `m` on the file `rel` of the tree (FILES-37).
pub(in crate::core) fn file_act(
    app: &mut App,
    cmds: &mut Commands,
    rel: Option<PathBuf>,
    what: char,
) {
    let here = where_now(app);
    library::file_act(app, cmds, (rel, what), here);
}

/// The popup is open: `y` goes on with the action; any other key drops it.
pub(in crate::core) fn key_confirm(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    let yes = app.keys.get::<QuestionAct>(&k) == Some(QuestionAct::Yes);
    let at = app.docs.tree_view().folder;
    library::confirm(app, cmds, yes, at);
}

/// The text of the popup; it names the key of `yes` from the keymap (KEYMAP-11).
pub fn confirm_text(app: &App) -> Option<String> {
    let yes = app
        .keys
        .key(Pane::Question, "yes")
        .unwrap_or_else(|| "The key of yes".to_string());
    app.docs.confirm_text(app.state.session, &yes)
}

/// The time of the next look at the changes of the worktree for its recap.
pub(in crate::core) fn worktree_recap_at(app: &App) -> Option<Instant> {
    let tree = app.docs.tree_view();
    let ready = app.state.tree
        && tree.view.is_worktree()
        && app.agent.takes_worktree_recap()
        && !app.cfg.offline;
    (ready && tree.worktree.is_some()).then(|| app.docs.recap_next().unwrap_or(app.now.instant))
}

/// Called on every tick: while a worktree view shows, write the recap of the worktree again when
/// its changes differ from those of the last recap, at most every 10 minutes. The agent does not
/// need to be idle (FILES-29); the recap goes in a separate session without tools (FILES-36).
pub fn worktree_recap_tick(app: &mut App, cmds: &mut Commands) {
    let ready = app.state.tree && app.agent.takes_worktree_recap() && !app.cfg.offline;
    let Some(worktree) = ready.then(|| super::tree::recap_ask(app, cmds)).flatten() else {
        return;
    };
    // The library asks the runtime for the changes at most every `RECAP_EVERY`; the recap starts
    // with their answer.
    library::recap(app, cmds, worktree);
}

/// The changes of the worktree `wt` came: the recap starts when they differ from those of
/// the last recap, and the agent still has time for it.
pub(in crate::core) fn worktree_diff(
    app: &mut App,
    cmds: &mut Commands,
    wt: PathBuf,
    (diff, name, base): (String, String, Option<String>),
) {
    let rel = wt.display().to_string();
    let hash = fnv::hash(&diff);
    let fresh = app
        .state
        .files
        .get(&rel)
        .and_then(|f| f.recap.as_ref())
        .is_some_and(|r| r.of_hash == hash);
    // FILES-100: the changes against an old base start no recap; the check of the new base comes.
    let old = super::tree::base_of(app, cmds, wt.clone()) != base;
    if old || fresh || diff.trim().is_empty() {
        return;
    }
    if !app.agent.takes_worktree_recap() {
        // The agent is busy: the next check asks for the changes again.
        return library::recap_again(app, cmds);
    }
    let text = recap_prompt(&rel, &name, &diff);
    let key = format!("{RECAP_PREFIX}{rel}");
    events::to_agent(
        app,
        cmds,
        agent::Cmd::Prompt {
            key: key.clone(),
            known: None,
            text,
            attach: vec![],
            reads: vec![],
        },
    );
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Jobs(jobs::Msg::Start {
            key: key.clone(),
            job: Box::new(RecapJob {
                rel,
                hash,
                text: String::new(),
                buf: String::new(),
                auto: true,
                failed: None,
                meta: None,
                review: false,
                name: None,
                title: None,
            }),
        }),
    );
}

/// The prompt of the recap of the worktree `rel`, with its changes `diff` against the merge base
/// with `base` (FILES-93).
fn recap_prompt(rel: &str, base: &str, diff: &str) -> String {
    format!(
        "{PROMPT}Worktree: {rel}\n--- the changes against the merge base with {base} ---\n{diff}\n"
    )
}

#[cfg(test)]
#[path = "worktree_tests.rs"]
mod tests;
