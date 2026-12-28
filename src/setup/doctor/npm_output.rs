//! `zendo doctor`: what the output of npm says, a TLS error and npm's own error lines.

/// Whether the output `s` of npm or Node.js shows that it does not trust the certificate of the
/// network.
pub fn is_tls_error(s: &str) -> bool {
    [
        "UNABLE_TO_VERIFY",
        "SELF_SIGNED_CERT",
        "DEPTH_ZERO_SELF_SIGNED",
        "unable to verify the first certificate",
        "unable to get local issuer",
        "CERT_HAS_EXPIRED",
        "ERR_TLS_CERT",
    ]
    .iter()
    .any(|p| s.contains(p))
}

/// npm's own error lines (code, reason, log file), or the last lines when it printed none.
pub(super) fn npm_errors(s: &str) -> String {
    let errs: Vec<&str> = s
        .lines()
        .filter(|l| l.contains("npm error") || l.contains("npm ERR"))
        .collect();
    let mut keep: Vec<&str> = errs
        .iter()
        .filter(|l| !l.contains("A complete log"))
        .take(4)
        .copied()
        .collect();
    keep.extend(errs.iter().filter(|l| l.contains("A complete log")).take(1));
    if keep.is_empty() {
        keep = s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .take(4)
            .collect();
        keep.reverse();
    }
    if keep.is_empty() {
        "(npm printed nothing)".into()
    } else {
        keep.join("\n")
    }
}

#[cfg(test)]
#[path = "npm_output_tests.rs"]
mod tests;
