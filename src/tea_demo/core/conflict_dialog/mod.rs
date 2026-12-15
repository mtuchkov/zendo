//! The dialog of a conflict: an overlay, and so a panel and a component of its own (chapter 8 of
//! the zendo book, OVERLAY-4). It knows which of the two versions the user can choose (WRITE-19),
//! and not what a version holds. It changes nothing on the disk: it tells its parent what the
//! user chose.

mod layout;
mod view;

pub use layout::{Areas, areas};
pub use view::{Labels, view};

/// The version from outside, as the file is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disk {
    Valid,
    NotValid,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    KeepMine,
    TakeDisk,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Open,
    /// A choice is on its way to the disk; a second choice waits for its answer.
    Choosing,
    /// The choice failed, and the user chooses again.
    Failed(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Msg {
    Choose(Choice),
    /// The file changed while the dialog is open.
    DiskChanged(Disk),
    Failed(String),
    /// A click on the background. The dialog is modal: it stays until the user chooses (MOUSE-5).
    ClickedOutside,
}

/// What the parent learns (COMP-3).
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    Chose(Choice),
}

#[derive(Debug)]
pub struct ConflictDialog {
    /// Whether the version of the demo, in the backup `name~`, is a state.
    mine_valid: bool,
    disk: Disk,
    phase: Phase,
}

impl ConflictDialog {
    pub fn new(mine_valid: bool, disk: Disk) -> Self {
        Self {
            mine_valid,
            disk,
            phase: Phase::Open,
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Choose(choice) => return self.choose(choice),
            Msg::DiskChanged(disk) => self.disk = disk,
            Msg::Failed(error) => self.phase = Phase::Failed(error),
            Msg::ClickedOutside => {}
        }
        Vec::new()
    }

    /// TEA-14: a version that is not valid cannot be chosen, and one choice goes at a time.
    fn choose(&mut self, choice: Choice) -> Vec<Out> {
        if self.phase == Phase::Choosing || !self.offers(choice) {
            return Vec::new();
        }
        self.phase = Phase::Choosing;
        vec![Out::Chose(choice)]
    }

    fn offers(&self, choice: Choice) -> bool {
        match choice {
            Choice::KeepMine => self.mine_valid,
            Choice::TakeDisk => self.disk == Disk::Valid,
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
