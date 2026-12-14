use super::*;
use crate::text::loglet::Loglet;
use crate::text::ot::Op;
use chrono::Local;

fn dir(name: &str) -> std::path::PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-logs-{name}-{}",
        crate::runtime::test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

// UNDO-4: the loglet of a document and the text at its head go to `.zendo/db.log.json` and come
// back; git does not see the file.
#[test]
fn a_loglet_goes_to_the_file_and_back() {
    let root = dir("back");
    let mut log = Loglet::default();
    log.record(Op::diff("a", "ab"));
    let mut logs = crate::core::logs::Logs::default();
    logs.update(crate::core::logs::Msg::Put {
        rel: "docs/a.md".into(),
        log,
        text: "ab".into(),
        at: Local::now(),
    });
    save(&logs.view(), &root);
    let back = load(&root);
    let doc = back.get("docs/a.md").expect("the loglet");
    assert_eq!((doc.text.as_str(), doc.log.len()), ("ab", 1));
    let ignore = fs::read_to_string(root.join(".zendo/.gitignore")).unwrap();
    assert!(ignore.lines().any(|l| l == "db.log.json"), "{ignore}");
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
