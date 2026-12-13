//! The builds that `zendo upgrade` does not build again: a development build says to run
//! install-dev.sh (CMD-29), and a release build gives the line of install.sh (CMD-35).
use super::Out;
pub use crate::setup::exe::Build;

/// The line that installs the newest zendo (INSTALLATION.md).
pub const INSTALL_LINE: &str = "curl -fsSL https://raw.githubusercontent.com/mtuchkov/zendo/main/install.sh | sh";

/// What `zendo upgrade` of the build `build` says in place of an upgrade, and its result: false,
/// as nothing was upgraded. `None` for a build from git, which upgrades.
pub(super) fn instead_of_upgrade(build: Build, o: &mut Out) -> Option<bool> {
    match build {
        Build::Git => return None,
        Build::Dev => o.fail("dev build", crate::core::version::DEV_BUILD),
        Build::Release => {
            o.fail("release", "a release build upgrades with install.sh:");
            o.more(INSTALL_LINE);
        }
    }
    Some(false)
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
