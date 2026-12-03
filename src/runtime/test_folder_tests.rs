//! AGENTS.md, Tests: a test removes its folder at its end and the leftovers of an interrupted
//! earlier run at its start.
use super::*;

// The name of a folder is the same in each run, so the start of a test finds what an earlier
// run left; the end of the test, here the end of its thread, removes the folder, also after a
// failure.
#[test]
fn a_test_removes_what_an_earlier_run_left_and_its_folder_at_its_end() {
    let run = |fails: bool| {
        std::thread::Builder::new().name("a test of the folders".into()).spawn(move || {
            let dir = temp("zendo-test-folder");
            let left = dir.join("left").exists();
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("left"), "").unwrap();
            assert_eq!(temp("zendo-test-folder"), dir, "the same folder for the same test");
            assert!(dir.join("left").exists(), "a second call in the test removes nothing");
            assert!(!fails, "the test fails");
            (dir, left)
        })
    };
    let (dir, left) = run(false).unwrap().join().unwrap();
    assert!(!left && !dir.exists(), "the end of the test removes its folder");
    // An interrupted run leaves its folder: no end of the test ran.
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("left"), "").unwrap();
    TAKEN.lock().unwrap().as_mut().unwrap().remove(&dir);
    let (again, left) = run(false).unwrap().join().unwrap();
    assert_eq!(again, dir, "the next run has the same folder");
    assert!(!left, "the start of the test removes what the earlier run left");
    TAKEN.lock().unwrap().as_mut().unwrap().remove(&dir);
    assert!(run(true).unwrap().join().is_err(), "the test failed");
    assert!(!dir.exists(), "a test that fails removes its folder too");
}

// Two tests, and the same test in two checkouts or two test programs, have folders of their own.
#[test]
fn each_test_has_a_number_of_its_own() {
    let of = |name: &str| std::thread::Builder::new().name(name.into()).spawn(tag).unwrap().join().unwrap();
    assert_eq!(of("one"), of("one"));
    assert_ne!(of("one"), of("two"));
}
