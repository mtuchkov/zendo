use super::{Duration, Msg, PathBuf, Watched, stamp, watch_from};

// SYNTAX-5: the stamp of the plugin folder changes when a syntax comes, and when it changes.
#[test]
fn the_stamp_sees_a_syntax_come_and_change() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-syntax-stamp-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let empty = stamp(&dir);
    std::fs::write(dir.join("notes.txt"), "not a syntax").unwrap();
    assert_eq!(stamp(&dir), empty, "another file is no syntax");
    std::fs::write(dir.join("ears.sublime-syntax"), "name: EARS\n").unwrap();
    let one = stamp(&dir);
    assert_ne!(one, empty);
    std::fs::write(dir.join("ears.sublime-syntax"), "name: EARS 2\n").unwrap();
    assert_ne!(stamp(&dir), one, "a change of size counts");
    let _ = std::fs::remove_dir_all(&dir);
}

// SYNTAX-5: the first look of the source compares with the folder as the load at the start read
// it: a syntax that came between the load and the first look makes a change, whose news names the
// folder. The test loads with a loader and syntaxes of its own.
#[test]
fn a_syntax_between_the_load_and_the_first_look_is_a_change() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-syntax-first-look-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let syntaxes = crate::text::syntaxes::Syntaxes::new();
    let loader = super::super::syntax_load::Loader::new(&syntaxes);
    loader.load(&dir);
    std::fs::write(dir.join("ears.sublime-syntax"), "name: EARS\n").unwrap();
    let watched: Watched<PathBuf> = std::sync::Arc::new(std::sync::Mutex::new(Some(dir.clone())));
    let (tell, mut told) = tokio::sync::mpsc::unbounded_channel();
    let source = std::sync::Arc::clone(&watched);
    let changed = std::thread::scope(|s| {
        s.spawn(|| watch_from(source, tell, |dir| loader.read_stamp(dir)));
        let end = std::time::Instant::now() + crate::testing::waits::WITHIN;
        let mut changed = false;
        while !changed && std::time::Instant::now() < end {
            changed = matches!(told.try_recv(), Ok(Msg::Syntax(crate::core::syntax_ask::Msg::Changed { dir: d })) if d == dir);
            std::thread::sleep(Duration::from_millis(20));
        }
        *watched.lock().unwrap() = None;
        changed
    });
    assert!(changed, "the first look sees the syntax that came after the load, within {:?}", crate::testing::waits::WITHIN);
    let _ = std::fs::remove_dir_all(&dir);
}
