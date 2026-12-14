use super::{Out, write_quick_fix};

// WRITE-17, CMD-15, FAIL-6, A3R-11: a second zendo changes the structure file between the read of
// doctor and its quick fix. The fix refuses the text that it did not read: the file keeps the
// change of the second zendo, and the message says so with the step.
#[test]
fn the_quick_fix_refuses_a_structure_file_that_changed_after_the_read() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-doctor-fix-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (target, locks) = (dir.join(crate::docs::structure::FILE), dir.join("locks"));
    std::fs::write(&target, "[meta]\nread = 1\n").unwrap();
    let mut o = Out::new();
    let fixed = ("[meta]\nfixed = 1\n".to_string(), vec!["a fix".to_string()]);
    crate::atomic::meet_halfway(&locks, &target, Some(b"[me"), b"[meta]\ntheirs = 1\n", || write_quick_fix(&locks, &target, Some("[meta]\nread = 1\n"), fixed, &mut o));
    assert!(o.failed && o.text().contains("changed while zendo read it") && o.text().contains("run the command again"), "{}", o.text());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "[meta]\ntheirs = 1\n", "the change of the second zendo stays");
    let _ = std::fs::remove_dir_all(&dir);
}

// CMD-15, A3R-11: with no change in the meantime, the quick fix writes its text.
#[test]
fn the_quick_fix_writes_the_text_that_it_read() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-doctor-fix-same-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (target, locks) = (dir.join(crate::docs::structure::FILE), dir.join("locks"));
    std::fs::write(&target, "[meta]\nread = 1\n").unwrap();
    let mut o = Out::new();
    write_quick_fix(&locks, &target, Some("[meta]\nread = 1\n"), ("[meta]\nfixed = 1\n".to_string(), vec!["a fix".to_string()]), &mut o);
    assert!(!o.failed && o.text().contains("zendo fixed"), "{}", o.text());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "[meta]\nfixed = 1\n");
    let _ = std::fs::remove_dir_all(&dir);
}
