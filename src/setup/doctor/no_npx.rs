//! `zendo doctor`: why the agent cannot start through npx, and the fix of each cause (CMD-40).
use super::Out;

/// Why the agent cannot start through npx: no npm, or no registry (CMD-40).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NoNpx {
    Npm,
    Registry,
}

impl NoNpx {
    /// The handshake that did not start, and the fix of its cause.
    pub(super) fn say(self, o: &mut Out) {
        let (why, fix) = match self {
            NoNpx::Npm => (
                "npx needs npm, and npm is not installed",
                "Install Node.js 22 LTS: npm comes with it. Then run `zendo setup`.",
            ),
            NoNpx::Registry => (
                "npx needs the npm registry to fetch the adapter",
                "Run `zendo setup` to install the adapter once; after that, zendo needs no npm.",
            ),
        };
        o.fail("handshake", format!("not started: {why}"));
        o.hint(fix);
    }
}
