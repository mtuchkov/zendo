//! The answer of a request of navigation with places: a place opens, more places show in the
//! Symbols tab of the find panel, and no place is said in the flash line (NAV-6, NAV-8, NAV-29).
use super::{open, search};
use crate::core::app::codenav::code_msg;
use crate::core::app::{App, Commands, Overlay, info};
use crate::core::codenav::Msg;
use crate::core::shared::lsp::client::{Answer, Kind, Symbol};

/// The answer of the request of navigation of the kind `kind` about `name` came where the user
/// asked it. A place opens; more places show in the Symbols tab of the find panel (NAV-6, NAV-29);
/// no place, or an error of the server, is said in the flash line (NAV-8). An answer that comes
/// while the find panel is open is dropped quietly.
pub(in crate::core) fn places(
    app: &mut App,
    cmds: &mut Commands,
    kind: Kind,
    name: &str,
    answer: Answer,
) {
    if app.overlays.has(Overlay::Find) {
        return;
    }
    let rows = match answer {
        Answer::Places(places) => places
            .into_iter()
            .map(|place| search::use_of(name, place))
            .collect(),
        Answer::Symbols(rows) => rows,
        Answer::Failed(why) => {
            return info::flash(app, format!("the language server could not answer: {why}"));
        }
        _ => return,
    };
    match <[Symbol; 1]>::try_from(rows) {
        Ok([row]) => open_symbol(app, cmds, row),
        Err(rows) if rows.is_empty() => info::flash(app, no_place(kind)),
        Err(rows) => search::show(app, cmds, kind, name, rows),
    }
}

/// What the flash line says when the server knows no place (NAV-8).
pub(super) fn no_place(kind: Kind) -> String {
    let what = match kind {
        Kind::Definition => "definition",
        Kind::TypeDefinition => "type definition",
        Kind::Implementation => "implementation",
        Kind::References => "use",
        Kind::Hover => "hover",
        Kind::Highlights => "occurrence",
        Kind::Callers => "caller",
        Kind::Callees => "callee",
    };
    format!("the language server knows no {what} of the name under the cursor")
}

/// A symbol, a caller or a callee opens at its place, as a move of the history (NAV-36); the place
/// of a call keeps its function, so that the next level of the calls starts there (NAV-33).
pub(in crate::core) fn open_symbol(app: &mut App, cmds: &mut Commands, row: Symbol) {
    open(app, cmds, row.place.clone());
    code_msg(app, cmds, Msg::landed(row));
}
