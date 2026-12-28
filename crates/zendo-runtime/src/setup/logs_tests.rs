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

// FILES-146: a write goes over an older write, or a file with no number, and not over a later
// write of another run of zendo.
#[test]
fn a_later_write_of_another_run_stays() {
    let root = dir("gen");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let text = |n: u64| Loglets::of_workspaces(BTreeMap::new(), n).text();
    assert!(super::writable(&root, &text(1)).is_ok(), "no file");
    fs::write(root.join(".zendo").join(FILE), text(5)).unwrap();
    assert!(super::writable(&root, &text(6)).is_ok());
    let refused = super::writable(&root, &text(5)).unwrap_err();
    assert_eq!(refused.to_string(), super::ANOTHER);
    fs::write(root.join(".zendo").join(FILE), r#"{"docs":{}}"#).unwrap();
    assert!(super::writable(&root, &text(1)).is_ok(), "an older form");
    let _ = fs::remove_dir_all(&root);
}
