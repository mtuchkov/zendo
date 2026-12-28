use super::{FILE, Loglets, fs, load};
use crate::text::loglet::Loglet;
use crate::text::loglets::{DocLog, SharedLog};
use crate::text::ot::Op;
use chrono::Local;
use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;
use zendo_test_support::test_folder;

fn dir(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-logs-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

// UNDO-4: the text of the loglets, as the runtime writes it to `.zendo/db.log.json`, gives the
// loglet of a document and the text at its head back.
#[test]
fn the_text_of_the_loglets_loads_back() {
    let root = dir("back");
    let mut log = Loglet::default();
    log.record(Op::diff("a", "ab"));
    let doc = SharedLog::new(DocLog {
        text: "ab".into(),
        log,
        at: Local::now(),
    });
    let logs = Loglets::of(BTreeMap::from([("docs/a.md".to_string(), doc)]));
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(root.join(".zendo").join(FILE), logs.text()).unwrap();
    let back = load(&root);
    let doc = back.get("docs/a.md").expect("the loglet");
    assert_eq!((doc.text.as_str(), doc.log.len()), ("ab", 1));
    let _ = fs::remove_dir_all(&root);
}

// UNDO-11: a broken file gives no loglets, and zendo goes on.
#[test]
fn a_broken_file_gives_no_loglets() {
    let root = dir("broken");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(root.join(".zendo/db.log.json"), "{ not json").unwrap();
    assert_eq!(load(&root).len(), 0);
    let _ = fs::remove_dir_all(&root);
}

// UNDO-19: a file of an older zendo, with no workspaces, reads with no loss: its loglets go to the
// workspace that was active at the last run.
#[test]
fn old_loglets_go_to_the_last_workspace() {
    let root = dir("old");
    let old = r#"{"docs":{"docs/a.md":{"text":"ab","log":{"ops":[],"head":0},"at":"2026-12-01T10:00:00+01:00"}}}"#;
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(root.join(".zendo").join(FILE), old).unwrap();
    let (n, ws) = load(&root).into_workspaces(3);
    assert_eq!(n, 0);
    assert_eq!(ws.keys().copied().collect::<Vec<_>>(), [3]);
    assert_eq!(ws[&3].docs["docs/a.md"].text.as_str(), "ab");
    let _ = fs::remove_dir_all(&root);
}

/// The text of the write `n` of the run `run`, which read the write `base` at its start.
fn text(n: u64, base: u64, run: i64) -> String {
    Loglets::of_workspaces(BTreeMap::new(), (n, base, run)).text()
}

// FILES-146: a write goes over no file, a file with no number, the file that the run read at its
// start, or a file of the same run; a file that another run wrote after the start stays, also for
// later writes of this run.
#[test]
fn a_later_write_of_another_run_stays() {
    let root = dir("gen");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    assert!(super::writable(&root, &text(1, 0, 11)).is_ok(), "no file");
    fs::write(root.join(".zendo").join(FILE), text(5, 4, 22)).unwrap();
    assert!(
        super::writable(&root, &text(6, 5, 11)).is_ok(),
        "the file read at the start"
    );
    fs::write(root.join(".zendo").join(FILE), text(7, 6, 22)).unwrap();
    for later in [text(6, 5, 11), text(8, 5, 11), text(9, 5, 11)] {
        let refused = super::writable(&root, &later).unwrap_err();
        assert_eq!(refused.to_string(), super::ANOTHER);
    }
    fs::write(root.join(".zendo").join(FILE), r#"{"docs":{}}"#).unwrap();
    assert!(
        super::writable(&root, &text(1, 0, 11)).is_ok(),
        "an older form"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-146, FAIL-1: a write of this run that failed leaves the file as it was: the next write of
// the run still goes over it, over its own earlier write, and over the file of its start.
#[test]
fn a_failed_write_is_no_other_run() {
    let root = dir("failed");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(root.join(".zendo").join(FILE), text(5, 4, 22)).unwrap();
    // Run 11 read 5; its write 6 went, its write 7 failed: the file holds 6.
    fs::write(root.join(".zendo").join(FILE), text(6, 5, 11)).unwrap();
    assert!(
        super::writable(&root, &text(8, 5, 11)).is_ok(),
        "after its own write"
    );
    // Its first write failed: the file holds what it read at its start.
    fs::write(root.join(".zendo").join(FILE), text(5, 4, 22)).unwrap();
    assert!(
        super::writable(&root, &text(7, 5, 11)).is_ok(),
        "after a failed first write"
    );
    let _ = fs::remove_dir_all(&root);
}
