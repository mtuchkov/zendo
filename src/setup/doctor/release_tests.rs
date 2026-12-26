use super::{Build, INSTALL_LINE, Out, instead_of_upgrade};
use crate::setup::doctor::build;

// CMD-35: `zendo upgrade` of a release build gives the line of install.sh, and does not upgrade.
#[test]
fn the_upgrade_of_a_release_build_gives_the_line_of_install_sh() {
    let mut o = Out::new();
    assert_eq!(instead_of_upgrade(Build::Release, &mut o), Some(false));
    assert!(INSTALL_LINE.ends_with("/install.sh | sh"), "{INSTALL_LINE}");
    assert!(o.text().contains(INSTALL_LINE), "{}", o.text());
}

// CMD-29, CMD-35: a development build says to run install-dev.sh; a build from git upgrades and
// says nothing here.
#[test]
fn only_a_build_from_git_upgrades() {
    let mut o = Out::new();
    assert_eq!(instead_of_upgrade(Build::Dev, &mut o), Some(false));
    assert!(
        o.text().contains("install-dev.sh") && !o.text().contains(INSTALL_LINE),
        "{}",
        o.text()
    );
    let mut o = Out::new();
    assert_eq!(instead_of_upgrade(Build::Git, &mut o), None);
    assert_eq!(o.text(), "");
}

// CMD-34, CMD-35: build.rs passes `ZENDO_RELEASE` on; the build of the tests is no release build
// and no development build.
#[test]
fn build_rs_passes_the_release_mark_on() {
    assert_eq!(option_env!("ZENDO_RELEASE"), Some("0"));
    assert_eq!(build(), Build::Git);
}
