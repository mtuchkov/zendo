//! The modes of the find panel, plain values that the find panel chooses and the screen names
//! (find-modes.md, FIND-21). No model lives here.

/// What the find panel looks for (FIND-21).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindMode {
    Notes,
    #[default]
    Docs,
    Code,
    /// The places of a search of code: only while code opened the panel (NAV-29, NAV-30).
    Symbols,
    All,
}

impl FindMode {
    /// The `tab` order of the modes that search the text, left to right in the mode row.
    pub const ALL: [FindMode; 4] = [
        FindMode::Notes,
        FindMode::Docs,
        FindMode::Code,
        FindMode::All,
    ];

    pub fn name(self) -> &'static str {
        match self {
            FindMode::Notes => "Notes",
            FindMode::Docs => "Docs",
            FindMode::Code => "Code",
            FindMode::Symbols => "Symbols",
            FindMode::All => "All",
        }
    }
}
