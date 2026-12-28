use super::{NoNpx, Out, PING_SECS, check_registry};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::time;
use zendo_test_support::test_folder;

/// The PATH of a child with an `npm` that never answers, in the folder `name` of the test.
fn silent_npm(name: &str) -> BTreeMap<String, String> {
    let bin = test_folder::temp(name);
    fs::create_dir_all(&bin).unwrap();
    let npm = bin.join("npm");
    fs::write(&npm, "#!/bin/sh\nexec /bin/sleep 3600\n").unwrap();
    fs::set_permissions(&npm, fs::Permissions::from_mode(0o755)).unwrap();
    BTreeMap::from([("PATH".to_string(), bin.display().to_string())])
}

/// The line of the registry in `text`, and the line after it.
fn registry_lines(text: &str) -> (String, String) {
    let mut lines = text.lines().skip_while(|l| !l.contains("registry"));
    let line = lines.next().unwrap_or_default().to_string();
    (line, lines.next().unwrap_or_default().to_string())
}

/// `check_registry` with the limit `secs` on a paused clock, which jumps by `jump` while the ping
/// runs: a test of a limit waits no real time.
fn ping_on_a_paused_clock(
    env: &BTreeMap<String, String>,
    secs: u64,
    jump: u64,
) -> (Option<NoNpx>, String) {
    let mut o = Out::new();
    o.color = false;
    let rt = Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap();
    let (why, ()) = rt.block_on(async {
        tokio::join!(check_registry(env, secs, &mut o), async {
            if jump > 0 {
                time::advance(Duration::from_secs(jump)).await;
            }
        })
    });
    (why, o.text())
}

// CMD-40: doctor waits for the answer of the npm registry at most 10 seconds; then the registry
// fails with "no answer", the fix follows, and npx cannot start. The clock is paused, so the test
// waits no real time.
#[test]
fn doctor_waits_for_the_registry_at_most_ten_seconds() {
    let env = silent_npm("zendo-doctor-ping-10");

    let (why, text) = ping_on_a_paused_clock(&env, PING_SECS, 0);

    assert_eq!(why, Some(NoNpx::Registry));
    let (line, fix) = registry_lines(&text);
    assert_eq!(
        line, "✗ registry no answer from the npm registry in 10 s",
        "{text}"
    );
    assert!(fix.starts_with("→ Check the network"), "{text}");
}

// CMD-40: an `npm ping` that gives no answer ends at its limit with "no answer", also when the
// machine is so busy that doctor runs again only long after the limit: the clock jumps past the
// limit and past every later timer, so the result has one source and does not depend on the
// order in which timers fire.
#[test]
fn a_registry_that_gives_no_answer_fails_at_the_limit() {
    let env = silent_npm("zendo-doctor-ping-1");

    let (why, text) = ping_on_a_paused_clock(&env, 1, 30);

    assert_eq!(why, Some(NoNpx::Registry));
    let (line, fix) = registry_lines(&text);
    assert_eq!(
        line, "✗ registry no answer from the npm registry in 1 s",
        "{text}"
    );
    assert!(fix.starts_with("→ Check the network"), "{text}");
}
