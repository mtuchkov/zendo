//! A newer zendo as a component (COMP-1, COMP-4): what the check of the start found, and the
//! upgrade at the quit (ADR 0008, CMD-11). The runtime runs the check; its answer comes as a
//! message, and the parent saves the text and quits (COMP-3).

#[derive(Default)]
pub struct Update {
    /// A newer commit on main (short sha), found on start.
    latest: Option<String>,
    /// Quit, upgrade, and start again.
    now: bool,
}

/// A message of the version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The answer of the check: the newer commit that it found, or none.
    Found(Option<String>),
    /// `[upgrade]`: quit, upgrade, and start again.
    Upgrade,
}

/// What the version tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A line for the status bar: the message names no commit and no key (CMD-11).
    Flash(String),
    /// Save the text and quit, so that the upgrade runs.
    Quit,
}

impl Update {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Found(found) => {
                let newer = self.found(found);
                newer.then(|| Out::Flash("a new version of zendo is available".into())).into_iter().collect()
            }
            Msg::Upgrade => {
                self.upgrade();
                vec![Out::Quit]
            }
        }
    }

    /// The answer of the check: the newer commit that it found, or none. True when it found one.
    pub fn found(&mut self, found: Option<String>) -> bool {
        let newer = found.is_some();
        self.latest = found.or(self.latest.take());
        newer
    }

    pub fn latest(&self) -> Option<&String> {
        self.latest.as_ref()
    }

    /// Upgrade after the quit.
    pub fn upgrade(&mut self) {
        self.now = true;
    }

    pub fn upgrade_now(&self) -> bool {
        self.now
    }
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
