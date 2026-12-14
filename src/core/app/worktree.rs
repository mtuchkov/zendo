//! The worktree views of the file tree in the app: a popup before a file action while the agent of the
//! session answers (FILES-37), and the recap of the worktree diff (FILES-28, FILES-29, FILES-36).
use super::*;

/// zendo looks this often whether the changes of the worktree differ from its last recap.
pub const RECAP_EVERY: Duration = Duration::from_secs(10 * 60);
const PROMPT: &str = "Recap the changes of the worktree below, for me to read at a glance.\n\
    Rules: at most 5 short markdown bullets, no preamble, no heading. Do not use tools and do not edit files.\n\
    Say what the changes do as a whole and why they matter. No open questions.\n\n";

#[derive(Default)]
pub struct WorktreeUi {
    /// A file action that waits for the popup, while the agent of the session answers.
    pub confirm: Option<TreeAct>,
    /// When zendo last looked whether the recap of the worktree is out of date.
    pub recap_check: Option<Instant>,
}

/// A file action from the tree: `d`, `r` or `m` on a file, or a new file or folder.
#[derive(Clone, Debug)]
pub enum TreeAct {
    File(Option<PathBuf>, char),
    New { folder: bool },
}

impl TreeAct {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            TreeAct::File(_, 'd') => "delete",
            TreeAct::File(_, 'r') => "rename",
            TreeAct::File(..) => "move",
            TreeAct::New { folder: true } => "new folder",
            TreeAct::New { folder: false } => "new file",
        }
    }
}

/// The agent of session `n` answers: in the chat, or in its Claude Code session.
fn session_works(app: &App, n: usize) -> bool {
    let chat = app
        .agent
        .threads()
        .get(&session_key(n))
        .is_some_and(|t| t.busy.is_some());
    chat || app.agent.cli().state(n) == Some(crate::session::State::Works)
}

/// A file action from the tree. In a worktree view, while its agent answers, a popup asks first.
pub(crate) fn tree_act(app: &mut App, cmds: &mut Commands, act: TreeAct) {
    let works = session_works(app, app.state.session);
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Tree { act, works }),
    );
}

/// The popup is open: `y` goes on with the action; any other key drops it.
pub(crate) fn key_confirm(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    let yes = app.keys.get::<crate::keys::QuestionAct>(&k) == Some(crate::keys::QuestionAct::Yes);
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Confirm(yes)),
    );
}

/// The text of the popup; it names the key of `yes` from the keymap (KEYMAP-11).
pub fn confirm_text(app: &App) -> Option<String> {
    let yes = app
        .keys
        .key(crate::keys::Pane::Question, "yes")
        .unwrap_or_else(|| "The key of yes".to_string());
    app.docs.files().confirm_text(app.state.session, &yes)
}

/// The time of the next look at the changes of the worktree for its recap.
pub(crate) fn worktree_recap_at(app: &App) -> Option<Instant> {
    let tree = app.docs.files().tree_view();
    let ready = app.state.tree
        && tree.view.is_worktree()
        && app.agent.jobs().free()
        && app.agent.link().ready()
        && !app.cfg.offline;
    (ready && tree.worktree.is_some()).then(|| {
        app.docs
            .files()
            .worktree()
            .recap_check
            .map_or(app.now.instant, |at| at + RECAP_EVERY)
    })
}

/// Called on every tick: while a worktree view shows, write the recap of the worktree again when
/// its changes differ from those of the last recap, at most every 10 minutes. The agent does not
/// need to be idle (FILES-29); the recap goes in a separate session without tools (FILES-36).
pub fn worktree_recap_tick(app: &mut App, cmds: &mut Commands) {
    let ready =
        app.state.tree && app.agent.jobs().free() && app.agent.link().ready() && !app.cfg.offline;
    let recap = |o| {
        if let TreeOut::Recap { wt, base, name } = o {
            Some((wt, base, name))
        } else {
            None
        }
    };
    let Some((wt, base, name)) = ready
        .then(|| {
            super::tree::tree(app, cmds, TreeMsg::Recap)
                .into_iter()
                .find_map(recap)
        })
        .flatten()
    else {
        return;
    };
    if app
        .docs
        .files()
        .worktree()
        .recap_check
        .is_some_and(|t| app.now.since(t) < RECAP_EVERY)
    {
        return;
    }
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Files(FilesMsg::RecapChecked(app.now.instant)),
    );
    // The runtime reads the changes from git; the recap starts with its answer.
    cmds.push(Cmd::WorktreeDiff {
        root: app.cfg.root.clone(),
        wt,
        base,
        name,
    });
}

/// The changes of the worktree `wt` came: the recap starts when they differ from those of
/// the last recap, and the agent still has time for it.
pub(crate) fn worktree_diff(
    app: &mut App,
    cmds: &mut Commands,
    wt: PathBuf,
    (diff, name, base): (String, String, Option<String>),
) {
    let rel = wt.display().to_string();
    let hash = state::hash(&diff);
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
    if !app.agent.jobs().free() || !app.agent.link().ready() {
        // The agent is busy: the next check asks for the changes again.
        return crate::core::app::files_apply::docs_msg(
            app,
            cmds,
            crate::core::docs::Msg::Files(FilesMsg::RecapAgain),
        );
    }
    let text = recap_prompt(&rel, &name, &diff);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Prompt {
            key: format!("{RECAP_PREFIX}{rel}"),
            known: None,
            text,
            attach: vec![],
            reads: vec![],
        })),
    );
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob {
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
        }))),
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
