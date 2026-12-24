//! The root of the core: the model of the whole demo and its one door `update` (MSG-2). It is the
//! parent of the components and the only code that names more than one of them. It takes a
//! message apart: the keys go to `keys`, the links between the components are in `links`
//! (COMP-7), the areas come from `layout`, and what the runtime writes to the disk is in `save`.

pub(super) mod keys;
mod layout;
mod links;
mod save;
/// A started model for the tests of the root.
#[cfg(test)]
mod test_model;
mod view;

pub use save::{Save, unsaved};
pub use view::view;

use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Size;

use super::board::{self, Board};
use super::conflict_dialog::{self, ConflictDialog};
use super::keymap::Keymap;
use super::status_bar::{self, StatusBar};
use super::store::{self, Store};

/// What the runtime reads before the first frame (CORE-6).
#[derive(Debug)]
pub struct Config {
    pub size: Size,
    pub keymap: Keymap,
    /// The name of the backup of the state file, for the texts on the screen.
    pub backup: String,
}

#[derive(Debug)]
pub struct Model {
    size: Size,
    keymap: Keymap,
    backup: String,
    board: Board,
    store: Store,
    status: StatusBar,
    /// In the order of opening; the last one is on top (OVERLAY-1).
    overlays: Vec<Overlay>,
}

/// An overlay owns its panel: the dialog exists exactly while it is open (MODEL-6).
#[derive(Debug)]
enum Overlay {
    Conflict(ConflictDialog),
}

/// Each event that can change the model (MSG-5): the input, and the messages of each component
/// with its address (COMP-5).
#[derive(Debug, PartialEq, Eq)]
pub enum Msg {
    Key(KeyEvent),
    Resize(Size),
    Board(board::Msg),
    Store(store::Msg),
    Status(status_bar::Msg),
    Dialog(conflict_dialog::Msg),
    Quit,
}

/// Each effect on the outer world (COMMAND-3): the commands of each component with its address.
/// The answer to a command of a component is a message of that component, in the same wrapper
/// (COMP-6).
#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    Board(board::Cmd),
    Store(store::Cmd),
    Status(status_bar::Cmd),
    Quit,
}

/// The sources of events that the core listens to now (SUB-1), each with the address of the
/// component that declares it (SUB-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sub {
    Store(store::Sub),
}

impl Msg {
    /// The type of the message, for the records of the time budget (BUDGET-3). A component names
    /// its own messages.
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Key(_) => "Key",
            Msg::Resize(_) => "Resize",
            Msg::Board(msg) => msg.kind(),
            Msg::Store(_) => "Store",
            Msg::Status(_) => "Status",
            Msg::Dialog(_) => "Dialog",
            Msg::Quit => "Quit",
        }
    }
}

/// The first model and the first commands. The saved state comes later, through a command, so
/// the first frame waits for nothing (CORE-7).
pub fn init(config: Config) -> (Model, Vec<Cmd>) {
    let Config {
        size,
        keymap,
        backup,
    } = config;
    let (store, read) = Store::init();
    let model = Model {
        size,
        keymap,
        backup,
        board: Board::default(),
        store,
        status: StatusBar::default(),
        overlays: Vec::new(),
    };
    (model, read.into_iter().map(Cmd::Store).collect())
}

/// The root gives each message to its component and does nothing more with it (COMP-5).
pub fn update(model: &mut Model, msg: Msg) -> Vec<Cmd> {
    match msg {
        Msg::Key(key) => keys::key(model, &key),
        Msg::Resize(size) => links::resize(model, size),
        Msg::Board(msg) => links::board(model, msg),
        Msg::Store(msg) => links::store(model, msg),
        Msg::Status(msg) => links::status(model, msg),
        Msg::Dialog(msg) => links::dialog(model, msg),
        Msg::Quit => vec![Cmd::Quit],
    }
}

pub fn subscriptions(model: &Model) -> Vec<Sub> {
    model
        .store
        .subscriptions()
        .into_iter()
        .map(Sub::Store)
        .collect()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
