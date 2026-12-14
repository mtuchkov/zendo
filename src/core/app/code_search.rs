//! The searches of code in the find panel (docs/zendo/panes/code-search.md, ADR 0037): the places
//! of a search of code show in the Symbols tab of the find panel (NAV-6, NAV-29); `code.symbols`
//! opens the tab with a query, whose symbols the server of the document gives as the user types:
//! each change of the query or of `[deps]` asks again, and the request that waits is cancelled,
//! so a late answer shows nothing (TICKET-6, NAV-37). `enter` opens a place as a move of the
//! history (NAV-36), and the place of a call keeps its function for the next level (NAV-33).
use super::*;
use crate::core::lsp::{Other, Want};
use crate::lsp::client::{Answer, Kind, Place as Found, Symbol};

/// The places of an answer of the kind `kind` about the name `name` show in the Symbols tab of the
/// find panel (NAV-6, NAV-29).
pub(crate) fn show(app: &mut App, cmds: &mut Commands, kind: Kind, name: &str, rows: Vec<Symbol>) {
    let Some(from) = app.docs.files().current().cloned() else {
        return;
    };
    crate::core::app::find::open_find_with(
        app,
        cmds,
        Some((Some(title(kind, name)), rows, from, app.state.session)),
    );
}

/// What the query line of the tab names: what code asked, about which name (NAV-29).
pub fn title(kind: Kind, name: &str) -> String {
    let what = match kind {
        Kind::Definition => "definitions",
        Kind::TypeDefinition => "type definitions",
        Kind::Implementation => "implementations",
        Kind::References => "uses",
        Kind::Callers => "callers",
        Kind::Callees => "callees",
        Kind::Hover | Kind::Highlights => "places",
    };
    format!("{what} of {name}")
}

/// A place that the server gave with no symbol, as a use: the row shows the name and the text of
/// its line, which the protocol gives in place of a container (NAV-29).
pub(crate) fn use_of(name: &str, place: Found) -> Symbol {
    Symbol {
        kind: '·',
        name: name.to_string(),
        container: place.text.trim().to_string(),
        place,
        item: None,
    }
}

/// `code.symbols`: the find panel in its Symbols tab, whose query line takes the query (NAV-29).
pub(crate) fn open_query(app: &mut App, cmds: &mut Commands) {
    let Some(from) = app.docs.files().current().cloned() else {
        return;
    };
    crate::core::app::find::open_find_with(
        app,
        cmds,
        Some((None, Vec::new(), from, app.state.session)),
    );
}

/// The tab asks for the symbols of the project for `query`, with the dependencies where `deps`,
/// from the server of `from`: the request takes the place of the one that waits; an empty query,
/// or no server, asks nothing and shows no row.
pub(crate) fn ask(
    app: &mut App,
    cmds: &mut Commands,
    (query, deps, from): (String, bool, std::path::PathBuf),
) {
    let other = Other::Symbols {
        query: query.clone(),
        deps,
    };
    if query.is_empty() || crate::core::app::lsp::other(app, cmds, from, other).is_none() {
        crate::core::app::lsp::cancel(app, cmds, Want::Symbols);
        crate::core::app::find::symbols_came(app, cmds, Vec::new());
    }
}

/// The symbols of the project came for the latest query: the tab shows them while the panel is
/// open; an error of the server is said in the flash line.
pub(crate) fn answered(app: &mut App, cmds: &mut Commands, answer: Answer) {
    let rows = match answer {
        Answer::Symbols(rows) => rows,
        Answer::Failed(why) => {
            crate::core::app::info::flash(
                app,
                format!("the language server could not answer: {why}"),
            );
            Vec::new()
        }
        _ => Vec::new(),
    };
    if app.overlays.has(Overlay::Find) {
        crate::core::app::find::symbols_came(app, cmds, rows);
    }
}

/// `enter` on the row `i` of the tab: the panel closes, and the place opens as a move of the
/// history (NAV-29, NAV-36).
pub(crate) fn open_row(app: &mut App, cmds: &mut Commands, i: usize) {
    let Some(row) = app
        .docs
        .find()
        .symbols()
        .and_then(|s| s.rows().get(i))
        .cloned()
    else {
        return;
    };
    crate::core::app::find::close_find(app, cmds);
    app.focus = Focus::Note;
    crate::core::app::code_nav::open_symbol(app, cmds, row);
}

/// Each step: the find panel that code opened closes when the user went to another agent session:
/// its places are of the checkout of the session that it came from (NAV-7).
pub(crate) fn follow(app: &mut App, cmds: &mut Commands) {
    let left = app
        .docs
        .find()
        .symbols()
        .is_some_and(|tab| tab.session() != app.state.session);
    if left && app.overlays.has(Overlay::Find) {
        // The focus and the full screen of the session before do not come back in this one.
        app.find_back = Some((app.focus, app.agent.cli().view()));
        crate::core::app::find::close_find(app, cmds);
    }
}

/// While the server of the file that opened the Symbols tab is in its first indexing, its name:
/// the list of the tab says so (NAV-35); a later check of the server shows nothing (NAV-40).
/// Without a tab, the server of the active checkout.
pub fn indexing(app: &App) -> Option<String> {
    let tab = app.docs.find().symbols();
    crate::core::app::lsp::indexing(app, tab.map(|tab| tab.from()))
}

#[cfg(test)]
#[path = "code_search_tests.rs"]
mod tests;
