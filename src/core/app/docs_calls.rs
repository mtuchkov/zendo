//! The messages of the docs group whose outs the caller reads: the library and the writes.
use super::*;

/// A message of the library; its outs come back to the caller.
pub(crate) fn files(app: &mut App, msg: crate::app::FilesMsg) -> Vec<Effect> {
    let outs = app.docs.update(crate::core::docs::Msg::Files(msg));
    outs.into_iter().filter_map(|o| if let crate::core::docs::Out::Files(e) = o { Some(e) } else { None }).collect()
}

/// The number of the next look at the disk.
pub(super) fn look_number(app: &mut App) -> u64 {
    let number = files(app, crate::app::FilesMsg::NextLook).into_iter().find_map(|e| if let Effect::Look(n) = e { Some(n) } else { None });
    number.expect("the library gives the number of each look")
}

/// A message of the writes; their outs come back to the caller.
pub(crate) fn writes(app: &mut App, msg: crate::app::WritesMsg) -> Vec<crate::app::WritesOut> {
    let outs = app.docs.update(crate::core::docs::Msg::Writes(msg));
    outs.into_iter().filter_map(|o| if let crate::core::docs::Out::Writes(w) = o { Some(w) } else { None }).collect()
}
