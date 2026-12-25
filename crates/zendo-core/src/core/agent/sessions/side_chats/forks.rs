//! The questions of the forks about their checkouts, for the runtime, and its answers (FORK-7,
//! FORK-10, FORK-19, HISTORY-12): the runtime looks at the disk and at git. The side chats decide
//! what the answer about an edit of a fork does; the parent goes on with the action that waits for
//! each other answer, by the ticket of its question (TICKET-1).
use super::{FORK_ASK, Out, fork_tree};
pub use crate::core::shared::agent::{
    ForkCmd as Cmd, ForkEdit, ForkPermission as Permission, ForkTold as Told,
};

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
