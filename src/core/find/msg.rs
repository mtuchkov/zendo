//! The messages of the find panel and its `update` (COMP-1, COMP-5): the keys and the answers of
//! the runtime change the panel, and what it asks goes to its parent as an `Out` (COMP-3).
use super::symbols::Msg as SymbolsMsg;
use super::{Cmd, Find, FindItem, FindMode};
use crate::core::shared::Ticket;
use crate::core::shared::agent_env::Sources;
use crate::core::shared::find_grep;
use crate::core::shared::find_rules::FindRules;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::note::Note;
use crate::text::field::Typed;
use crate::text::markdown;
use ratatui::crossterm::event::KeyEvent;
use std::path::PathBuf;

/// What code found, for the Symbols tab: the title and the places, or with no title the symbols of
/// the project for the query, from the document and the agent session where code opened the panel
/// (NAV-29).
pub type FromCode = (Option<String>, Vec<Symbol>, PathBuf, usize);

/// A message of the find panel.
#[derive(Debug)]
pub enum Msg {
    /// The panel opens with the query `seed`, the ID forms `patterns` (none: the default form),
    /// the folders `roots` to walk with the notes folders, the folder of the syntax plugins
    /// `plugins`, and the config file and the profile of the settings (FIND-1, FIND-34, FIND-35,
    /// FIND-39, FIND-57); from code, in its Symbols tab: the places that code found under their
    /// title, or with no title the symbols of the project for the query, from the document and
    /// the agent session where code opened it (NAV-29).
    Open {
        seed: String,
        patterns: Vec<regex::Regex>,
        roots: (Vec<PathBuf>, Vec<PathBuf>),
        plugins: PathBuf,
        settings: (PathBuf, Sources),
        code: Option<Box<FromCode>>,
    },
    /// The user opens the panel, as `alt-/` opens it: the parent gives it the query and its
    /// folders with `Open` (FIND-1). A step of a test with no key (decision D3 of #188).
    Show,
    /// `esc`: the panel closes.
    Close,
    /// The next or the previous mode; the query stays (FIND-21, FIND-24).
    Mode {
        back: bool,
    },
    /// The next or the previous row.
    Move {
        down: bool,
    },
    /// The selection moves by this many rows, within the list: the wheel, a click.
    Step(isize),
    /// `PageUp` or `PageDown`: the selection moves by a page of the `rows` that the list shows
    /// (FIND-80).
    Page {
        down: bool,
        rows: usize,
    },
    /// The symbols of the project that the server gave for the latest query (NAV-29).
    Symbols(Vec<Symbol>),
    /// `[deps]`: the symbols of the dependencies on or off (NAV-37).
    Deps,
    /// `[.*]`: the regular expression on or off (FIND-44).
    Regex,
    /// The order button or `list.sort`: the other order (FIND-59).
    Sort,
    /// `list.open`: the selected row opens: a file, a place of code, the row that searches more,
    /// or after `?` in Notes the question to the agent (FIND-11, FIND-41, FIND-64, NAV-29).
    Enter,
    /// A click on the row `0`: it is selected and opens, as with `list.open` (FIND-78).
    Pick(usize),
    /// A key in the query line, with the edge of the line that its action of `[textbox]` goes to,
    /// if any: the line of the places that code found takes no text, and its edges go to the first
    /// and the last row (NAV-29).
    LineKey {
        edge: Option<bool>,
    },
    /// The active agent session is `0` now: a Symbols tab of another session leaves (NAV-7).
    Session(usize),
    /// The query changed: the search runs again (FIND-37).
    Run,
    /// The note pane shows `path` now (FIND-6); at the start, the open document counts as seen.
    Seen(PathBuf),
    Started(Option<PathBuf>),
    /// The rules of `[find]` of the start, until a walk reads them again (FIND-52, FIND-57).
    Rules(Box<FindRules>),
    /// What the runtime tells the panel (COMP-6).
    News(News),
    /// Make the lists of the query again, from the recent files, each with when the user opened it
    /// and whether it is there; the recent files whose last place is below `places` sort first by
    /// their place; the documents of the library with their titles, and the open document
    /// (FIND-2, FIND-4, FIND-7, FIND-61).
    List {
        recent: Vec<(PathBuf, chrono::DateTime<chrono::Local>, bool)>,
        notes: Vec<(PathBuf, String)>,
        open: Option<PathBuf>,
        places: usize,
    },
    /// The lists of the query, made by the panel: the counts of every mode, the modes that a limit
    /// cut, the rows of this one, the files whose titles the rows lack, and the file of the last row,
    /// also of a row that waits for its title.
    Listed {
        counts: [usize; 4],
        cut: [bool; 4],
        items: Vec<FindItem>,
        wanted: Vec<PathBuf>,
        last: Option<PathBuf>,
    },
    /// The preview has this width and height on the screen: a preview of another width, or of
    /// a lower screen, is asked for again.
    Fit {
        width: usize,
        height: usize,
    },
    /// A key in the query, with its action of `[textbox]`, or none for typing (TEXT-1).
    Key {
        act: Option<&'static str>,
        key: KeyEvent,
    },
    /// A paste into the query (TEXT-3).
    Paste(String),
}

