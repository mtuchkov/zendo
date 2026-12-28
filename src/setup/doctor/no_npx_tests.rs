use super::{NoNpx, Out};

/// `of_failed_ping` for the output `out` of `npm ping`: its cause and the line of the registry.
fn failed_ping(out: &str) -> (Option<NoNpx>, String) {
    let mut o = Out::new();
    o.color = false;
    let why = NoNpx::of_failed_ping(out, &mut o);
    let text = o.text();
    (why, text.lines().next().unwrap_or_default().to_string())
}

// CMD-40: a registry that npm does not reach (TLS, no name, no connection) stops npx; a registry
// that answers the ping with an error, such as a company registry with no ping, does not: npm
// reached it.
#[test]
fn a_registry_that_npm_does_not_reach_stops_npx_and_an_answer_does_not() {
    let unreached = [
        "npm error code UNABLE_TO_VERIFY_LEAF_SIGNATURE",
        "npm error code ENOTFOUND",
        "npm error code ECONNREFUSED",
        "npm error code ECONNRESET",
        "npm error code ETIMEDOUT",
    ];
    for out in unreached {
        let (why, line) = failed_ping(out);
        assert_eq!(why, Some(NoNpx::Registry), "{out}");
        assert!(line.starts_with("✗ registry"), "{out}: {line}");
    }
    for out in [
        "npm error code E404",
        "npm error code E405",
        "npm error code E500",
    ] {
        let (why, line) = failed_ping(out);
        assert_eq!(why, None, "{out}");
        assert_eq!(
            line, "! registry the registry answered `npm ping` with an error",
            "{out}"
        );
    }
}
