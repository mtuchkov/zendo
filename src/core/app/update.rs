//! A newer zendo: what the check of the start found, and the upgrade at the quit (ADR 0008).
//! The runtime runs the check; its answer comes as a message.

#[derive(Default)]
pub struct Update {
    /// A newer commit on main (short sha), found on start.
    latest: Option<String>,
    /// Quit, upgrade, and start again.
    now: bool,
}

impl Update {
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
#[path = "update_tests.rs"]
mod tests;
