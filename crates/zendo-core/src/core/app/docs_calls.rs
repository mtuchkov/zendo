//! The messages of the docs group whose outs the caller reads: the library and the writes.
use super::{App, Commands};
use crate::core::app::files_apply;
use crate::core::app::shown;
use crate::core::docs;

/// A message of the docs group: the commands that it asks for go to the runtime, those of the
/// library after the commands of the root but the ones that go with them; its other outs come back
/// to the caller.
pub(in crate::core) fn docs_update(
    app: &mut App,
    cmds: &mut Commands,
    msg: docs::Msg,
) -> Vec<docs::Out> {
    let outs = shown::docs(app, msg);
    let asks = |o: &docs::Out| {
        matches!(
            o,
            docs::Out::HeldWrite(_)
                | docs::Out::Move(_)
                | docs::Out::Cancel { .. }
                | docs::Out::Do(docs::Cmd::Library(_))
        )
    };
    let (asks, outs): (Vec<_>, Vec<_>) = outs.into_iter().partition(asks);
    let said = |out| files_apply::docs_said(app, cmds, out);
    asks.into_iter().for_each(said);
    outs
}
