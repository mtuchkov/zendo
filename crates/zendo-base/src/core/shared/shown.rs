//! The facts that choose the receiver of a key, a click or a paste (D-R1-2): which pane shows or is
//! in front, write mode, an open float, an open look overlay and the focus of the terminal. Each
//! pillar tells its record to its parent after an update that changed it (`Out::Shown`), and the
//! root keeps a copy. The decisions of the root that pick a receiver read the copy (the copy items
//! of plan part 6.2, `fit::fit` and `delta::key`); views and queries of the root that send no
//! message, such as `input::key_pane`, `input::slash_types`, `input::help_pane_now` and
//! `terminal::pane_terminal`, still read the same facts of the pillars. No path, no text and no
//! key of a document is in a record. The core decides; no model lives here.

/// What the docs group tells of the note pane: write mode is on, the float of a new note is open
/// (DOC-1, FLOAT-14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocsShown {
    pub writing: bool,
    pub float_open: bool,
}

/// What the agent group tells of its panes: the chat pane is open (PANES-15), the slot on the full
/// screen (SESSIONS-7), the terminal in the chat pane (TERM-37), and a session view that waits for
/// the end of a turn (HANDOFF-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AgentShown {
    pub chat: bool,
    pub full_screen: Option<usize>,
    pub pane_slot: Option<usize>,
    pub held: bool,
}

/// What the sound group tells of the terminal: it has the focus (ATTN-11). The terminal has it at
/// the start, as the attention starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundShown {
    pub focused: bool,
}

impl Default for SoundShown {
    fn default() -> Self {
        SoundShown { focused: true }
    }
}

/// What the look group tells of its overlay: the theme picker is open (PANES-15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LookShown {
    pub open: bool,
}
