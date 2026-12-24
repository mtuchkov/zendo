//! The questions of the forks about their checkouts, for the runtime, and its answers (FORK-7,
//! FORK-10, FORK-19, HISTORY-12): the runtime looks at the disk and at git. The side chats decide
//! what the answer about an edit of a fork does; the parent goes on with the action that waits for
//! each other answer, by the ticket of its question (TICKET-1).
use super::{FORK_ASK, Out, fork_tree};
use crate::core::shared::agent::{self, DiffView};
use std::path::PathBuf;

/// A question about the checkouts of the forks, for the runtime.
#[derive(Clone, Debug)]
pub enum Cmd {
    /// The first number from `start` up whose worktree `.worktrees/<parent>-<n>` is not there,
    /// for a new fork of agent session `parent` (FORK-7).
    Number {
        parent: usize,
        start: usize,
        ticket: u64,
    },
    /// Which of the checkouts `dirs` has changes that are not committed (FORK-19, HISTORY-12).
    Dirty { dirs: Vec<PathBuf>, ticket: u64 },
    /// Whether an edit of a fork stays in its worktree (FORK-10).
    Edit(Box<ForkEdit>),
}

/// The answer of the runtime to a `Cmd`, which the root and the agent group give down to the side
/// chats (COMP-6).
#[derive(Clone, Debug)]
pub enum Told {
    /// The number of the fork; none when no number is left.
    Number { n: Option<usize>, ticket: u64 },
    /// The first checkout that has changes that are not committed; none: no checkout has them.
    Dirty { dirty: Option<PathBuf>, ticket: u64 },
    /// The edit goes outside the worktree of the fork, or it cannot be told.
    Edit { edit: Box<ForkEdit>, outside: bool },
    /// The question `ticket` failed, and has no answer (FAIL-1).
    Failed { ticket: u64 },
}

/// A permission request of the agent of a fork, and the paths that it changes.
#[derive(Clone, Debug)]
pub struct ForkEdit {
    pub key: String,
    pub request: u64,
    pub title: String,
    pub choices: Vec<agent::Choice>,
    /// The worktree of the fork.
    pub tree: PathBuf,
    /// The files of the edit, as the agent names them.
    pub paths: Vec<PathBuf>,
    /// An edit that names no file: it may go anywhere.
    pub blind: bool,
}

/// The payload of `Msg::Permission`: a permission request of the agent of the fork `id`, as the
/// agent told it, and the root of the repository. It is plain data that the agent group sends and
/// the side chats turn into a `ForkEdit`.
#[derive(Clone, Debug)]
pub struct Permission {
    pub id: usize,
    pub root: PathBuf,
    pub key: String,
    pub request: u64,
    pub title: String,
    pub kind: String,
    pub diffs: Vec<DiffView>,
    pub choices: Vec<agent::Choice>,
}

/// The edit of the fork `id` that a permission request asks for: its files from the root of the
/// repository and its worktree; an edit that shows no file may go anywhere (FORK-10).
pub(super) fn edit_of(p: Permission) -> Box<ForkEdit> {
    let root = p.root.as_path();
    let blind = p.diffs.is_empty() && matches!(p.kind.as_str(), "edit" | "delete" | "move");
    Box::new(ForkEdit {
        key: p.key,
        request: p.request,
        title: p.title,
        choices: p.choices,
        tree: fork_tree(root, p.id),
        paths: p.diffs.into_iter().map(|d| root.join(d.path)).collect(),
        blind,
    })
}

/// What the answer `told` tells the parent.
pub(super) fn told(told: Told) -> Out {
    match told {
        Told::Number { n, ticket } => Out::Number { n, ticket },
        Told::Dirty { dirty, ticket } => Out::Dirty { dirty, ticket },
        Told::Edit { edit, outside } => edit_told(*edit, outside),
        Told::Failed { ticket } => Out::Failed { ticket },
    }
}

/// An edit inside the worktree of the fork goes with the choice that allows it once, else with
/// one that allows it; the user answers each other edit (FORK-10, ASK-1, ASK-2).
fn edit_told(edit: ForkEdit, outside: bool) -> Out {
    let ForkEdit {
        key,
        request,
        title,
        choices,
        ..
    } = edit;
    if outside {
        let choices = choices.into_iter().map(|c| (c.id, c.name)).collect();
        return Out::Outside {
            key,
            request: FORK_ASK + request,
            title,
            choices,
        };
    }
    let once = choices.iter().find(|c| c.allow && !c.always);
    let allow = once.or_else(|| choices.iter().find(|c| c.allow));
    Out::Allow {
        request,
        option: allow.map(|c| c.id.clone()),
    }
}
