//! The update check without an app (ADR 0008).
use super::{DEV_BUILD, INSTALL_LINE, Msg, Out, RELEASE_BUILD, Update};

// ADR 0008: a newer commit that the check found stays for the top line; a check that finds
// nothing leaves what an earlier one found.
#[test]
fn a_newer_commit_stays() {
    let mut u = Update::default();
    assert!(!u.found(None) && u.view().latest.is_none());
    assert!(u.found(Some("abc1234".to_string())));
    assert!(!u.found(None));
    assert_eq!(u.view().latest.as_deref(), Some("abc1234"));
    assert!(!u.view().upgrades);
    u.upgrade();
    assert!(u.view().upgrades);
}

// COMP-4, CMD-11: the version alone: a newer commit says so once, and the upgrade quits.
#[test]
fn the_version_runs_alone() {
    let mut u = Update::default();
    assert_eq!(u.update(Msg::Found(None)), []);
    assert_eq!(
        u.update(Msg::Found(Some("abc1234".into()))),
        [Out::Flash("a new version of zendo is available".into())]
    );
    assert_eq!(u.update(Msg::Upgrade), [Out::Quit]);
    assert!(u.view().upgrades);
}

// VIEW-1, CMD-11: the view of the version gives the newer commit and the upgrade at the quit.
#[test]
fn the_view_gives_the_commit_and_the_upgrade() {
    let mut u = Update::default();
    let _ = u.update(Msg::Found(Some("abc1234".into())));
    assert_eq!(
        (u.view().latest.as_deref(), u.view().upgrades),
        (Some("abc1234"), false)
    );
    let _ = u.update(Msg::Upgrade);
    assert!(u.view().upgrades);
}

// CMD-29: a development build does not upgrade: the upgrade says to run install-dev.sh and
// does not quit, so no upgrade runs at the quit.
#[test]
fn a_dev_build_does_not_upgrade() {
    let mut u = Update::of_build(true, false);
    assert_eq!(u.update(Msg::Upgrade), [Out::Flash(DEV_BUILD.into())]);
    assert!(DEV_BUILD.contains("install-dev.sh"), "{DEV_BUILD}");
    assert!(!u.view().upgrades);
    let mut released = Update::of_build(false, false);
    assert_eq!(released.update(Msg::Upgrade), [Out::Quit]);
}

// CMD-34: a release build suggests no update from the commits of main: a newer commit of main
// says nothing and stays out of the top bar; a build from git takes it.
#[test]
fn a_release_build_takes_no_commit_of_main() {
    let mut u = Update::of_build(false, true);
    assert_eq!(u.update(Msg::Found(Some("abc1234".into()))), []);
    assert!(u.view().latest.is_none());
    let mut from_git = Update::of_build(false, false);
    assert_eq!(
        from_git.update(Msg::Found(Some("abc1234".into()))),
        [Out::Flash("a new version of zendo is available".into())]
    );
}

// CMD-35: in a release build, the upgrade key names install.sh and `zendo upgrade`, which shows
// the line, and does not quit, so no upgrade runs at the quit.
#[test]
fn the_upgrade_key_of_a_release_build_names_install_sh() {
    let mut u = Update::of_build(false, true);
    assert_eq!(u.update(Msg::Upgrade), [Out::Flash(RELEASE_BUILD.into())]);
    assert!(
        RELEASE_BUILD.contains("install.sh") && RELEASE_BUILD.contains("zendo upgrade"),
        "{RELEASE_BUILD}"
    );
    assert!(INSTALL_LINE.ends_with("/install.sh | sh"), "{INSTALL_LINE}");
    assert!(!u.view().upgrades);
}
