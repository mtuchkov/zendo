use super::{NoNpx, Out, PING_SECS, check_registry};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use tokio::runtime::Builder;
use zendo_test_support::test_folder;

// CMD-40: doctor waits for the answer of the npm registry at most 10 seconds.
#[test]
fn doctor_waits_for_the_registry_at_most_ten_seconds() {
    assert_eq!(PING_SECS, 10);
}

// CMD-40: an `npm ping` that gives no answer ends at its limit: the registry fails with "no
// answer", the fix follows, and npx cannot start. The fake npm never answers, so the result does
// not depend on the time that the machine takes.
#[test]
fn a_registry_that_gives_no_answer_fails_at_the_limit() {
    let bin = test_folder::temp("zendo-doctor-ping");
    fs::create_dir_all(&bin).unwrap();
    let npm = bin.join("npm");
    fs::write(&npm, "#!/bin/sh\nexec /bin/sleep 3600\n").unwrap();
    fs::set_permissions(&npm, fs::Permissions::from_mode(0o755)).unwrap();
    let env = BTreeMap::from([("PATH".to_string(), bin.display().to_string())]);
    let mut o = Out::new();
    o.color = false;
    let rt = Builder::new_current_thread().enable_all().build().unwrap();

    let why = rt.block_on(check_registry(&env, 1, &mut o));

    assert_eq!(why, Some(NoNpx::Registry));
    let text = o.text();
    let mut lines = text.lines().skip_while(|l| !l.contains("registry"));
    let (line, fix) = (
        lines.next().unwrap_or_default(),
        lines.next().unwrap_or_default(),
    );
    assert_eq!(
        line, "✗ registry no answer from the npm registry in 1 s",
        "{text}"
    );
    assert!(fix.starts_with("→ Check the network"), "{text}");
}
