//! What the mouse can point at (chapter 6 of the zendo book). The view names each element that
//! it draws for the mouse; the runtime keeps their places of the last frame, and gives the core
//! the elements under the pointer, with the position inside each one. The core gets no
//! coordinate of the screen (MOUSE-1, MOUSE-7).
use super::{Focus, KeyModifiers, MouseEventKind, PathBuf, Region, leaving_group};
use crate::core::machine::{codex_trust, watch_limit};
use crate::core::screen::rekey::{FloatButton, KeyTarget};
use crate::core::shared::tree;

/// An element of the screen that the mouse can use.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// The area of a pane.
    Pane(Focus),
    /// The edge at the left side of this pane, and the column on each side of it (PANES-10).
    Edge(Focus),
    /// A text that the mouse selects in.
    Region(Region),
    TreeRow(usize),
    /// `[+]` and `[-]` in the head of the tree: true opens every folder (FILES-57).
    TreeFold(bool),
    TreeView(tree::View),
    /// The name of the worktree changed view in the head of the tree, and a row of the base window
    /// (FILES-91, FILES-92).
    TreeBase,
    BaseRow(usize),
    /// A row of the list of the find panel, by its item (NAV-29).
    FindRow(usize),
    /// The list of the find panel, for the wheel.
    FindList,
    /// `[→]` or `[←]` of a moved file in the worktree changed view, with the place it leads to
    /// (FILES-84 to FILES-86).
    TreeMove(PathBuf),
    /// The button of an agent session or of a terminal.
    Session(usize),
    /// A tab of the second row: the key of its side chat or fork (none: the thread), and true for
    /// its `×` (ASIDE-4, ASIDE-11).
    SideTab(Option<String>, bool),
    NewTerminal,
    /// `⏵ 2 running` of the background line (BG-11).
    BgToggle,
    /// A name of the background line, or its `×` (true), and its process group (BG-3, BG-8).
    Bg(u32, bool),
    /// The play button of a shell block, with its command (TERM-10).
    Play(String),
    /// A chip of the chat input, with its label.
    Chip(String),
    /// A chip of a message in the transcript, with the text in its marks.
    MessageChip(String),
    DocLine,
    Input,
    ChipView,
    Music,
    Sound,
    Spec,
    Upgrade,
    /// `[.*]` of the find panel or of the filter of the tree (FIND-44, FILES-67).
    FindRegex,
    /// `[deps]` of the Symbols tab of the find panel (NAV-37).
    FindDeps,
    /// The order button of the find panel (FIND-59).
    FindOrder,
    FontButton,
    FontItem(usize),
    /// The answers of the music question: keep on (true), turn off.
    MusicAnswer(bool),
    /// The answers of the question of the limit of the watches of the tree (FILES-105).
    WatchLimitAnswer(watch_limit::Answer),
    /// An answer of the popup of the trust of the hooks of zendo in Codex (CODEXCLI-6).
    CodexAnswer(codex_trust::Answer),
    /// An answer of the window of the quit (WRITE-44, WRITE-45).
    QuitAnswer(leaving_group::Answer),
    /// An answer of the popup of the font recipe: yes (true), no (CMD-31).
    RecipeAnswer(bool),
    /// An answer of the question about the syntaxes (SYNTAX-2).
    SyntaxAnswer(bool),
    /// The answers of the question of a backup that waits: keep `name~~` (true), keep the file
    /// (WRITE-29, S74-12).
    ConflictAnswer(bool),
    /// The button of the question of a backup that asks Claude to explain the lost changes
    /// (WRITE-20).
    ConflictExplain,
    /// The answers of the question before the undo of an external change: undo it (true), keep it.
    ExternalAnswer(bool),
    /// The option of the tip menu, or `[OK]` (true) (TIPS-3, TIPS-5).
    Tip(bool),
    /// A key of the status bar or of the help (REKEY-1).
    Key(KeyTarget),
    KeyFloat(FloatButton),
    /// The area of the layer of an overlay (LAYOUT-5).
    Layer(super::overlays::Overlay),
    /// The background of a modal overlay on the whole screen: a click on it, off the layer, is a
    /// click off the overlay (MOUSE-5, PANES-47).
    Backdrop(super::overlays::Overlay),
    /// The float with a new note.
    Float,
    /// A tab of the note pane, or the mark of an end of the tab row: the tab that it shows
    /// (TABS-8, TABS-18).
    Tab(usize),
    /// The `×` of a tab (TABS-20).
    TabClose(usize),
    /// The back button of a jump inside a document (JUMP-2).
    JumpBack,
    /// The hover in code with its border (NAV-14).
    Hover,
}

/// An element under the pointer: the position of the pointer inside it, and its size.
#[derive(Clone, Debug, PartialEq)]
pub struct Under {
    pub target: Target,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

/// A mouse event as the core gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pointed {
    pub kind: MouseEventKind,
    pub mods: KeyModifiers,
    /// The elements under the pointer in the last frame.
    pub under: Vec<Under>,
    /// A drag and a release: how far the pointer is from where the button went down.
    pub moved: (i32, i32),
}

impl Pointed {
    /// The first element under the pointer that `want` takes.
    pub fn find<T>(&self, want: impl Fn(&Target) -> Option<T>) -> Option<T> {
        self.under.iter().find_map(|under| want(&under.target))
    }

    pub fn on(&self, target: &Target) -> bool {
        self.under.iter().any(|under| under.target == *target)
    }

    /// The text region under the pointer, with the position inside it and its size.
    pub fn region(&self) -> Option<(Region, &Under)> {
        self.under.iter().find_map(|under| {
            if let Target::Region(region) = under.target {
                Some((region, under))
            } else {
                None
            }
        })
    }
}
