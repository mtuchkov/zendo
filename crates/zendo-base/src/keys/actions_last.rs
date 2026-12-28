//! The actions of the panes that the help shows last: the search box, the find panel and the
//! filter of the tree, the theme list, the question of a file, the date, the chip, the tip, the
//! tools, and code (`actions.rs`).
use super::super::{Action, Group, Pane};
use super::a;
use Group::{App, Editing, Features, Navigation, View};
use Pane::{Chip, Code, Date, List, Question, Theme, Tip, Tools};

/// The actions of the last panes, by pane and group, in the order of the help.
pub(super) const LAST: &[Action] = &[
    // the search box, the find panel and the file name filter of the tree (PANES-48)
    a(List, Navigation, "down", "the next item"),
    a(List, Navigation, "up", "the item before"),
    a(
        List,
        Navigation,
        "next_mode",
        "the find panel: the next mode",
    ),
    a(
        List,
        Navigation,
        "prev_mode",
        "the find panel: the mode before",
    ),
    a(
        List,
        Editing,
        "rename",
        "the file name filter: rename the file",
    ),
    a(
        List,
        Editing,
        "delete",
        "the file name filter: delete the file",
    ),
    a(
        List,
        Editing,
        "close_filter",
        "the file name filter: close it when it is empty",
    ),
    a(List, View, "open", "open the item"),
    a(
        List,
        View,
        "regex",
        "the find panel and the file name filter: a regular expression",
    ),
    a(
        List,
        View,
        "deps",
        "the Symbols tab of the find panel: the symbols of the dependencies too",
    ),
    a(List, View, "sort", "the find panel: the order rank or dir"),
    // the theme list
    a(Theme, Navigation, "down", "the next theme"),
    a(Theme, Navigation, "up", "the theme before"),
    a(Theme, View, "keep", "keep the theme"),
    a(Theme, View, "font", "open the font list"),
    a(
        Theme,
        View,
        "cancel",
        "back to the theme before; esc does it too",
    ),
    // the question of a file
    a(Question, Editing, "complete", "complete the folder"),
    a(Question, App, "ok", "do it"),
    a(
        Question,
        App,
        "yes",
        "yes: delete the file, keep the music, undo the change from outside, keep name~~, raise the limit of the watches until the restart",
    ),
    a(
        Question,
        App,
        "no",
        "no: turn the music off, keep the change from outside, keep the file, not now for the limit of the watches, keep the settings of the run nowhere",
    ),
    a(
        Question,
        App,
        "permanent",
        "raise the limit of the watches for good; keep the settings of the run in this project",
    ),
    a(
        Question,
        App,
        "other",
        "the third answer of a question: trust the hooks of zendo in Codex",
    ),
    a(
        Question,
        App,
        "toggle",
        "a choice of a question of the agent with many answers, a row of the question at the quit",
    ),
    a(
        Question,
        App,
        "profile",
        "keep the settings of the run in the profile file or the config",
    ),
    a(
        Question,
        Navigation,
        "up",
        "the row before in the question at the quit",
    ),
    a(
        Question,
        Navigation,
        "down",
        "the row after in the question at the quit",
    ),
    // date
    a(
        Date,
        Navigation,
        "prev_part",
        "the part before; on the first part, the end",
    ),
    a(
        Date,
        Navigation,
        "next_part",
        "the part after; on the last part, the end",
    ),
    a(Date, Editing, "greater", "the selected part greater"),
    a(Date, Editing, "smaller", "the selected part smaller"),
    a(Date, App, "done", "take the date"),
    // chip
    a(Chip, Navigation, "up", "scroll up"),
    a(Chip, Navigation, "down", "scroll down"),
    a(Chip, Navigation, "page_up", "page up"),
    a(Chip, Navigation, "page_down", "page down"),
    a(Chip, Navigation, "top", "top"),
    a(Chip, Navigation, "bottom", "bottom"),
    // tip
    a(Tip, App, "ok", "close the tip menu"),
    a(Tip, App, "toggle", "the option: do not show tips at start"),
    // tools
    a(
        Tools,
        Navigation,
        "up",
        "the tool above; on the top tool, back to the input",
    ),
    a(Tools, Navigation, "down", "the tool below"),
    a(Tools, Navigation, "left", "the tool on the left"),
    a(Tools, Navigation, "right", "the tool on the right"),
    a(Tools, Features, "toggle", "turn a checkbox on or off"),
    a(
        Tools,
        Features,
        "confirm",
        "turn a checkbox on or off, or run a tool",
    ),
    a(Tools, View, "back", "back to the input"),
    // code
    a(
        Code,
        Navigation,
        "definition",
        "the definition of the name under the cursor",
    ),
    a(
        Code,
        Navigation,
        "type_definition",
        "the definition of the type of the name under the cursor",
    ),
    a(
        Code,
        Navigation,
        "implementations",
        "the implementations of the trait or the method under the cursor",
    ),
    a(
        Code,
        Navigation,
        "references",
        "the places that use the name under the cursor",
    ),
    a(
        Code,
        Navigation,
        "hover",
        "the type and the documentation of the name under the cursor",
    ),
    a(
        Code,
        Navigation,
        "callers",
        "the functions that call the function under the cursor",
    ),
    a(
        Code,
        Navigation,
        "callees",
        "the functions that the function under the cursor calls",
    ),
    a(
        Code,
        Navigation,
        "symbols",
        "the symbols of the project whose name matches a query",
    ),
];
