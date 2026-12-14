//! The messages of the docs group whose outs the caller reads: the library and the writes.
use super::{App, Commands};

/// A message of the docs group: the commands that it asks for go to the runtime, those of the
/// library after the commands of the root but the ones that go with them; its other outs come back
/// to the caller.
pub(crate) fn docs_update(
    app: &mut App,
    cmds: &mut Commands,
    msg: crate::core::docs::Msg,
) -> Vec<crate::core::docs::Out> {
    let outs = app.docs.update(msg, app.now);
    let asks = |o: &crate::core::docs::Out| {
        matches!(
            o,
            crate::core::docs::Out::Cmd(_)
                | crate::core::docs::Out::Do(crate::core::docs::Cmd::Library(_))
        )
    };
    let (asks, outs): (Vec<_>, Vec<_>) = outs.into_iter().partition(asks);
    let said = |out| crate::core::app::files_apply::docs_said(app, cmds, out);
    asks.into_iter().for_each(said);
    outs
}
