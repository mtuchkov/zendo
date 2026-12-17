//! The questions of the core about the checkouts of the forks, answered from the disk and from git
//! (FORK-7, FORK-10, FORK-19, HISTORY-12): the runtime looks, the core decides.
use std::path::{Component, Path, PathBuf};

use crate::text::session_ids as ids;
use crate::core::app::Msg;
use crate::core::side_chats::{Cmd as Ask, Told};
use crate::core::codex_trust as core_codex_trust;
use crate::setup::{answers, codex_trust as setup_codex_trust};
use crate::setup::fonts::recipe;
use std::{fs, process};
use std::process::Stdio;

/// The answer to `ask` in the repository `root`: the answer of the side chats only, which the
/// dispatch of `perform` gives to the agent group (ADR 0043, COMP-6). The type is the check: a
/// function of the side chats cannot answer with a message of the agent group; this does not
/// compile:
///
/// ```compile_fail,E0308
/// use zendo::core::{agent, side_chats};
///
/// fn perform(ticket: u64) -> side_chats::Told {
///     agent::Msg::from(side_chats::Told::Failed { ticket })
/// }
/// ```
///
/// The same message is an answer of the agent group, and the answer of the side chats is the
/// answer of the side chats:
///
/// ```
/// use zendo::core::{agent, side_chats};
///
/// fn agent_group(ticket: u64) -> agent::Msg {
///     agent::Msg::from(side_chats::Told::Failed { ticket })
/// }
///
/// fn perform(ticket: u64) -> side_chats::Told {
///     side_chats::Told::Failed { ticket }
/// }
/// # let _ = (agent_group(1), perform(1));
/// ```
pub fn perform(ask: Ask, root: &Path) -> Told {
    match ask {
        Ask::Number { parent, start, ticket } => {
            let free = |n: &usize| !root.join(".worktrees").join(ids::show(ids::fork(parent, *n))).exists();
            Told::Number { n: (start..ids::FORKS).find(free), ticket }
        }
        Ask::Dirty { dirs, ticket } => Told::Dirty { dirty: dirs.into_iter().find(|d| uncommitted(d)), ticket },
        Ask::Edit(edit) => {
            let outside = edit.blind || resolved(&edit.tree).is_none_or(|tree| edit.paths.iter().any(|p| resolved(p).is_none_or(|p| !p.starts_with(&tree))));
            Told::Edit { edit, outside }
        }
    }
}

/// The answer `told` for the side chats in the message of the root, which the root and the agent
/// group give down to them: the guard answers the question of a command that failed with it
/// (COMP-6, COMMAND-10).
pub(super) fn told_msg(told: Told) -> Msg {
    Msg::agent(told)
}

/// The answer to a question about the machine, from the disk (CODEXCLI-6, CODEXCLI-7, CMD-31,
/// CMD-32), in the answer of the questions only (ADR 0043, COMP-6); an answer of the user tells
/// nothing back. A trust or a working recipe that a check finds is the memory of a yes: a no from
/// before goes.
pub fn codex(ask: core_codex_trust::Cmd, locks: &Path) -> Option<core_codex_trust::Told> {
    use crate::core::codex_trust::{Cmd as Ask, Question, Told};
    use crate::setup::answers::{Answers, CODEX_TRUST, FONT_RECIPE, fingerprint};
    let answers = |path: Option<PathBuf>| path.map_or_else(Answers::none, |p| Answers::at(p, locks.to_path_buf()));
    let told = match ask {
        Ask::Check { config, needs_home: true, .. } if !config.parent().is_some_and(Path::is_dir) => Told::NoCodex,
        Ask::Check { config, answers: path, .. } => {
            let text = fs::read_to_string(&config).unwrap_or_default();
            let (trusted, state, kept) = (setup_codex_trust::trusts(&text), setup_codex_trust::state(&text), answers(path));
            if trusted {
                let _ = kept.forget(CODEX_TRUST);
                let _ = kept.drop_retry(CODEX_TRUST);
            }
            Told::Checked { trusted, said_no: kept.said_no(CODEX_TRUST, &state), state }
        }
        Ask::Record { config, answers: path } => {
            let error = setup_codex_trust::record(locks, &config).err().map(|e| e.to_string());
            // A yes that did not persist comes again at the next start (CMD-33).
            let _ = if error.is_some() { answers(path).mark_retry(CODEX_TRUST) } else { answers(path).drop_retry(CODEX_TRUST) };
            Told::Recorded { error }
        }
        Ask::Answered { answers: path, question, state, no } => {
            let (question, mark) = match question {
                Question::Trust => (CODEX_TRUST, CODEX_TRUST.to_string()),
                Question::Recipe(terminal) => (FONT_RECIPE, answers::recipe_mark(&terminal)),
            };
            let kept = Answers::at(path, locks.to_path_buf());
            if no {
                let _ = kept.remember(question, &state, false);
            }
            let _ = kept.drop_retry(&mark);
            return None;
        }
        Ask::Recipe { answers: path, recipes, terminal } => {
            let (state, kept) = (fingerprint(&[&terminal]), answers(path));
            let works = recipe::works(&recipes, &terminal);
            if works {
                let _ = kept.forget(FONT_RECIPE);
                let _ = kept.drop_retry(&answers::recipe_mark(&terminal));
            }
            Told::Recipe { works, said_no: kept.said_no(FONT_RECIPE, &state), state, terminal }
        }
    };
    Some(told)
}

/// The checkout at `dir` has changes of its files that are not committed; false when `dir` is no
/// checkout or git cannot say. A new file that git does not track does not count: a new thread or
/// the close of a fork leaves it where it is.
pub fn uncommitted(dir: &Path) -> bool {
    // A folder that is not a checkout of its own would show the changes of the checkout above it.
    if !dir.join(".git").exists() {
        return false;
    }
    process::Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=no"])
        .current_dir(dir)
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
}

/// `path` as the file system resolves it: the deepest part that is there as the file system follows
/// it, links and `..` in their order, and then `.` and `..` of the rest, which is not there yet, so
/// that a path cannot leave a worktree through them. None when a link on the way leads nowhere: a
/// write through it could make a file anywhere (FORK-10).
pub fn resolved(path: &Path) -> Option<PathBuf> {
    // A link that leads nowhere is there for `symlink_metadata`, and canonicalize fails on it.
    let base = path.ancestors().find(|a| a.symlink_metadata().is_ok())?;
    let rest = path.strip_prefix(base).map(Path::to_path_buf).unwrap_or_default();
    Some(rest.components().fold(base.canonicalize().ok()?, |mut p, c| {
        match c {
            Component::ParentDir => drop(p.pop()),
            Component::CurDir => {}
            c => p.push(c),
        }
        p
    }))
}

#[cfg(test)]
#[path = "perform_forks_tests.rs"]
mod tests;