/// What the runtime tells the find panel: the root gives it on through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the worker sent: the files of the walk, or the matches of a query (FIND-36).
    Found(find_grep::Out),
    /// The titles and the text test of files came.
    Titles(Vec<(PathBuf, String, bool)>),
    /// The file of a preview came, with the blocks of its body.
    Preview {
        ticket: Ticket,
        note: Option<Box<Note>>,
        kept: Option<Box<markdown::Kept>>,
    },
}

/// What the find panel tells its parent.
#[derive(Clone, Debug)]
pub enum Out {
    /// A command for the runtime: for the worker, a read of the titles of files, or the read of
    /// the file of the preview with the rows of a screen around the line of the match.
    Do(Cmd),
    /// Make the list of the mode again.
    List,
    /// The screen under the panel comes back (FIND-12).
    Back,
    /// The read of the preview with this ticket is old: a newer one replaced it, or the panel
    /// closed (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// `path` is the most recent file (FIND-4).
    Recent(PathBuf),
    /// What a key did in the query.
    Typed(Typed),
    /// Ask the server of `from` for the symbols of the project for `query`, with the dependencies
    /// where `deps`; an empty query asks nothing (NAV-29, NAV-37).
    Symbols {
        query: String,
        deps: bool,
        from: PathBuf,
    },
    /// Ask the agent the question `0` about all notes (FIND-41).
    Ask(String),
    /// Open the file `path` in the note pane, at the line of its match (FIND-11).
    Open { path: PathBuf, line: Option<usize> },
    /// Open the place of the symbol (NAV-29, NAV-36).
    OpenSymbol(Symbol),
    /// The query line took the key: it names what code found and takes no text (NAV-29).
    Took,
    /// Code opened the panel in another agent session than the active one (NAV-7).
    Left,
    /// Open the panel, as `alt-/` opens it (FIND-1).
    Show,
}

impl Find {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Open {
                seed,
                patterns,
                roots,
                plugins,
                settings,
                code,
            } => self.open((&seed, patterns), (roots, plugins, settings), code),
            Msg::List {
                recent,
                notes,
                open,
                places,
            } => self.list(super::list::Library {
                recent,
                notes,
                open,
                places,
            }),
            Msg::Show => vec![Out::Show],
            Msg::Close => self.close(),
            Msg::Mode { back } => self.next_mode(back),
            Msg::Move { down } => self.step(if down { 1 } else { -1 }),
            Msg::Step(by) => self.step(by),
            Msg::Page { down, rows } => self.step(self.page(down, rows)),
            Msg::Symbols(rows) => {
                self.tab(SymbolsMsg::Came(rows));
                vec![Out::List]
            }
            // `[deps]` stands only in the Symbols tab (NAV-37).
            Msg::Deps if self.mode == FindMode::Symbols => {
                self.tab(SymbolsMsg::Deps).into_iter().collect()
            }
            Msg::Deps => Vec::new(),
            Msg::Regex => {
                self.regex = !self.regex;
                self.run()
            }
            // The Symbols tab has no order: the key changes nothing there (NAV-30).
            Msg::Sort if self.mode == FindMode::Symbols => Vec::new(),
            Msg::Sort => self.sort(self.order.other()),
            Msg::Enter => self.enter(),
            Msg::Pick(row) => self.pick(row),
            Msg::LineKey { edge } => self.line_key(edge),
            Msg::Session(session) => self.left(session),
            Msg::Run => self.run(),
            Msg::Seen(path) => self.seen(path),
            Msg::Rules(rules) => {
                self.rules = *rules;
                Vec::new()
            }
            Msg::Started(seen) => {
                self.seen = seen;
                Vec::new()
            }
            Msg::News(news) => self.news(news),
            Msg::Listed {
                counts,
                cut,
                items,
                wanted,
                last,
            } => self.listed((counts, cut), items, (wanted, last)),
            Msg::Fit { width, height } => self.fit(width, height),
            Msg::Key { act, key } => vec![Out::Typed(self.query.key(act, &key))],
            Msg::Paste(text) => self.paste(&text),
        }
    }

    /// The note pane shows `path` now: it is the most recent file, once (FIND-4, FIND-6).
    fn seen(&mut self, path: PathBuf) -> Vec<Out> {
        if self.seen.as_ref() == Some(&path) {
            return Vec::new();
        }
        self.seen = Some(path.clone());
        vec![Out::Recent(path)]
    }

    /// A paste into the query (TEXT-3).
    fn paste(&mut self, text: &str) -> Vec<Out> {
        vec![Out::Typed(self.query.paste(text))]
    }

    /// What the runtime told: the answers of the worker and the titles change the list only while
    /// the panel is open; a preview counts only for the latest read (TICKET-1).
    fn news(&mut self, news: News) -> Vec<Out> {
        match news {
            News::Found(out) => self.found(out, self.open),
            News::Titles(metas) => {
                self.meta.extend(
                    metas
                        .into_iter()
                        .map(|(path, title, text)| (path, (title, text))),
                );
                self.open.then_some(Out::List).into_iter().collect()
            }
            News::Preview { ticket, note, kept } => {
                if self.preview.resolve(ticket, note.map(|note| *note)) {
                    self.rows = kept;
                }
                Vec::new()
            }
        }
    }
}
