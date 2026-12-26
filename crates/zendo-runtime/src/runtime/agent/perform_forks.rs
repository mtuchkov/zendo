//! The questions of the core about the checkouts of the forks, answered from the disk and from git
//! (FORK-7, FORK-10, FORK-19, HISTORY-12): the runtime looks, the core decides.
use std::path::{Component, Path, PathBuf};

use crate::core::machine::codex_trust as core_codex_trust;
use crate::setup::answers::{Answers, CODEX_TRUST, FONT_RECIPE, fingerprint};
use crate::setup::fonts::recipe;
use crate::setup::{answers, codex_trust as setup_codex_trust};
use crate::text::session_ids as ids;
use std::process::Stdio;
use std::{fs, process};
use zendo_core::core::shared::agent::ForkCmd as Ask;
use zendo_core::core::shared::agent::ForkTold as Told;

/// The answer to `ask` in the repository `root`: the answer of the side chats only, which the
/// dispatch of `perform` gives to the agent group (ADR 0043, COMP-6). The type is the check: a
/// function of the side chats cannot answer with a message of the agent group; this does not
/// compile:
///
/// ```compile_fail,E0308
/// use zendo_core::core::agent;
/// use zendo_core::core::shared::agent::ForkTold as Told;
///
/// fn perform(ticket: u64) -> Told {
///     agent::Msg::from(Told::Failed { ticket })
/// }
/// ```
///
/// The same message is an answer of the agent group, and the answer of the side chats is the
/// answer of the side chats:
///
/// ```
/// use zendo_core::core::agent;
/// use zendo_core::core::shared::agent::ForkTold as Told;
///
/// fn agent_group(ticket: u64) -> agent::Msg {
///     agent::Msg::from(Told::Failed { ticket })
/// }
///
/// fn perform(ticket: u64) -> Told {
///     Told::Failed { ticket }
/// }
/// # let _ = (agent_group(1), perform(1));
/// ```
pub fn perform(ask: Ask, root: &Path) -> Told {
    match ask {
        Ask::Number {
            parent,
            start,
            ticket,
        } => {
            let free = |n: &usize| {
                !root
                    .join(".worktrees")
                    .join(ids::show(ids::fork(parent, *n)))
                    .exists()
            };
            Told::Number {
                n: (start..ids::FORKS).find(free),
                ticket,
            }
        }
        Ask::Dirty { dirs, ticket } => Told::Dirty {
            dirty: dirs.into_iter().find(|d| uncommitted(d)),
            ticket,
        },
        Ask::Edit(edit) => {
            let outside = edit.blind
                || resolved(&edit.tree).is_none_or(|tree| {
                    edit.paths
                        .iter()
                        .any(|p| resolved(p).is_none_or(|p| !p.starts_with(&tree)))
                });
            Told::Edit { edit, outside }
        }
    }
}

/// The answer to a question about the machine, from the disk (CODEXCLI-6, CODEXCLI-7, CMD-31,
/// CMD-32), in the answer of the questions only (ADR 0043, COMP-6); an answer of the user tells
/// nothing back. A trust or a working recipe that a check finds is the memory of a yes: a no from
/// before goes.
pub fn codex(ask: core_codex_trust::Cmd, locks: &Path) -> Option<core_codex_trust::Told> {
    use crate::core::machine::codex_trust::{Cmd as Ask, Told};
    let kept = |path: Option<PathBuf>| {
        path.map_or_else(Answers::none, |p| Answers::at(p, locks.to_path_buf()))
    };
    let told = match ask {
        Ask::Check {
            config,
            needs_home: true,
            ..
        } if !config.parent().is_some_and(Path::is_dir) => Told::NoCodex,
        Ask::Check {
            config,
            answers: path,
            ..
        } => checked(&config, kept(path)),
        Ask::Record {
            config,
            answers: path,
        } => recorded(locks, &config, kept(path)),
        Ask::Answered {
            answers: path,
            question,
            state,
            no,
        } => {
            answered(
                &Answers::at(path, locks.to_path_buf()),
                question,
                &state,
                no,
            );
            return None;
        }
        Ask::Recipe {
            answers: path,
            recipes,
            terminal,
        } => recipe_works(&recipes, terminal, kept(path)),
    };
    Some(told)
}

/// Whether the Codex config `config` trusts the hooks of zendo, and whether the user said no for
/// its state; a trust that the check finds is the memory of a yes (CODEXCLI-6, CMD-31).
fn checked(config: &Path, kept: Answers) -> core_codex_trust::Told {
    let text = fs::read_to_string(config).unwrap_or_default();
    let (trusted, state) = (
        setup_codex_trust::trusts(&text),
        setup_codex_trust::state(&text),
    );
    if trusted {
        let _ = kept.forget(CODEX_TRUST);
        let _ = kept.drop_retry(CODEX_TRUST);
    }
    core_codex_trust::Told::Checked {
        trusted,
        said_no: kept.said_no(CODEX_TRUST, &state),
        state,
    }
}

/// The record of the trust in the Codex config `config` (CODEXCLI-7). A yes that did not persist
/// comes again at the next start (CMD-33).
fn recorded(locks: &Path, config: &Path, kept: Answers) -> core_codex_trust::Told {
    let error = setup_codex_trust::record(locks, config)
        .err()
        .map(|e| e.to_string());
    let _ = if error.is_some() {
        kept.mark_retry(CODEX_TRUST)
    } else {
        kept.drop_retry(CODEX_TRUST)
    };
    core_codex_trust::Told::Recorded { error }
}

/// The answer of the user to `question` about `state`: a no is kept (CMD-32), and the mark of the
/// question goes (CMD-33).
fn answered(kept: &Answers, question: core_codex_trust::Question, state: &str, no: bool) {
    use crate::core::machine::codex_trust::Question;
    let (question, mark) = match question {
        Question::Trust => (CODEX_TRUST, CODEX_TRUST.to_string()),
        Question::Recipe(terminal) => (FONT_RECIPE, answers::recipe_mark(&terminal)),
    };
    if no {
        let _ = kept.remember(question, state, false);
    }
    let _ = kept.drop_retry(&mark);
}

/// Whether the font recipe of `terminal` in `recipes` works, and whether the user said no for it;
/// a recipe that works is the memory of a yes (CMD-32).
fn recipe_works(recipes: &Path, terminal: String, kept: Answers) -> core_codex_trust::Told {
    let state = fingerprint(&[&terminal]);
    let works = recipe::works(recipes, &terminal);
    if works {
        let _ = kept.forget(FONT_RECIPE);
        let _ = kept.drop_retry(&answers::recipe_mark(&terminal));
    }
    core_codex_trust::Told::Recipe {
        works,
        said_no: kept.said_no(FONT_RECIPE, &state),
        state,
        terminal,
    }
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
    let rest = path
        .strip_prefix(base)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    Some(
        rest.components()
            .fold(base.canonicalize().ok()?, |mut p, c| {
                match c {
                    Component::ParentDir => drop(p.pop()),
                    Component::CurDir => {}
                    c => p.push(c),
                }
                p
            }),
    )
}

#[cfg(test)]
#[path = "perform_forks_tests.rs"]
mod tests;
