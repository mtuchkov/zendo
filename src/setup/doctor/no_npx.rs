//! `zendo doctor`: why the agent cannot start through npx, and the fix of each cause (CMD-40).
use super::{Out, is_tls_error, npm_errors};

/// Why the agent cannot start through npx: no npm, or no registry (CMD-40).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NoNpx {
    Npm,
    Registry,
}

/// The fix of a registry that npm does not reach.
pub(super) const NETWORK_HINT: &str = "Check the network and the proxy of npm: `npm config get registry`, `npm config get proxy`, HTTPS_PROXY.";

/// The codes of npm for a registry that it does not reach: no name, no route, no connection.
const UNREACHED: [&str; 7] = [
    "ENOTFOUND",
    "EAI_AGAIN",
    "ECONNREFUSED",
    "ECONNRESET",
    "ETIMEDOUT",
    "ENETUNREACH",
    "EHOSTUNREACH",
];

impl NoNpx {
    /// A failed `npm ping` with the output `out`: npx cannot start when npm did not reach the
    /// registry, for TLS or the network. An error that the registry answered, such as a company
    /// registry with no ping (E404), does not stop npx: the handshake shows whether npx works.
    pub(super) fn of_failed_ping(out: &str, o: &mut Out) -> Option<NoNpx> {
        if is_tls_error(out) {
            o.fail(
                "registry",
                "TLS: npm does not trust the certificate of your network",
            );
            o.more(npm_errors(out));
            o.hint("Run `zendo setup`: it installs the adapter once and fixes this if your system trusts the CA.");
            Some(NoNpx::Registry)
        } else if UNREACHED.iter().any(|code| out.contains(code)) {
            o.fail("registry", "npm cannot reach the registry");
            o.more(npm_errors(out));
            o.hint(NETWORK_HINT);
            Some(NoNpx::Registry)
        } else {
            o.warn("registry", "the registry answered `npm ping` with an error");
            o.more(npm_errors(out));
            None
        }
    }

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

#[cfg(test)]
#[path = "no_npx_tests.rs"]
mod tests;
