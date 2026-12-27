//! The messages of the find panel as the navigation group takes them, built here for the
//! constructors of the docs group, so that the docs group names no message of a child of the
//! navigation group (COMP-2, COMP-5). Each one is written by hand: the search of the code sees a
//! function as an item, not one that a macro writes.
use crate::core::docs::navigation::Msg;
use crate::core::docs::navigation::find;
use crate::core::docs::navigation::find::FromCode;
use crate::core::shared::agent_env::Sources;
use crate::core::shared::find_rules::FindRules;
use crate::core::shared::lsp::client::Symbol;
use std::path::PathBuf;

impl Msg {
    /// The panel opens with the query `seed`, the ID forms `patterns` (none: the default form),
    /// the folders `roots` to walk with the notes folders, the folder of the syntax plugins
    /// `plugins`, and the config file and the profile of the settings (FIND-1, FIND-34, FIND-35,
    /// FIND-39, FIND-57); from code, in its Symbols tab: the places that code found under their
    /// title, or with no title the symbols of the project for the query, from the document and
    /// the agent session where code opened it (NAV-29).
    pub(in crate::core::docs) fn find_open(
        seed: String,
        patterns: Vec<regex::Regex>,
        roots: (Vec<PathBuf>, Vec<PathBuf>),
        plugins: PathBuf,
        settings: (PathBuf, Sources),
        code: Option<Box<FromCode>>,
    ) -> Msg {
        Msg::Find(find::Msg::Open {
            seed,
            patterns,
            roots,
            plugins,
            settings,
            code,
        })
    }

    /// `esc`: the panel closes.
    pub(in crate::core::docs) fn find_close() -> Msg {
        Msg::Find(find::Msg::Close)
    }

    /// The next or the previous mode; the query stays (FIND-21, FIND-24).
    pub(in crate::core::docs) fn find_mode(back: bool) -> Msg {
        Msg::Find(find::Msg::Mode { back })
    }

    /// The next or the previous row.
    pub(in crate::core::docs) fn find_move(down: bool) -> Msg {
        Msg::Find(find::Msg::Move { down })
    }

    /// The selection moves by this many rows, within the list: the wheel, a click.
    pub(in crate::core::docs) fn find_step(by: isize) -> Msg {
        Msg::Find(find::Msg::Step(by))
    }

    /// `PageUp` or `PageDown`: the selection moves by a page of the `rows` that the list shows
    /// (FIND-80).
    pub(in crate::core::docs) fn find_page(down: bool, rows: usize) -> Msg {
        Msg::Find(find::Msg::Page { down, rows })
    }

    /// The symbols of the project that the server gave for the latest query (NAV-29).
    pub(in crate::core::docs) fn find_symbols(symbol: Vec<Symbol>) -> Msg {
        Msg::Find(find::Msg::Symbols(symbol))
    }

    /// `[deps]`: the symbols of the dependencies on or off (NAV-37).
    pub(in crate::core::docs) fn find_deps() -> Msg {
        Msg::Find(find::Msg::Deps)
    }

    /// `[.*]`: the regular expression on or off (FIND-44).
    pub(in crate::core::docs) fn find_regex() -> Msg {
        Msg::Find(find::Msg::Regex)
    }

    /// The order button or `list.sort`: the other order (FIND-59).
    pub(in crate::core::docs) fn find_sort() -> Msg {
        Msg::Find(find::Msg::Sort)
    }

    /// `list.open`: the selected row opens: a file, a place of code, the row that searches more,
    /// or after `?` in Notes the question to the agent (FIND-11, FIND-41, FIND-64, NAV-29).
    pub(in crate::core::docs) fn find_enter() -> Msg {
        Msg::Find(find::Msg::Enter)
    }

    /// A click on the row `0`: it is selected and opens, as with `list.open` (FIND-78).
    pub(in crate::core::docs) fn find_pick(n: usize) -> Msg {
        Msg::Find(find::Msg::Pick(n))
    }

    /// A key in the query line, with the edge of the line that its action of `[textbox]` goes to,
    /// if any: the line of the places that code found takes no text, and its edges go to the first
    /// and the last row (NAV-29).
    pub(in crate::core::docs) fn find_line_key(edge: Option<bool>) -> Msg {
        Msg::Find(find::Msg::LineKey { edge })
    }

    /// The active agent session is `0` now: a Symbols tab of another session leaves (NAV-7).
    pub(in crate::core::docs) fn find_session(n: usize) -> Msg {
        Msg::Find(find::Msg::Session(n))
    }

    /// The query changed: the search runs again (FIND-37).
    pub(in crate::core::docs) fn find_run() -> Msg {
        Msg::Find(find::Msg::Run)
    }

    /// The note pane shows `path` now (FIND-6); at the start, the open document counts as seen.
    pub(in crate::core::docs) fn find_seen(path: PathBuf) -> Msg {
        Msg::Find(find::Msg::Seen(path))
    }

    /// The message `Started` of the find.
    pub(in crate::core::docs) fn find_started(path: Option<PathBuf>) -> Msg {
        Msg::Find(find::Msg::Started(path))
    }

    /// The rules of `[find]` of the start, until a walk reads them again (FIND-52, FIND-57).
    pub(in crate::core::docs) fn find_rules(find_rules: Box<FindRules>) -> Msg {
        Msg::Find(find::Msg::Rules(find_rules))
    }

    /// Make the lists of the query again, from the recent files, each with when the user opened it
    /// and whether it is there; the recent files whose last place is below `places` sort first by
    /// their place; the documents of the library with their titles, and the open document
    /// (FIND-2, FIND-4, FIND-7, FIND-61).
    pub(in crate::core::docs) fn find_list(
        recent: Vec<(PathBuf, chrono::DateTime<chrono::Local>, bool)>,
        notes: Vec<(PathBuf, String)>,
        open: Option<PathBuf>,
        places: usize,
    ) -> Msg {
        Msg::Find(find::Msg::List {
            recent,
            notes,
            open,
            places,
        })
    }

    /// The preview has this width and height on the screen: a preview of another width, or of
    /// a lower screen, is asked for again.
    pub(in crate::core::docs) fn find_fit(width: usize, height: usize) -> Msg {
        Msg::Find(find::Msg::Fit { width, height })
    }
}
