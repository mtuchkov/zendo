//! A newer zendo as a component (COMP-1, COMP-4): what the check of the start found, and the
//! upgrade at the quit (ADR 0008, CMD-11). The runtime runs the check; its answer comes as a
//! message, and the parent saves the text and quits (COMP-3).

#[derive(Default)]
pub struct Update {
    /// A newer commit on main (short sha), found on start.
    latest: Option<String>,
    /// Quit, upgrade, and start again.
    now: bool,
    /// A development build that install-dev.sh made: it does not upgrade (CMD-29).
    dev: bool,
    /// A release build: it takes no commit of main (CMD-34).
    release: bool,
}

/// What the upgrade of a development build says (CMD-29).
pub const DEV_BUILD: &str = "a development build does not upgrade: run install-dev.sh";

/// The line that installs the newest zendo (INSTALLATION.md): `zendo upgrade` of a release build
/// shows it (CMD-35).
pub const INSTALL_LINE: &str =
    "curl -fsSL https://raw.githubusercontent.com/mtuchkov/zendo/main/install.sh | sh";

/// What the upgrade key of a release build says: install.sh upgrades it, and `zendo upgrade` shows
/// the line. It fits beside the badge of the status bar in 80 columns; a message fades, so it
/// holds no line to copy (CMD-35).
pub const RELEASE_BUILD: &str = "release build: zendo upgrade shows the install.sh line";

/// What the version shows (VIEW-1): the newer commit that the check found, and whether zendo
/// upgrades at the quit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub latest: Option<String>,
    pub upgrades: bool,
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
    /// The version of a development build (`dev`, CMD-29), of a release build (`release`,
    /// CMD-34), or of a build from git.
    pub fn of_build(dev: bool, release: bool) -> Self {
        Self {
            dev,
            release,
            ..Self::default()
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Found(found) => {
                let newer = self.found(found);
                newer
                    .then(|| Out::Flash("a new version of zendo is available".into()))
                    .into_iter()
                    .collect()
            }
            Msg::Upgrade if self.dev => vec![Out::Flash(DEV_BUILD.into())],
            Msg::Upgrade if self.release => vec![Out::Flash(RELEASE_BUILD.into())],
            Msg::Upgrade => {
                self.upgrade();
                vec![Out::Quit]
            }
        }
    }

    /// The answer of the check: the newer commit that it found, or none. True when it found one.
    /// A release build takes no commit of main (CMD-34).
    fn found(&mut self, found: Option<String>) -> bool {
        let found = found.filter(|_| !self.release);
        let newer = found.is_some();
        self.latest = found.or(self.latest.take());
        newer
    }

    pub fn latest(&self) -> Option<&String> {
        self.latest.as_ref()
    }

    /// Upgrade after the quit.
    fn upgrade(&mut self) {
        self.now = true;
    }

    pub fn upgrade_now(&self) -> bool {
        self.now
    }

    /// What the version shows (VIEW-1).
    pub fn view(&self) -> View {
        View {
            latest: self.latest.clone(),
            upgrades: self.now,
        }
    }
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
