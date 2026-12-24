use super::load;
use std::{env, fs};
use zendo_test_support::test_folder;

// The state file keeps its format: a file of an earlier version, `state.json`, and a `db.json`
// with fields that this version does not know, read as they did; a file that does not read gives
// the state of a first start.
#[test]
fn an_old_state_file_reads_and_a_broken_one_gives_the_first_start() {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-state-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join(".zendo");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("state.json"),
        r#"{"theme":"old","session":2,"future":1}"#,
    )
    .unwrap();
    let old = load(&root);
    assert_eq!(
        (old.theme.as_str(), old.session, old.focus_dim),
        ("old", 2, true)
    );
    fs::write(dir.join("db.json"), r#"{"theme":"new","focus_dim":false}"#).unwrap();
    let new = load(&root);
    assert_eq!(
        (new.theme.as_str(), new.focus_dim),
        ("new", false),
        "db.json comes first"
    );
    fs::write(dir.join("db.json"), "{ not json").unwrap();
    let broken = load(&root);
    assert_eq!(
        (broken.theme.as_str(), broken.focus_dim, broken.show_recap),
        ("", true, true)
    );
    let _ = fs::remove_dir_all(&root);
}
