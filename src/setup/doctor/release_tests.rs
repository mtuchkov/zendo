use super::{Build, INSTALL_LINE, Out, instead_of_upgrade};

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
