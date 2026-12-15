//! The links between the components, which only their parent knows (COMP-3, COMP-7). Each
//! function gives one component a message. What the component reports back, as out-messages,
//! becomes a message of a different component here.

use ratatui::layout::Size;

use super::layout::layout;
use super::{Cmd, Model, Overlay};
use crate::tea_demo::core::board;
use crate::tea_demo::core::conflict_dialog::{self, Choice, ConflictDialog, Disk};
use crate::tea_demo::core::status_bar::{self, Notice};
use crate::tea_demo::core::store;

/// A new size can put a tile out of the field (TEA-10).
pub(super) fn resize(model: &mut Model, size: Size) -> Vec<Cmd> {
    model.size = size;
    board(model, board::Msg::Fit)
}

/// The store learns what the board did to the saved part of the model.
pub(super) fn board(model: &mut Model, msg: board::Msg) -> Vec<Cmd> {
    let (cmds, outs) = model.board.update(msg, layout(model).field());
    let mut cmds: Vec<Cmd> = cmds.into_iter().map(Cmd::Board).collect();
    for out in outs {
        let news = match out {
            board::Out::Changed => store::Msg::Touch,
            board::Out::SeedAsked => store::Msg::Unblock,
        };
        cmds.extend(store(model, news));
    }
    cmds
}

/// The store gets the parser of the board, so it can tell a state from a text that is not one,
/// and never learns what a state is.
pub(super) fn store(model: &mut Model, msg: store::Msg) -> Vec<Cmd> {
    let (cmds, outs) = model.store.update(msg, board::Saved::parse);
    let mut cmds: Vec<Cmd> = cmds.into_iter().map(Cmd::Store).collect();
    for out in outs {
        cmds.extend(store_fact(model, out));
    }
    cmds
}

pub(super) fn status(model: &mut Model, msg: status_bar::Msg) -> Vec<Cmd> {
    model
        .status
        .update(msg)
        .into_iter()
        .map(Cmd::Status)
        .collect()
}

/// The choice of the user goes to the store, which knows the two versions.
pub(super) fn dialog(model: &mut Model, msg: conflict_dialog::Msg) -> Vec<Cmd> {
    let Some(open) = open_dialog(model) else {
        return Vec::new();
    };
    let mut cmds = Vec::new();
    for out in open.update(msg) {
        let choice = match out {
            conflict_dialog::Out::Chose(Choice::KeepMine) => store::Msg::KeepMine,
            conflict_dialog::Out::Chose(Choice::TakeDisk) => store::Msg::TakeDisk,
        };
        cmds.extend(store(model, choice));
    }
    cmds
}

/// Who gets each fact about the file.
fn store_fact(model: &mut Model, out: store::Out<board::Saved>) -> Vec<Cmd> {
    use store::Out;
    match out {
        Out::Loaded { state, outside } => {
            let mut cmds = if outside {
                show(model, Notice::Reloaded)
            } else {
                Vec::new()
            };
            cmds.extend(board(model, board::Msg::Restore(state)));
            cmds
        }
        // A seed that the user did not ask for: it does not unblock a file that is not valid.
        Out::Missing => board(model, board::Msg::Reseed),
        Out::Invalid { error, again } => {
            let mut cmds = show(model, Notice::Invalid(error));
            if !again {
                cmds.extend(board(model, board::Msg::Reseed));
            }
            cmds
        }
        // No version to show: a seed that the user did not ask for, once. The line of the status
        // bar shows this failure as long as it lasts, so no notice covers it (WRITE-27).
        Out::Blocked { again: false } => board(model, board::Msg::Reseed),
        Out::Blocked { again: true } => Vec::new(),
        // WRITE-33: the board gets a seed to show, and nothing is written.
        Out::ReadFailed(error) => {
            let mut cmds = show(model, Notice::ReadFailed(error));
            cmds.extend(board(model, board::Msg::Reseed));
            cmds
        }
        Out::WriteFailed(error) => show(model, Notice::WriteFailed(error)),
        Out::WatchFailed(error) => show(model, Notice::WatchFailed(error)),
        Out::Conflict {
            mine_valid,
            disk_valid,
        } => conflict(model, mine_valid, disk(disk_valid)),
        Out::DiskChanged { disk_valid } => {
            dialog(model, conflict_dialog::Msg::DiskChanged(disk(disk_valid)))
        }
        Out::ResolveFailed(error) => dialog(model, conflict_dialog::Msg::Failed(error)),
        Out::ConflictEnded => {
            model
                .overlays
                .retain(|overlay| !matches!(overlay, Overlay::Conflict(_)));
            Vec::new()
        }
    }
}

/// A conflict opens the dialog. When "keep mine" met a file that changed again, the open dialog
/// offers that file and asks again.
fn conflict(model: &mut Model, mine_valid: bool, disk: Disk) -> Vec<Cmd> {
    if open_dialog(model).is_none() {
        model
            .overlays
            .push(Overlay::Conflict(ConflictDialog::new(mine_valid, disk)));
        return Vec::new();
    }
    let again = "the state file changed again; choose once more".to_owned();
    let mut cmds = dialog(model, conflict_dialog::Msg::DiskChanged(disk));
    cmds.extend(dialog(model, conflict_dialog::Msg::Failed(again)));
    cmds
}

/// The dialog of the conflict, where it is in the stack: no link relies on an order of the
/// overlays (OVERLAY-5).
fn open_dialog(model: &mut Model) -> Option<&mut ConflictDialog> {
    model
        .overlays
        .iter_mut()
        .map(|Overlay::Conflict(dialog)| dialog)
        .next_back()
}

/// The version from outside as the dialog names it; the store says `None` for a file that is gone.
fn disk(valid: Option<bool>) -> Disk {
    match valid {
        Some(true) => Disk::Valid,
        Some(false) => Disk::NotValid,
        None => Disk::Gone,
    }
}

fn show(model: &mut Model, notice: Notice) -> Vec<Cmd> {
    status(model, status_bar::Msg::Show(notice))
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
