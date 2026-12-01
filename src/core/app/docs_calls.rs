//! The messages of the docs group whose outs the caller reads: the library and the writes.
use super::*;

/// A message of the docs group: the commands that it asks for go after those of the root, in
/// the part of the library; its other outs come back to the caller.
pub(crate) fn docs_update(app: &mut App, cmds: &mut Commands, msg: crate::core::docs::Msg) -> Vec<crate::core::docs::Out> {
    let outs = app.docs.update(msg);
    let (asks, outs): (Vec<_>, Vec<_>) = outs.into_iter().partition(|o| matches!(o, crate::core::docs::Out::Cmd(_)));
    cmds.files.extend(asks.into_iter().filter_map(|o| if let crate::core::docs::Out::Cmd(c) = o { Some(c) } else { None }));
    outs
}

/// A message of the library; its outs come back to the caller.
pub(crate) fn files(app: &mut App, cmds: &mut Commands, msg: crate::core::app::FilesMsg) -> Vec<Effect> {
    let outs = docs_update(app, cmds, crate::core::docs::Msg::Files(msg));
    outs.into_iter().filter_map(|o| if let crate::core::docs::Out::Files(e) = o { Some(e) } else { None }).collect()
}

/// The number of the next look at the disk.
pub(super) fn look_number(app: &mut App, cmds: &mut Commands) -> u64 {
    let number = files(app, cmds, crate::core::app::FilesMsg::NextLook).into_iter().find_map(|e| if let Effect::Look(n) = e { Some(n) } else { None });
    number.expect("the library gives the number of each look")
}

/// A message of the writes; their outs come back to the caller.
pub(crate) fn writes(app: &mut App, cmds: &mut Commands, msg: crate::core::app::WritesMsg) -> Vec<crate::core::app::WritesOut> {
    let outs = crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Writes(msg));
    outs.into_iter().filter_map(|o| if let crate::core::docs::Out::Writes(w) = o { Some(w) } else { None }).collect()
}
