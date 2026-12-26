use super::{Server, judge, version_command};
use std::io::ErrorKind;

// LSP-13, CMD-14: the check of a server asks rustup to install no toolchain, which would use the
// network.
#[test]
fn the_check_installs_no_toolchain() {
    let c = version_command("rust-analyzer");
    let envs: Vec<_> = c
        .get_envs()
        .map(|(k, v)| (k.to_owned(), v.map(|v| v.to_owned())))
        .collect();
    assert_eq!(envs, [("RUSTUP_AUTO_INSTALL".into(), Some("0".into()))]);
    assert_eq!(c.get_args().collect::<Vec<_>>(), ["--version"]);
}

// LSP-9, LSP-11: a server is missing when its program is not there, or when the rustup proxy says
// that the component is not installed; a server that is there but rejects `--version` is no
// missing server.
#[test]
fn a_server_is_missing_only_when_it_is_not_there() {
    assert_eq!(
        judge("ra", Ok((true, "rust-analyzer 1.90".into()))),
        Server::Runs
    );
    assert_eq!(
        judge("ra", Err(ErrorKind::NotFound)),
        Server::Missing("ra is not installed".into())
    );
    let proxy = "error: Unknown binary 'rust-analyzer' in official toolchain 'stable-x86_64-unknown-linux-gnu'.";
    assert_eq!(
        judge("rust-analyzer", Ok((false, proxy.into()))),
        Server::Missing(proxy.into())
    );
    let newer = "error: 'rust-analyzer' is not installed for the toolchain 'stable'.\nTo install, run `rustup component add rust-analyzer`";
    assert_eq!(
        judge("rust-analyzer", Ok((false, newer.into()))),
        Server::Missing(
            "error: 'rust-analyzer' is not installed for the toolchain 'stable'.".into()
        )
    );
    assert_eq!(
        judge(
            "gopls",
            Ok((false, "flag provided but not defined: -version".into()))
        ),
        Server::Unclear("`gopls --version` failed: flag provided but not defined: -version".into())
    );
    assert!(matches!(
        judge("ra", Err(ErrorKind::PermissionDenied)),
        Server::Unclear(_)
    ));
}

// LSP-9, LSP-11: the toolchain of `rust-toolchain.toml` that is not installed, while the check
// installs none, is a missing server: the install command brings it.
#[test]
fn a_toolchain_that_is_not_installed_is_a_missing_server() {
    let text = "error: toolchain 'nightly-2026-01-01-x86_64-unknown-linux-gnu' is not installed\nhelp: run `rustup toolchain install` to install it";
    assert_eq!(
        judge("rust-analyzer", Ok((false, text.into()))),
        Server::Missing(
            "error: toolchain 'nightly-2026-01-01-x86_64-unknown-linux-gnu' is not installed"
                .into()
        )
    );
    let older = "error: override toolchain 'stable' is not installed: the RUSTUP_TOOLCHAIN environment variable specifies an uninstalled toolchain";
    assert!(matches!(
        judge("rust-analyzer", Ok((false, older.into()))),
        Server::Missing(_)
    ));
}
