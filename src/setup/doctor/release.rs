//! The builds that `zendo upgrade` does not build again: a development build says to run
//! install-dev.sh (CMD-29), and a release build gives the line of install.sh (CMD-35).
use super::Out;
use crate::core::machine::version::DEV_BUILD;
pub use crate::core::machine::version::INSTALL_LINE;
pub use crate::setup::exe::Build;

/// What `zendo upgrade` of the build `build` says in place of an upgrade, and its result: false,
/// as nothing was upgraded. `None` for a build from git, which upgrades.
pub(super) fn instead_of_upgrade(build: Build, o: &mut Out) -> Option<bool> {
    match build {
        Build::Git => return None,
        Build::Dev => o.fail("dev build", DEV_BUILD),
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
