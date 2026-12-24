//! The modes of the find panel: what it looks for (find-modes.md, FIND-21).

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

    /// The next mode, round from All back to Notes; or the previous one.
    pub fn step(self, back: bool) -> Self {
        self.step_in(back, &Self::ALL)
    }
}
