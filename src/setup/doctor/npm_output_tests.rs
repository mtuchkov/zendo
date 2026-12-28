use super::{is_tls_error, npm_errors};

#[test]
fn npm_errors_keep_the_reason_and_the_log() {
    let out = "npm error code ECONNREFUSED\nnpm error syscall connect\nnpm error errno ECONNREFUSED\nnpm error FetchError: request to https://r/x failed\nnpm error more\nnpm error A complete log of this run can be found in: /x.log";
    let e = npm_errors(out);
    assert!(
        e.contains("ECONNREFUSED") && e.contains("FetchError") && e.contains("/x.log"),
        "{e}"
    );
    assert!(!e.contains("npm error more"));
    assert_eq!(npm_errors("weird\noutput\n"), "weird\noutput");
}

#[test]
fn detects_the_npm_tls_error_from_the_field() {
    let s = "npm error code UNABLE_TO_VERIFY_LEAF_SIGNATURE\nnpm error request to https://registry.npmjs.org/x failed, reason: unable to verify the first certificate";
    assert!(is_tls_error(s));
    assert!(!is_tls_error("npm error code E404"));
}
